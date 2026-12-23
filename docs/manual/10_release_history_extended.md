# Extended Release Atlas & Change Breakdown (v0.1.0 - v0.35.0)

This chapter is auto-generated directly from `CHANGELOG.md` and `docs/design/architecture_spec.json` across **50 tagged releases** (**219 documented feature, enhancement, and bug-fix entries**). It maps every single release to its architectural **Era**, **Feature Focus**, **Components Touched**, and full categorized changelog.

## Release Evolution Roadmap

![Release Evolution Timeline](../assets/release-evolution-timeline.svg)

## Release Velocity & Change Distribution

![Release Change Distribution](../assets/release-metrics-chart.svg)

## Complete Release Matrix

| Version | Date | Era | Primary Feature Focus | Components Touched | +Add / ~Chg / !Fix |
| --- | --- | --- | --- | --- | --- |
| [`v0.35.0`](#v0350) | 2026-12-23 | Release | Native Anthropic & Gemini tool calling, MCP stdio/HTTP tool client, opt-in OS ke | `src/` | +10 / ~0 / !4 |
| [`v0.34.1`](#v0341) | 2026-12-22 | Release | Multi-hop SSH password handling, daemon isolation and shutdown-panic fixes, and  | `src/` | +1 / ~0 / !2 |
| [`v0.34.0`](#v0340) | 2026-12-21 | Release | Automatic token-limit failover across providers and quiet, local-only background | `src/` | +2 / ~0 / !0 |
| [`v0.33.0`](#v0330) | 2026-12-21 | Release | Unbounded multi-step agent execution and frictionless auto-approval for safe nav | `src/` | +0 / ~2 / !0 |
| [`v0.32.1`](#v0321) | 2026-12-20 | Release | Reliability release fixing Groq native tool calling, silent empty/blocked turns, | `src/` | +0 / ~0 / !5 |
| [`v0.32.0`](#v0320) | 2026-12-17 | Release | Star Wars-style interactive Tactical Holotable and engineering telemetry inspect | `src/` | +3 / ~0 / !1 |
| [`v0.31.0`](#v0310) | 2026-12-17 | Release | Cross-provider tool-call observability for Agent Mode and Web Search. | `src/` | +3 / ~0 / !0 |
| [`v0.30.0`](#v0300) | 2026-12-16 | Release | Feature and reliability release for local AI workflows, accessible GUI scaling,  | `src/` | +3 / ~0 / !2 |
| [`v0.29.1`](#v0291) | 2026-12-16 | Release | Patch release for the public documentation portal, agent output safety, and cros | `src/` | +1 / ~0 / !4 |
| [`v0.29.0`](#v0290) | 2026-12-14 | Cloud & Architecture | Public HyprPilot Product Site, Dynamic Latest Release, Setup & Contribution Guide | `server/src/landing.rs, server/src/lib.rs, server/Cargo.toml, docs/design/architecture_spec.json` | +1 / ~0 / !0 |
| [`v0.28.1`](#v0281) | 2026-12-13 | Cloud & Architecture | Analytics server version on /admin & health, 2-minute + per-reply client telemetry flushes | `server/src/{lib,schema,dashboard}.rs, src/daemon.rs` | +1 / ~1 / !0 |
| [`v0.28.0`](#v0280) | 2026-12-13 | Cloud & Architecture | Issue #7 Tool Card & Chat Layout Polish, Cloud Phase 2 E2EE Sync (Server + Client) & Checksum Automation | `src/sync.rs, src/ui/markdown_gtk.rs, src/ui/native_chat.rs, assets/style*.css, server/src/*, scripts/gen-packaging.sh` | +3 / ~0 / !1 |
| [`v0.27.0`](#v0270) | 2026-12-12 | Cloud & Architecture | Live Fly.io Telemetry, Protected Analytics Web Console (`/admin`), Auto-Deploy & Opt-Out Client Telemetry | `server/, .github/workflows/deploy-server.yml, src/telemetry.rs, src/storage/config.rs, src/daemon.rs, src/bug_report.rs` | +3 / ~1 / !0 |
| [`v0.26.0`](#v0260) | 2026-12-12 | Cloud & Architecture | Reproducible Word Design/HLD/LLD Suite, Shared SVG Diagrams & Extended Release Atlas | `docs/design/, scripts/gen_design_docs.py, docs/assets/*.svg, docs/manual/09-10, packaging/*` | +4 / ~1 / !0 |
| [`v0.25.0`](#v0250) | 2026-12-12 | Polish & Parity | UX Checklist P1/P2 Completion, Agent Cross-Chat Context, Preview Zoom & macOS Shortcut Parity | `src/agent.rs, src/preview.rs, src/export.rs, src/ui/*, scripts/install-*` | +4 / ~0 / !0 |
| [`v0.24.0`](#v0240) | 2026-12-12 | Polish & Parity | Issue #6 Native analyze_dir & Watchdogs, Search Pagination, Ctrl+F & Clipboard Image Paste | `src/agent.rs, src/daemon.rs, src/storage/db.rs, src/ai/mod.rs, src/ui/native_chat.rs` | +5 / ~0 / !1 |
| [`v0.23.0`](#v0230) | 2026-12-12 | Cloud & Architecture | Custom Rust Axum Cloud Telemetry Server (Phase 1) & Opt-In Client Batching | `server/, src/telemetry.rs, src/daemon.rs, src/ui/settings.rs, src/bin/hyprpilot-tui.rs` | +2 / ~0 / !0 |
| [`v0.22.0`](#v0220) | 2026-12-12 | Smart Context & Web | Live Web Browsing Tools, Changelog-Aware Updates & Smart OS Environment Injection | `src/web.rs, src/context.rs, src/agent.rs, src/updater.rs, .ai/UX_CHECKLIST.md` | +0 / ~0 / !0 |
| [`v0.21.0`](#v0210) | 2026-12-12 | Visual Redesign | Pixel-Level GUI/TUI Visual Audit & Typography, Spacing, Hover & Card Hierarchy Polish | `assets/style*.css, src/ui/*, src/bin/hyprpilot-tui.rs, src/markdown.rs` | +4 / ~0 / !5 |
| [`v0.20.0`](#v0200) | 2026-12-12 | Agent & System | Structured Agent Execution Cards, Blocked Empty-Shell Diagnostics & Accurate Status | `src/agent.rs, src/daemon.rs, src/ui/native_chat.rs, src/bin/hyprpilot-tui.rs` | +0 / ~0 / !0 |
| [`v0.19.2`](#v0192) | 2026-12-12 | Agent & System | Provider Config Visibility Across GUI/TUI & Full System Documentation Sync | `src/bin/hyprpilot-tui.rs, docs/manual/*, README.md` | +0 / ~0 / !0 |
| [`v0.19.1`](#v0191) | 2026-12-12 | Agent & System | TUI Interactive `:config` Wizard Fix & System-Interactive Local/SSH Agent Mode | `src/agent.rs, src/daemon.rs, src/ui/native_chat.rs, src/bin/hyprpilot-tui.rs` | +0 / ~0 / !0 |
| [`v0.19.0`](#v0190) | 2026-12-12 | UI Modernization | Unified Modern GUI Shell Inspired by Claude/ChatGPT/Gemini, Portals & Issue Fixes | `src/ui/window.rs, src/ui/native_chat.rs, assets/style*.css` | +2 / ~0 / !1 |
| [`v0.18.0`](#v0180) | 2026-12-11 | Docs & Onboarding | Bundled HTML/TXT Installation Guides, API Key Onboarding & Settings Help | `docs/GETTING_STARTED.*, src/ui/settings.rs, src/bin/hyprpilot-tui.rs, .github/workflows/*` | +2 / ~0 / !1 |
| [`v0.17.0`](#v0170) | 2026-12-11 | Distribution & QA | Windows PowerShell Installer Rewrite & Cross-Platform Hotkey Fixes | `scripts/install-windows.*, .github/workflows/release.yml` | +4 / ~0 / !0 |
| [`v0.16.0`](#v0160) | 2026-12-11 | Distribution & QA | In-App Bug Reporter to GitHub Issues + Automated Issue Triage Pipeline | `src/bug_report.rs, src/ui/*, src/bin/hyprpilot-tui.rs` | +1 / ~0 / !0 |
| [`v0.15.0`](#v0150) | 2026-12-11 | Distribution & QA | Animated Cross-Platform Installers (Linux/Windows/macOS) & Default Global Hotkeys | `scripts/install-linux.sh, scripts/install-macos.sh, scripts/install-windows.*, packaging/*` | +2 / ~0 / !0 |
| [`v0.14.0`](#v0140) | 2026-12-11 | Cross-Platform | Full Windows GTK4 + WebView2 GUI & Cross-Platform Tray/Hotkey Enablement | `src/platform/*, src/ui/web_portal.rs, .github/workflows/release.yml` | +2 / ~0 / !0 |
| [`v0.13.0`](#v0130) | 2026-12-11 | Cross-Platform | Cross-Platform OS Abstraction (`src/platform/`), CI Matrix Optimization & macOS/Windows Targets | `src/platform/*, src/storage/config.rs, .github/workflows/release.yml` | +1 / ~1 / !0 |
| [`v0.12.2`](#v0122) | 2026-12-10 | Updates & CLI | Rich `--help` CLI Docs, Visible GUI/TUI Update Indicators & One-Click Self-Updater | `src/cli_help.rs, src/updater.rs, src/ui/window.rs, src/bin/hyprpilot-tui.rs` | +2 / ~0 / !0 |
| [`v0.12.1`](#v0121) | 2026-12-10 | UX & Architecture | Conversation Export/Import, Branching Edits, Pinned Chats & Code Index Automation | `src/export.rs, src/storage/db.rs, src/daemon.rs, scripts/gen_code_index.py` | +0 / ~0 / !2 |
| [`v0.12.0`](#v0120) | 2026-12-10 | UX & Architecture | TUI Theme Tokens, Layout Presets, Multimodal Image Attachments & Streaming Code Copy | `src/attachments.rs, src/markdown.rs, src/bin/hyprpilot-tui.rs, assets/style*.css` | +3 / ~0 / !0 |
| [`v0.11.1`](#v0111) | 2026-12-10 | Visual Redesign | Cohesive TUI Modals, Sidebar Breathing Room, Hover Tooltips & Welcome Recents | `src/bin/hyprpilot-tui.rs, src/ui/window.rs, src/ui/native_chat.rs` | +2 / ~0 / !0 |
| [`v0.11.0`](#v0110) | 2026-12-10 | Visual Redesign | GUI Keyboard Shortcuts (`Ctrl+G`, `Ctrl+P`, etc.) & Dual-Theme Design Alignment | `src/ui/window.rs, src/ui/settings.rs, assets/style*.css` | +1 / ~0 / !0 |
| [`v0.10.1`](#v0101) | 2026-12-10 | Visual Redesign | GTK4 Welcome Screen Recents, Sidebar Auto-Open & TUI `Ctrl+M` Keybind Fix | `src/ui/window.rs, src/ui/native_chat.rs, src/bin/hyprpilot-tui.rs` | +2 / ~0 / !0 |
| [`v0.10.0`](#v0100) | 2026-12-10 | Engineering Process | `.ai/` Engineering Knowledge Base, Detailed Changelog & Automated Release Workflows | `.ai/*, CHANGELOG.md, .github/workflows/*` | +2 / ~0 / !0 |
| [`v0.9.0`](#v090) | 2026-12-10 | UI Modernization | Full GTK4 GUI Redesign (Headerbar, Message Cards, Modals & TUI Parity) | `src/ui/window.rs, src/ui/native_chat.rs, src/ui/preview.rs, assets/style*.css` | +0 / ~3 / !0 |
| [`v0.8.0`](#v080) | 2026-12-10 | UI Modernization | Ratatui TUI Overhaul, Modal Polish & Spaced Chat History Sidebar | `src/bin/hyprpilot-tui.rs` | +3 / ~2 / !0 |
| [`v0.7.0`](#v070) | 2026-12-10 | Stability & Docs | Maintainer Manual Call Graphs, TUI Panic Fix & Visual Surface Hardening | `src/manual.rs, docs/manual/08_code_index.md, src/bin/hyprpilot-tui.rs` | +3 / ~2 / !2 |
| [`v0.6.1`](#v061) | 2026-12-02 | Reliability | Daemon `BUILD_ID` Handshake & Safe Multi-Client Replaceability | `src/daemon.rs, build.rs` | +0 / ~0 / !4 |
| [`v0.6.0`](#v060) | 2026-12-02 | Stability & Docs | Interactive Preview Engine Hardening & Rustdoc Reference Portal | `src/preview.rs, src/manual.rs, docs/*` | +1 / ~1 / !0 |
| [`v0.5.2`](#v052) | 2026-12-02 | Reliability | Concurrent Multi-Chat Streaming & Per-Message Model/Latency Stats | `src/daemon.rs, src/ai/mod.rs, src/storage/db.rs` | +2 / ~1 / !1 |
| [`v0.5.1`](#v051) | 2026-11-30 | Reliability | Daemon Lifecycle Guards & Graceful Client Reconnect | `src/daemon.rs` | +0 / ~0 / !2 |
| [`v0.5.0`](#v050) | 2026-11-29 | Foundation | Shared `hyprpilotd` Session Daemon, Multi-Provider AI & Live Preview Pane | `src/daemon.rs, src/ai/*, src/preview.rs` | +5 / ~4 / !15 |
| [`v0.4.1`](#v041) | 2026-11-29 | Foundation | Hyprland Geometry Clamping & Toggle Window State Restoration | `src/hyprland/*, src/bin/hyprpilot-toggle.rs` | +0 / ~0 / !1 |
| [`v0.4.0`](#v040) | 2026-11-29 | Foundation | Ratatui TUI Companion (`hyprpilot-tui`) & Live Terminal File Previews | `src/bin/hyprpilot-tui.rs, src/markdown.rs` | +1 / ~2 / !2 |
| [`v0.3.0`](#v030) | 2026-11-29 | Foundation | SQLite Chat History, Multi-Provider Registry & Custom System Prompts | `src/storage/*, src/ai/*` | +0 / ~2 / !1 |
| [`v0.2.1`](#v021) | 2026-11-29 | Foundation | WebKitGTK Web Portal Mode & Hyprland Config Sync Fixes | `src/ui/web_portal.rs, src/hyprland/*` | +0 / ~0 / !6 |
| [`v0.2.0`](#v020) | 2026-11-29 | Foundation | Native AI Chat Pane, Streaming Markdown & Instant Hotkey Toggle | `src/ui/native_chat.rs, src/bin/hyprpilot-toggle.rs` | +6 / ~2 / !5 |
| [`v0.1.0`](#v010) | 2026-11-28 | Foundation | Initial Hyprland GTK4/Libadwaita Shell, Web Portals & Keybind Sync | `src/ui/window.rs, src/main.rs, Cargo.toml` | +6 / ~0 / !0 |

---

## Per-Release Detailed Breakdown

<a id="v0350"></a>

### `v0.35.0` (2026-12-23) — Release

- **Feature Focus**: Native Anthropic & Gemini tool calling, MCP stdio/HTTP tool client, opt-in OS keyring storage, Auto-Failover priority order & cooldown memory, editable adaptive profile notes with E2EE sync, per-project workspace instructions, Ubuntu 22.04 TUI-only edition, and release workflow resilience.
- **Summary**: Native Anthropic & Gemini tool calling, MCP stdio/HTTP tool client, opt-in OS keyring storage, Auto-Failover priority order & cooldown memory, editable adaptive profile notes with E2EE sync, per-project workspace instructions, Ubuntu 22.04 TUI-only edition, and release workflow resilience.
- **Components Touched**: `Core workspace`
- **Change Counts**: 10 Added, 0 Changed, 4 Fixed/Security

**Added**

- **MCP (Model Context Protocol) client (`src/mcp.rs`, `src/agent.rs`, `src/ai/*.rs`, `src/context.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Pure-Rust `stdio` (process-tree guarded line-delimited JSON-RPC 2.0) and Streamable HTTP (`application/json` + `text/event-stream` with `Mcp-Session-Id`) MCP client with zero new dependencies. Discovers tools concurrently as `mcp__<server>__<tool>`, exposes them across OpenAI, Anthropic, and Gemini schemas, integrates approval banners and Holotable trace nodes (`mcp` domain), and adds GUI **Settings → MCP Servers** and TUI `:mcp [list|refresh|add|toggle|remove]`.
- **Opt-in OS Keyring backend (`src/platform/keyring.rs`, `src/storage/config.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Moves API keys and sync tokens out of `config.toml` into OS-bundled stores (`secret-tool` on Linux, `/usr/bin/security` on macOS, PowerShell DPAPI on Windows) using `@keyring` sentinels with graceful fallback (never losing plaintext if a keyring store call fails). Exposed via **Settings → Assistant Behavior** and TUI `:keyring [on|off|status]`.
- **Native tool calling for Anthropic & Gemini (`src/agent.rs`, `src/ai/{anthropic,gemini,mod}.rs`)**: Extracted a shared `builtin_tool_specs` registry emitting OpenAI, Anthropic (`input_schema`), and Gemini (`functionDeclarations` + `toolConfig`) schemas identically. Added streaming `tool_use` / `input_json_delta` and `functionCall` support converting native calls into canonical `<tool_call>` XML, emitting `StreamEvent::Activity` for tool/thinking chunks so the stall watchdog stays alive, and falling back cleanly once without `tools` if a proxy rejects them with HTTP 400.
- **Auto-Failover priority order & cooldown memory (`src/storage/config.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Added `failover_provider_order` (configurable in Settings and TUI `:failover order <ids>` / `:failover status`) plus in-memory per-provider rate-limit cooldown tracking (`Retry-After` clamped 15–300s, default 60s) so recently throttled providers are deprioritized behind healthy ones.
- **Editable adaptive profile notes & E2EE profile sync (`src/profile.rs`, `src/sync.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Added persistent `user_notes` (preserved across automatic refreshes, editable via Settings **Custom Profile Notes** or TUI `:profile notes <text>`) and included `UserProfile`, `failover_provider_order`, and `workspace_context` inside AES-256-GCM encrypted `PortableSettingsSync` with timestamp-based merging and no server changes.
- **Per-project workspace instructions (`src/context.rs`, `src/storage/config.rs`, `src/daemon.rs`, `src/ui/{native_chat,settings}.rs`, `src/bin/hyprpilot-tui.rs`)**: Clients pass their active `cwd` on prompts/branches; `discover_workspace_instructions` walks upward (stopping at `.git` or `$HOME`) for `.hyprpilot.md`, `.hyprpilot`, or `AGENTS.md` (UTF-8 safe truncation at 4,000 chars). Toggle via Settings or TUI `:workspace [on|off]`.
- **Release workflow resilience for macOS runners (`.github/workflows/release.yml`)**: Added `include_macos` and `macos_runner` (`macos-latest` / `macos-15` / `macos-14`) `workflow_dispatch` inputs and 45-minute build timeouts while keeping tag pushes strictly requiring all platforms.
- **Ubuntu 22.04 support (TUI edition, PR `#16`)**: Ubuntu 22.04's GTK 4.6 and libadwaita 1.1 are too old for the GUI (it needs GTK 4.14 and libadwaita 1.5). Ubuntu 22.04 now gets the TUI, daemon and toggle, built on a 22.04 runner against glibc 2.35. New release assets `hyprpilot-linux-x86_64-tui.tar.gz` and `hyprpilot-tui_<ver>_amd64.deb`. The `.deb` conflicts with and replaces `hyprpilot`. A new `ubuntu-2204-tui` CI job covers it.
- **`scripts/build-deb.sh --tui-only`**: Packages the `--no-default-features` build as `hyprpilot-tui`. It depends only on `libc6 (>= 2.35)` and installs no GUI desktop entry.
- **Installer `--tui-only`** (`scripts/install-linux.sh`): Chosen automatically when glibc is older than 2.39, or when the downloaded binaries fail to start. Before installing any binary, the installer runs it with `--version`, so a GUI that cannot load is skipped instead of being installed broken. On GNOME it warns when Super+Space is already used to switch input sources. It prints the command to free the shortcut and leaves the setting unchanged.

**Fixed**

- **`hyprpilot-toggle` with no working GUI** (`src/hyprland/mod.rs`): The GUI shortcut opens the TUI when `hyprpilot` is missing or fails to load. Before, the shortcut silently did nothing on TUI-only installs and on systems with a GUI built for a newer distro. New `gui_binary_available()` checks a sibling binary or `PATH`, then runs it with `--version`.
- **The full `.deb` installed on systems that cannot run it**: It now requires `libc6 (>= 2.39)`, `libgtk-4-1 (>= 4.14.0)`, `libadwaita-1-0 (>= 1.5.0)`, and `libwebkitgtk-6.0-4 (>= 2.46.0)`, so apt refuses it on Ubuntu 22.04.
- **Installer exited with status 1 after a successful local-bundle install**: The `EXIT` trap's `[[ … ]] && rm` returned the exit status.
- **Installer summary always said "Skipped (--no-keys)"**: The shortcut note was set inside `run_step`'s subshell and lost. The desktop is now detected before that step runs.

<a id="v0341"></a>

### `v0.34.1` (2026-12-22) — Release

- **Feature Focus**: Multi-hop SSH password handling, daemon isolation and shutdown-panic fixes, and rotating GZIP daemon logs.
- **Summary**: Multi-hop SSH password handling, daemon isolation and shutdown-panic fixes, and rotating GZIP daemon logs.
- **Components Touched**: `Core workspace`
- **Change Counts**: 1 Added, 0 Changed, 2 Fixed/Security

**Added**

- **Structured OS-default daemon logging with GZIP compression & 30-day rotation (`src/logging.rs`, `src/storage/config.rs`, `src/cli_help.rs`)**: Writes owner-only (`0o600`) structured logs to `daemon_log_dir()` (`~/.local/state/hyprpilot/logs/` on Linux, `~/Library/Logs/HyprPilot/` on macOS, `%LOCALAPPDATA%\HyprPilot\Logs\` on Windows), rotates daily or above 5 MiB, compresses rotated logs using a zero-dependency pure-Rust RFC 1952 GZIP encoder (`.gz`), and prunes archives older than 30 days on startup, rollover, and every 6 hours.

**Fixed**

- **Multi-hop SSH (`ProxyJump`) per-hop password handling & pipe reaping (`src/agent.rs`, `src/daemon.rs`)**: Replaced `-o BatchMode=yes` with an isolated `0o700`/`0o600` per-hop `SSH_ASKPASS` helper (`SSH_ASKPASS_REQUIRE=force`, `ServerAliveInterval=10`, `ServerAliveCountMax=2`, `NumberOfPasswordPrompts=1`) that parses exact hop labels (`parse_ssh_prompt_target`), detects unknown jump-hop host-key prompts cleanly without hanging, and prompts per hop in memory (never persisted, up to 3 attempts per hop). Added `ProcessGroupKillGuard` and 250ms post-exit pipe draining in `command_output_capped()` so orphaned `ProxyJump` or backgrounded child processes holding stdout/stderr open are terminated instead of hanging.
- **Daemon robustness & shutdown panic fix (`src/platform/process.rs`, `src/daemon.rs`)**: Added `isolate_daemon_process()` (ignores `SIGTTIN`/`SIGTTOU`/`SIGPIPE` and calls `setsid()`) and `setsid()` in `detach_command()`/`isolate_child_command()` so background TTY signals can never suspend or terminate `hyprpilotd`. Fixed the shutdown Tokio reactor panic (`runtime.block_on(async { tokio::time::timeout(...).await })`), replaced bare `.lock().unwrap()` calls in `handle_daemon_cmd` with poison-safe `.unwrap_or_else(|e| e.into_inner())`, and added a 5s write timeout to per-client socket writers.

<a id="v0340"></a>

### `v0.34.0` (2026-12-21) — Release

- **Feature Focus**: Automatic token-limit failover across providers and quiet, local-only background prompt personalization.
- **Summary**: Automatic token-limit failover across providers and quiet, local-only background prompt personalization.
- **Components Touched**: `Core workspace`
- **Change Counts**: 2 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Auto-Failover Mode (`src/storage/config.rs`, `src/ai/mod.rs`, `src/daemon.rs`, `src/ui/{native_chat,settings,window}.rs`, `src/bin/hyprpilot-tui.rs`, `assets/style*.css`)**: — Toggleable via the `Failover` composer chip (`Alt+F`), **Settings → Assistant Behavior**, or TUI `:failover [on|off]` / clickable header badge (`auto_failover` defaults to `false`). — Classifies token/rate-limit/quota (`429`, TPM/TPD, `resource_exhausted`), credit (`402`), context-window (`413`, `context_length_exceeded`), and output-token (`length`/`max_tokens`) failures while excluding pure auth (`401`) and missing-model (`404`) errors. — Retries the **same model once** (with bounded `Retry-After` backoff for rate/quota limits, history compaction for context limits, or continuation prompt for output cutoffs); if it still fails, dynamically switches to another configured provider/model mid-task with handoff context preserving prior tool results. Strictly respects local-only Agent routing (`route_agent_tasks_to_local`) and never fails over to a cloud provider when local-only mode is active. — Broadcasts `DaemonEvent::StreamProviderSwitched` to update live GUI/TUI headers and Tactical Holotable model labels immediately, alongside inline retry/switch notices.
- **Adaptive Prompt Context (`src/profile.rs`, `src/context.rs`, `src/storage/{config,db}.rs`, `src/sync.rs`, `src/daemon.rs`, `src/ui/{native_chat,settings}.rs`, `src/bin/hyprpilot-tui.rs`)**: — Quietly summarizes recurring domains (e.g., `Systems & Linux`, `Software Engineering`, `Finance & Markets`, `DevOps & Cloud`, `AI & Machine Learning`), OS/tooling, and preferred answer style into private `~/.config/hyprpilot/user_profile.toml` (atomic `0o600` permissions). — Refreshes automatically in the background after ≥5 new user messages and 2 min idle time (30 min cooldown), stripping `<tool_call>`/`<tool_result>` payloads, attachments, emails, and secret-like tokens before analysis, with optional 20s-bounded LLM polish (falling back cleanly to the deterministic local summary and honoring `route_agent_tasks_to_local`). — Shows a subtle, non-creepy notice (`"Updated your prompt preferences for better answers"`), weaves the profile subtly into future system prompts when `adaptive_profile` is enabled (default `true`, synced via E2EE `PortableSettingsSync`), and adds **Settings → Assistant Behavior** (`Refresh` / `Reset`) plus TUI `:profile [on|off|refresh|clear]` controls.

<a id="v0330"></a>

### `v0.33.0` (2026-12-21) — Release

- **Feature Focus**: Unbounded multi-step agent execution and frictionless auto-approval for safe navigation, search, and local new-file creation.
- **Summary**: Unbounded multi-step agent execution and frictionless auto-approval for safe navigation, search, and local new-file creation.
- **Components Touched**: `Core workspace`
- **Change Counts**: 0 Added, 2 Changed, 0 Fixed/Security

**Changed**

- **Unbounded Agent Mode steps (`src/agent.rs`, `src/daemon.rs`, `scripts/gen_design_docs.py`)**: Removed the fixed `MAX_AGENT_STEPS = 8` cap so HyprPilot runs as many sequential tool steps as needed to complete a task. Runaway loops remain bounded by the `Stop` button, stall watchdog, and duplicate-call detector; successful state-changing tools (`write_new_file`, `mkdir`, `touch`, output redirections, or approved commands) now reset `seen_tool_signatures` so subsequent verification reads re-run cleanly.
- **Smarter auto-approval for safe shell commands & new files (`src/agent.rs`)**: — Auto-allow navigation and shell builtins (`cd`, `pushd`, `popd`, `true`, `false`, `test`, `[`, `[[`, `export`, bare `env`, `command`/`time` wrappers) plus additional read-only inspection/search tools (`tac`, `rev`, `paste`, `join`, `fold`, `fmt`, `column`, `expand`, `unexpand`, `seq`, `zcat`/`bzcat`/`xzcat`, `zgrep`/`bzgrep`/`xzgrep`, `nproc`, `arch`, `groups`, `getent`, `ldd`, `readelf`, `nm`, `objdump`, `pkg-config`, `hostnamectl`, `timedatectl`, `localectl`, `lsb_release`, `lsmod`, `lsattr`, `vmstat`, `iostat`, `zipinfo`). — Auto-allow safe read-only `awk`/`gawk`/`mawk` (no `-i`/inplace, `system`, `getline`, `>`, `|`), expanded read-only `git` (`describe`, `rev-list`, `ls-tree`, `cat-file`, `shortlog`, `reflog`, read-only `branch`/`tag`/`remote`), and archive listing (`tar -t`, `unzip -l`). — Auto-allow harmless redirections (`>/dev/null`, `1>/dev/null`, `2>/dev/null`, `&>/dev/null`, `2>&1`, `1>&2`) as well as simple local new-file/dir creation (`mkdir`, `touch`, `echo ... > new.txt`, simple heredoc `cat << 'EOF' > new.txt ...`), tracking `cd` across chained segments. — Hardened safety guards: `is_protected_system_path` lexically normalizes paths and still requires approval for system paths (`/etc`, `/usr`, `/bin`, `/sbin`, `/boot`, `/lib`, `/lib64`, `/sys`, `/proc`, `/dev`, `/root`, `/var/lib`, `/var/spool`, `/opt`, Windows system dirs), sensitive dotfiles (`~/.ssh`, `~/.gnupg`, shell rc/profile files), overwriting existing files, and remote SSH writes/redirections.

<a id="v0321"></a>

### `v0.32.1` (2026-12-20) — Release

- **Feature Focus**: Reliability release fixing Groq native tool calling, silent empty/blocked turns, Windows installer PATH handling, and macOS CI build contention.
- **Summary**: Reliability release fixing Groq native tool calling, silent empty/blocked turns, Windows installer PATH handling, and macOS CI build contention.
- **Components Touched**: `Core workspace`
- **Change Counts**: 0 Added, 0 Changed, 5 Fixed/Security

**Fixed**

- **Groq & OpenAI-compatible native tool calling (`src/agent.rs`, `src/ai/{mod,openai_compat}.rs`, `src/daemon.rs`, Issue `#17`)**: Declare OpenAI `tools` and `tool_choice: "auto"` when Agent Mode or Web Search is enabled so models such as `openai/gpt-oss-120b` on Groq do not fail with `"Tool choice is none, but model called a tool"`. Accumulate streamed `delta.tool_calls` into canonical `<tool_call>` XML, emit `StreamEvent::Activity` on `delta.reasoning` / `delta.reasoning_content` / tool chunks to keep the stall watchdog alive, parse `x_groq.usage`, recover valid `<tool_call>` blocks from Groq HTTP 400 `failed_generation`, fall back cleanly when legacy endpoints reject `tools` or `stream_options`, and classify incompatible tool-call errors with a Switch Model hint.
- **GUI error card visibility (`src/ui/native_chat.rs`)**: Scroll unconditionally to the bottom when `StreamFinished` reports an error and re-snap after GTK layout completes (`+45ms`) so tall error cards and their `Retry` / `Switch Model` buttons stay visible above the composer.
- **Silent empty/blocked turns & active-stream feedback (`src/ai/gemini.rs`, `src/daemon.rs`, Issue `#15`)**: Surface Gemini `promptFeedback.blockReason` as an error instead of returning silently, report malformed unparseable tool-call turns and empty `finish_reason` responses as actionable errors without storing blank assistant rows, and broadcast a clear status notice when a user sends a prompt while a stream or agent approval prompt is already active.
- **Windows installer PATH & quoting (`scripts/install-windows.bat`, `scripts/install-windows.ps1`, Issue `#11`)**: Remove trailing-backslash `-SourceDir "%~dp0"` quoting bug from the `.bat` wrapper, extract pure `Resolve-HyprPilotPathAddition` / `Resolve-HyprPilotPathRemoval` helpers with non-fatal uninstall warnings, and add `-SelfTestPath` to verify normal, duplicate, and near-limit (32,767-char) PATH handling on native PowerShell in CI.
- **macOS CI runtime (`.github/workflows/ci.yml`)**: Remove the redundant headless-only test pass on `macos-latest` so dependencies compile once per job instead of twice.

<a id="v0320"></a>

### `v0.32.0` (2026-12-17) — Release

- **Feature Focus**: Star Wars-style interactive Tactical Holotable and engineering telemetry inspector across GTK4 GUI and Ratatui TUI.
- **Summary**: Star Wars-style interactive Tactical Holotable and engineering telemetry inspector across GTK4 GUI and Ratatui TUI.
- **Components Touched**: `Core workspace`
- **Change Counts**: 3 Added, 0 Changed, 1 Fixed/Security

**Added**

- **Interactive Tactical Holotable (`src/ui/holotable.rs`, `src/ui/markdown_gtk.rs`, `src/ui/native_chat.rs`, `src/ui/window.rs`, `assets/style*.css`)**: Replaced the basic execution card with a Cairo vector holographic topology canvas supporting dark obsidian and light blueprint palettes, domain-colored hex emitters (`SYS`, `FS`, `WEB`, `SSH`, `DIFF`), animated cubic Bezier photon packets, sonar radar pulses, node selection and hover callouts, an Engineering Telemetry Inspector Deck (intent, invocation, redacted JSON arguments, bounded output preview, Copy Cmd / Copy Out), and a `Ctrl+T` / `Cmd+T` expandable `960×640` pan/zoom modal.
- **TUI Tactical HUD & Braille Topology Modal (`src/markdown.rs`, `src/bin/hyprpilot-tui.rs`)**: Upgraded inline TUI traces to an animated `[AI CORE] ══▸ ...` schematic pipeline and added `Modal::HoloGraph` (`:holo` / `Ctrl+T`) with a Ratatui Braille canvas, domain filtering (`f`), node stepping (`←`/`→`), scrollable telemetry inspector, and command/output copy (`c`/`y`).
- **Rich Trace Telemetry & Export Hygiene (`src/agent.rs`, `src/daemon.rs`, `src/export.rs`)**: Extended `ToolTraceNode` with backward-compatible fields (`turn`, `domain`, `risk`, `target`, `args_preview` with secret redaction, bounded `output_preview`, `output_bytes`, `truncated`, `started_at_ms`, `duration_ms`), populated across all live daemon lifecycle events, and stripped internal `hyprpilot-trace` fences from Markdown and HTML exports.

**Fixed**

- **GTK4 & TUI Holotable Rendering (`src/ui/holotable.rs`, `src/bin/hyprpilot-tui.rs`)**: Eliminated GTK4 font tofu in node status icons via pure-Cairo vector symbols, prevented blank completed Holotable cards via strong draw-func state ownership with weak widget references, prevented vertical label collisions and lock-bracket overlaps on stacked turns, and clamped TUI Braille node labels so right-column labels never clip into panel borders.

<a id="v0310"></a>

### `v0.31.0` (2026-12-17) — Release

- **Feature Focus**: Cross-provider tool-call observability for Agent Mode and Web Search.
- **Summary**: Cross-provider tool-call observability for Agent Mode and Web Search.
- **Components Touched**: `Core workspace`
- **Change Counts**: 3 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Live execution graph (`src/daemon.rs`, GTK, TUI)**: Stream structured per-tool lifecycle events with user-facing purpose labels, approval/password waits, execution state, and terminal results. Completed graphs remain attached to assistant replies for later inspection.
- **Compact tool inspection (`src/markdown.rs`, `src/ui/markdown_gtk.rs`, TUI `:trace`)**: Add expandable GTK graph cards and compact-by-default TUI output with an inspection toggle, using coordinated dark/light holographic styling.
- **Trace-safe history and copy behavior (`src/agent.rs`)**: Keep execution metadata out of provider conversation history and copied replies; purpose labels describe task intent without exposing hidden reasoning.

<a id="v0300"></a>

### `v0.30.0` (2026-12-16) — Release

- **Feature Focus**: Feature and reliability release for local AI workflows, accessible GUI scaling, and daemon diagnostics.
- **Summary**: Feature and reliability release for local AI workflows, accessible GUI scaling, and daemon diagnostics.
- **Components Touched**: `Core workspace`
- **Change Counts**: 3 Added, 0 Changed, 2 Fixed/Security

**Added**

- **GUI zoom controls (`src/ui/{mod,window}.rs`, `src/storage/config.rs`)**: Scale the GTK interface from 70% to 180% using Ctrl/Cmd + `+`/`-`, Ctrl/Cmd + mouse wheel, or the overflow menu; Ctrl/Cmd + `0` restores 100%, and the preference persists in `config.toml`.
- **Local AI offload (`src/daemon.rs`, `src/attachments.rs`, Settings)**: Optionally route Agent Mode to a configured loopback OpenAI-compatible provider without cloud fallback, and parse PDF/image attachments locally with LiteParse's OCRia Nano-1 backend (first 10 pages, bounded output).
- **Daemon diagnostics (`src/daemon.rs`)**: Capture daemon stderr in a private, 2 MB rotating state log and expire unattended approval/SSH-password prompts after five minutes.

**Fixed**

- **Windows GUI and installer follow-up (`.github/workflows/ci.yml`, `scripts/install-windows.ps1`)**: Run the GTK GUI self-test on the native Windows runner and convert any PATH read/write/limit error into a non-fatal install warning.
- **Telemetry deployment (`server/`, `.github/workflows/deploy-server.yml`)**: Bump the server to v0.3.1 for the current release fallback and use the repository-root-relative Dockerfile path in Fly.io auto-deploys.

<a id="v0291"></a>

### `v0.29.1` (2026-12-16) — Release

- **Feature Focus**: Patch release for the public documentation portal, agent output safety, and cross-platform reliability.
- **Summary**: Patch release for the public documentation portal, agent output safety, and cross-platform reliability.
- **Components Touched**: `Core workspace`
- **Change Counts**: 1 Added, 0 Changed, 4 Fixed/Security

**Added**

- **Public documentation portal (`docs/site_gen/`, `/docs/`)**: Added a generated, responsive documentation site with searchable guides and Rust symbols, line-addressable source pages, interactive architecture flows, and the shared SVG atlas. The server image builds the site from repository sources and serves it alongside the product landing page.

**Fixed**

- **Windows GUI and installer (`src/main.rs`, `scripts/install-windows.ps1`)**: Build the GUI executable without opening a console window; keep installation successful when Windows cannot extend an already-full PATH, with a clear manual PATH warning.
- **TUI conversation restore (`src/daemon.rs`)**: Restore the last selected TUI conversation when the terminal client closes and is relaunched while the shared daemon remains running.
- **Linux package compatibility (`scripts/build-deb.sh`, `README.md`, `server/src/landing.rs`)**: Require the GTK4, Libadwaita, and WebKitGTK versions the GUI uses, and state Ubuntu 24.04 / Debian 13 minimums instead of allowing an incompatible Ubuntu 22 package install.
- **Agent subprocess output (`src/agent.rs`)**: Drain local-shell and SSH subprocess output with a fixed memory cap, preventing verbose command output from being fully buffered in the shared daemon before truncation.

<a id="v0290"></a>

### `v0.29.0` (2026-12-14) — Cloud & Architecture

- **Feature Focus**: Public HyprPilot Product Site, Dynamic Latest Release, Setup & Contribution Guide
- **Summary**: Public HyprPilot product site and server 0.3.0.
- **Components Touched**: `server/src/landing.rs, server/src/lib.rs, server/Cargo.toml, docs/design/architecture_spec.json`
- **Change Counts**: 1 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Public product landing page (`server/src/landing.rs`, `server/src/lib.rs`)**: Replaced the root redirect to `/admin` with a responsive HyprPilot overview, platform setup, live latest-release lookup, contribution links, privacy/sync explanation, and lightweight motion effects. The admin dashboard remains available at `/admin`.

<a id="v0281"></a>

### `v0.28.1` (2026-12-13) — Cloud & Architecture

- **Feature Focus**: Analytics server version on /admin & health, 2-minute + per-reply client telemetry flushes
- **Summary**: Faster client analytics and a visible analytics-server version.
- **Components Touched**: `server/src/{lib,schema,dashboard}.rs, src/daemon.rs`
- **Change Counts**: 1 Added, 1 Changed, 0 Fixed/Security

**Added**

- **Server version on the analytics console (`server/src/{lib,schema,dashboard}.rs`, `server/Cargo.toml`)**: `/v1/health` now returns `server_version` (exact `hyprpilot-telemetry-server` crate version, now `0.2.0`) and `uptime_secs`; `/admin` shows a **Server vX.Y.Z** pill in the topbar and `server vX.Y.Z · schema · uptime · RTT` in the sidebar health box.

**Changed**

- **More frequent client telemetry (`src/daemon.rs`)**: `hyprpilotd` now flushes queued anonymous events every 2 minutes (was 30 minutes) and immediately after every completed/failed/stopped chat reply (carrying `chat_sent`, `tool_executed`, and `api_error_category`), so the `/admin` dashboard reflects real usage within seconds to minutes. Opt-out and privacy rules are unchanged.

<a id="v0280"></a>

### `v0.28.0` (2026-12-13) — Cloud & Architecture

- **Feature Focus**: Issue #7 Tool Card & Chat Layout Polish, Cloud Phase 2 E2EE Sync (Server + Client) & Checksum Automation
- **Summary**: Issue #7 GUI Tool Card & Chat Layout Polish, Cloud Phase 2 Zero-Knowledge E2EE Cross-Device Sync (Server + Client), Admin Password Rotation / Clean Telemetry Reset, and Automated Package Checksum Sync.
- **Components Touched**: `src/sync.rs, src/ui/markdown_gtk.rs, src/ui/native_chat.rs, assets/style*.css, server/src/*, scripts/gen-packaging.sh`
- **Change Counts**: 3 Added, 0 Changed, 1 Fixed/Security

**Added**

- **Cloud Phase 2: Zero-Knowledge E2EE Cross-Device Sync (`src/sync.rs`, `src/storage/db.rs`, `src/storage/config.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`, `server/src/{db,lib,dashboard}.rs`)**: — Added server endpoints `/v1/auth/register`, `/v1/auth/login`, `/v1/auth/logout`, `/v1/auth/me`, `/v1/sync/pull`, and `/v1/sync/push` backed by PBKDF2-HMAC-SHA256 (`210,000` rounds via `ring`), SHA-256 bearer tokens, and `sync_records` ciphertext storage. — Added desktop zero-knowledge encryption engine (`src/sync.rs`) encrypting conversations, tombstones, and non-secret preferences locally using `AES-256-GCM` (random 96-bit nonce + AAD) before upload, with Lamport conflict resolution preserving concurrent edits as branches. — Added GUI **Cloud Account & E2EE Sync** panel in Settings, TUI `:sync register|login|now|logout|status` commands, and 10-minute background auto-sync in `hyprpilotd`.
- **Admin Console Controls (`server/src/{lib,db,dashboard}.rs`)**: — Added `POST /v1/admin/password` (live admin password rotation stored as PBKDF2 hash in `admin_settings`), `POST /v1/admin/reset-telemetry`, **"Password"** modal, **"Reset Telemetry"** action, and E2EE Sync account/blob KPI counts in `/admin`.
- **Package Manager Checksum Automation (`scripts/gen-packaging.sh`, `.github/workflows/release.yml`)**: — Added `--from-release [vX.Y.Z]` checksum fetcher to `scripts/gen-packaging.sh` and automatic post-release `packaging/` SHA-256 commit step in `.github/workflows/release.yml`.

**Fixed**

- **GitHub Issue #7 — GUI Tool Card & Main Chat Box Spacing (`src/ui/markdown_gtk.rs`, `src/agent.rs`, `src/ui/native_chat.rs`, `assets/style*.css`)**: — Added missing CSS styling for all rendered tool-card classes (`.hypr-tool-summary`, `.hypr-tool-meta`, `.hypr-tool-header-static`, `.hypr-tool-body`, `.hypr-tool-body-bar`, `.hypr-tool-cmd-full`, `.hypr-tool-status-icon`), wrapped non-diff command outputs cleanly with balanced padding, prefixed expanded commands with `$ `, and escaped backticks/nested fences safely in `format_tool_card_markdown()`. — Styled `.hypr-composer-status` as an ellipsized single-line pill and unified horizontal gutters, composer card padding, and placeholder alignment across Welcome, Thread, and Composer regions.

<a id="v0270"></a>

### `v0.27.0` (2026-12-12) — Cloud & Architecture

- **Feature Focus**: Live Fly.io Telemetry, Protected Analytics Web Console (`/admin`), Auto-Deploy & Opt-Out Client Telemetry
- **Summary**: Live Fly.io Cloud Telemetry Deployment, Login-Protected Meta/Google-Style Analytics Console (`/admin`), GitHub Auto-Deploy CI/CD, and Default-On Opt-Out Desktop Telemetry.
- **Components Touched**: `server/, .github/workflows/deploy-server.yml, src/telemetry.rs, src/storage/config.rs, src/daemon.rs, src/bug_report.rs`
- **Change Counts**: 3 Added, 1 Changed, 0 Fixed/Security

**Added**

- **Protected Executive Analytics Web Frontend (`server/src/dashboard.rs`, `server/src/lib.rs`, `server/src/db.rs`, `server/src/config.rs`)**: — Replaced basic admin page with a multi-tab dark analytics console (`Overview & Vitals`, `Models & AI`, `Bugs & Issues`, `Releases & Errors`, `Event Explorer`) protected by cookie-based login (`POST /v1/admin/login`, `POST /v1/admin/logout`, `GET /v1/admin/me`; default `noor` / `pilot1234`, overridable via `HYPRPILOT_ADMIN_USER` / `HYPRPILOT_ADMIN_PASS`). — Added DAU / WAU / MAU & stickiness % KPIs, interactive multi-series daily vitals SVG trend charts, AI model usage share (%) donut & provider leaderboards, `bug_reported` telemetry breakdowns + live GitHub Issues sync, OS/arch/version filters (`?days=N&os=...`), and JSON/CSV export.
- **Fly.io Deployment & Server CI/CD (`server/fly.toml`, `server/Dockerfile`, `server/entrypoint.sh`, `server/.dockerignore`, `.github/workflows/deploy-server.yml`)**: — Provisioned `hyprpilot-telemetry` on Fly.io (`https://hyprpilot-telemetry.fly.dev`) backed by a persistent `1 GB` `/data` SQLite WAL volume and automatic privilege-dropping entrypoint. — Added `.github/workflows/deploy-server.yml` to automatically run `server/` unit tests and redeploy to Fly.io whenever `server/**` changes on `main`.
- **Rich Model & Bug Telemetry Events (`src/telemetry.rs`, `src/daemon.rs`, `src/bug_report.rs`)**: — Added `model`, `channel`, and `outcome` allowed dimensions plus `bug_reported` event ingestion, automatic GUI/TUI frontend tagging in `hyprpilotd`, and detached one-shot `bug_reported` dispatch from `src/bug_report.rs`.

**Changed**

- **Default-On Opt-Out Telemetry (`src/telemetry.rs`, `src/storage/config.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: — Set `DEFAULT_TELEMETRY_ENDPOINT` to `https://hyprpilot-telemetry.fly.dev` and enabled `telemetry_enabled: true` by default with auto-generated UUIDv4 `install_id`, startup (20s) and periodic (30m) flushes, and immediate opt-out controls in both GUI Settings and TUI (`:telemetry off` / `:telemetry flush`).

<a id="v0260"></a>

### `v0.26.0` (2026-12-12) — Cloud & Architecture

- **Feature Focus**: Reproducible Word Design/HLD/LLD Suite, Shared SVG Diagrams & Extended Release Atlas
- **Summary**: Reproducible Architecture Documentation Pipeline, Industry-Standard Word Design/HLD/LLD Suite, Shared SVG Architecture & Release Diagrams, and Complete Extended Release Atlas (`v0.1.0`..`v0.26.0`).
- **Components Touched**: `docs/design/, scripts/gen_design_docs.py, docs/assets/*.svg, docs/manual/09-10, packaging/*`
- **Change Counts**: 4 Added, 1 Changed, 0 Fixed/Security

**Added**

- **Single-Source-of-Truth Architecture Spec & Generator (`docs/design/architecture_spec.json`, `scripts/gen_design_docs.py`)**: — Added `docs/design/architecture_spec.json` capturing document metadata, NFR targets, ADRs (`ADR-001`..`ADR-006`), cross-platform HLD components, exact `DaemonCmd`/`DaemonEvent` IPC wire schemas, Desktop & Cloud SQLite DDL, 3-tier Agent execution contracts, Cloud Telemetry Phase 1 + Phase 2 Zero-Knowledge Sync specs, and per-release Feature Focus / Components Touched mappings for every version (`v0.1.0`..`v0.26.0`). — Added zero-external-dependency Python generator `scripts/gen_design_docs.py` (Python 3 stdlib + `/usr/bin/rsvg-convert`) to regenerate all 7 shared SVG diagrams, 3 OOXML Word (`.docx`) documents, and extended static manual chapters in one deterministic run.
- **7 Shared Architecture & Release SVG Diagrams (`docs/assets/*.svg`)**: — Generated `system-landscape.svg`, `hld-component-map.svg`, `lld-daemon-ipc-flow.svg`, `cloud-telemetry-sync.svg`, `security-trust-boundaries.svg`, `release-evolution-timeline.svg`, and data-driven `release-metrics-chart.svg` (parsed live from `CHANGELOG.md`).
- **Industry-Standard Word Design Suite (`docs/design/*.docx`)**: — Generated `HyprPilot_Design_Document.docx` (Master Software Design Document), `HyprPilot_HLD.docx` (High-Level Design Document), and `HyprPilot_LLD.docx` (Low-Level Design Document) with styled cover pages, headers/footers, ADRs, component tables, code blocks, and high-DPI 2x PNG diagrams rasterized cleanly from the shared SVGs.
- **Static Docs Portal Expansion (`docs/manual/09_cloud_and_design_docs.md`, `docs/manual/10_release_history_extended.md`, `src/manual.rs`, `scripts/docs.sh`)**: — Added `09_cloud_and_design_docs.md` covering the Cloud Server Phase 1/2 architecture, trust boundaries, shared SVGs, and downloadable `.docx` links (`../design/*.docx`). — Added `10_release_history_extended.md` providing a complete per-release breakdown for every version from `v0.1.0` through `v0.26.0` (date, feature focus, components touched, and categorized `Added`/`Changed`/`Fixed`/`Removed` items) alongside evolution & metrics charts.

**Changed**

- **Docs Portal Build & Metadata (`docs/manual/00_overview.md`, `scripts/docs.sh`, `README.md`, `.ai/README.md`)**: — Updated `scripts/docs.sh` to invoke `scripts/gen_design_docs.py`, bundle `docs/design/*.docx` into the generated static docs tree, and expose direct links in `target/doc/index.html`. — Updated `docs/manual/00_overview.md` and `README.md` to reflect `v0.26.0`, cross-platform Linux/Windows/macOS support, Agent Mode, Web Browsing, Cloud Telemetry server, and the Design/HLD/LLD suite.

<a id="v0250"></a>

### `v0.25.0` (2026-12-12) — Polish & Parity

- **Feature Focus**: UX Checklist P1/P2 Completion, Agent Cross-Chat Context, Preview Zoom & macOS Shortcut Parity
- **Summary**: Complete UX Checklist P1/P2 Polish & Cross-Platform Parity (Agent Cross-Chat Context, SSH Retry, Preview Guardrails/Zoom, Settings Badges/Validation, Safe Markdown HTML Export, `stopped` Reply Tag, Updater Recovery, macOS `⌘` Shortcuts & Installer Parity).
- **Components Touched**: `src/agent.rs, src/preview.rs, src/export.rs, src/ui/*, scripts/install-*`
- **Change Counts**: 4 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Agent Cross-Chat Approval Context & Multi-Attempt SSH Password Retry (`src/agent.rs`, `src/daemon.rs`, `src/ui/native_chat.rs`, `src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`)**: — Added `conversation_title` to `AgentPromptRequest` so prompts triggered from a background chat display `From chat: <title>` (and a `"Jump to chat"` button in GUI). — Bound `Esc` in GUI to cleanly reject visible agent approval banners before window hiding. — Enabled up to 3 interactive SSH password attempts on authentication failure instead of aborting after the first typo.
- **Preview Guardrails, Image Zoom & Tab Restore (`src/preview.rs`, `src/ui/preview.rs`, `src/ui/window.rs`)**: — Added `2 MiB` bounded text reading (`read_preview_text_bounded`) + top-bar `"Open Externally"` launcher + image zoom toolbar (`−`, `100%`, `+`, `Fit`). — Unified `expand_user_path` (`~/` + `~\`) and restored the prior `Chat` / `Web Portals` tab upon closing Preview.
- **Settings & Web Portal Enhancements (`src/ui/settings.rs`, `src/ui/web_portal.rs`)**: — Added active (`●`) and configured (`✓`) badges on Settings provider pills, a scrollable multi-line `GtkTextView` for Custom System Prompt, portal URL validation + auto-`https://` normalization, and `"Clear Portal Cookies & Cache"`. — Replaced static portal URL labels with an editable URL navigation bar on Linux WebKitGTK & Windows WebView2 and implemented live `rebuild_tabs()` on macOS.
- **Export, Stopped Status, Updater Recovery & Cross-Platform Parity (`src/export.rs`, `src/daemon.rs`, `src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`, `src/cli_help.rs`, `scripts/install-*.sh|ps1`)**: — Upgraded `export::render_html()` to render full CommonMark/GFM via `pulldown_cmark` (sanitizing raw HTML and unsafe link schemes), added `suggested_export_filename()`, `.md`/`.html`/`.json` `FileFilter`s, preserved per-message `model` on JSON import, and kept import/export toast status visible for 4s. — Recorded `finish_reason: "stopped"` on canceled partial replies, added `"Retry"` on GUI update check failures, and preserved active background update download progress when closing & reopening TUI `:update`. — Added macOS `⌘` (`META_MASK`) shortcut dispatch & keycaps, dynamic runtime config/socket/DB paths in `src/cli_help.rs`, `-Uninstall` + running process cleanup + Start Menu shortcuts in `scripts/install-windows.ps1`, and SHA-256 verification + Homebrew guidance in `scripts/install-macos.sh`.

<a id="v0240"></a>

### `v0.24.0` (2026-12-12) — Polish & Parity

- **Feature Focus**: Issue #6 Native analyze_dir & Watchdogs, Search Pagination, Ctrl+F & Clipboard Image Paste
- **Summary**: Issue #6 Fix (`analyze_dir`, Agent Watchdog, Duplicate-Call Loop Breaker & Live Streaming Status) + Full-Text History Pagination, In-Thread `Ctrl+F`, Actionable Error Recovery, and Drag-and-Drop / Clipboard Image Paste.
- **Components Touched**: `src/agent.rs, src/daemon.rs, src/storage/db.rs, src/ai/mod.rs, src/ui/native_chat.rs`
- **Change Counts**: 5 Added, 0 Changed, 1 Fixed/Security

**Added**

- **Native Recursive Directory Analysis Tool (`src/agent.rs` — Fixes #6)**: — Added auto-allowed cross-platform `analyze_dir` tool (`{"path": "~/Downloads", "recursive": true, "top_files": 10}`) providing total files/subdirectories/bytes, created/modified date ranges, top-40 extension/file-type breakdown with sizes, percentages, and per-type date spans, and top-N largest files under a 250k-entry / 15-second budget. — Added modified timestamps (`YYYY-MM-DD`) to `list_dir_sync` and bounded timeouts via `run_blocking_with_timeout` across `find_largest_files`, `analyze_dir`, `list_dir`, and `read_file`.
- **Daemon-Backed Full-Text History Search & Pagination (`src/storage/db.rs`, `src/daemon.rs`, GUI & TUI)**: — Added `HistoryDb::list_conversations_paged(query, limit, offset)` searching both conversation titles and full message bodies beyond 100 entries. — Added `DaemonCmd::SearchConversations` / `DaemonEvent::SearchResults`, `"Load older chats…"` sidebar pagination in GUI (`src/ui/native_chat.rs`), and `'m: More'` + full-body server search in TUI `Modal::History` (`src/bin/hyprpilot-tui.rs`).
- **GUI In-Thread Find Bar (`src/ui/native_chat.rs`, `src/ui/window.rs`, `assets/style*.css`)**: — Added `Ctrl+F` find bar inside active conversations (`0 / 0` counter, `Enter` next / `Shift+Enter` prev / `Esc` close, `.hypr-find-match` / `.hypr-find-current` highlights, auto-scroll to active match).
- **GUI Drag-and-Drop & `Ctrl+V` Image Paste (`src/ui/native_chat.rs`)**: — Added `gtk4::DropTarget` (files/URIs) over the chat pane with `.hypr-drop-active` highlight and `Ctrl+V` clipboard `gdk::Texture` PNG capture straight into composer attachments.
- **Friendly Error Classification & Contextual Recovery (`src/ai/mod.rs`, GUI & TUI)**: — Added `classify_friendly_error()` with `ErrorRecoveryHint` (`OpenSettings`, `SwitchModel`, `Retry`, `CheckNetwork`), `Retry-After` extraction on HTTP 429 responses, contextual recovery buttons on GUI error cards, and actionable recovery hints on TUI error cards.

**Fixed**

- **Agent Mode Hang / Stuck Streaming on Directory Inventory Prompts (`src/daemon.rs`, `src/agent.rs`, `src/ui/native_chat.rs` — Fixes #6)**: — Extended `ToolTagStreamFilter` to also strip split fenced ```` ```tool_call ... ``` ```` blocks live during streaming. — Added 20-second SSE heartbeat status updates (`Waiting for <model> (Ns)`) and 120s/180s stall watchdog timeouts so stalled model turns fail gracefully instead of remaining wedged in `Streaming...`. — Added duplicate `(tool, args)` call signature detection across agent steps and a clear fallback notice when a model stops without writing summary prose after running tools. — Fixed GUI `apply_global_state` so `status_lbl` updates live with daemon `Running`, `Analyzing`, `Waiting`, and `SSH password` progress while streaming.

<a id="v0230"></a>

### `v0.23.0` (2026-12-12) — Cloud & Architecture

- **Feature Focus**: Custom Rust Axum Cloud Telemetry Server (Phase 1) & Opt-In Client Batching
- **Summary**: Custom Standalone Rust `axum` Telemetry Server (`server/`) & Privacy-First Opt-In Client Telemetry.
- **Components Touched**: `server/, src/telemetry.rs, src/daemon.rs, src/ui/settings.rs, src/bin/hyprpilot-tui.rs`
- **Change Counts**: 2 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Standalone Rust `axum` + SQLite Telemetry Server (`server/`)**: — Added decoupled `hyprpilot-telemetry-server` crate (`server/Cargo.toml` with `[workspace]`, `server/Dockerfile`, `server/README.md`) ready for Docker, Fly.io, Render, Railway, or systemd deployment. — Implemented `POST /v1/telemetry/events` (`64 KiB` body cap, in-memory per-IP rate limiting, strict schema v1 + RFC 4122 UUIDv4 + allowlisted events + path/email/URL PII stripping into UTC-day SQLite WAL `installations` and `daily_rollups`), `GET /v1/health`, bearer-protected `GET /v1/admin/summary`, and embedded dark-mode `/admin` analytics dashboard (`server/src/{config,schema,db,rate_limit,dashboard,lib,main}.rs`).
- **Opt-In Anonymous Client Telemetry (`src/telemetry.rs`, `src/storage/config.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: — Added `telemetry_enabled` (default **`false`**), `telemetry_install_id`, and `telemetry_endpoint` (plus `HYPRPILOT_TELEMETRY_URL` fallback) with zero new root Cargo dependencies. — Added pure-Rust `generate_uuid_v4()`, bounded 100-event ring buffer `TelemetryClient`, 25-event batch non-blocking `flush()`, and coarse `classify_api_error()`. — Recorded `session_start`, `chat_sent`, `tool_executed`, and `api_error_category` in `hyprpilotd` only when opted in, with a 6-hour periodic background flush and 2-second bounded shutdown flush. — Added `"Privacy & Telemetry"` Settings group (`Anonymous Usage Analytics` switch, URL setting, `"Reset ID"` button) in GUI and `:telemetry [on|off|status|reset|url <endpoint>]` in TUI. — Updated `.ai/CLOUD_SERVER_ARCHITECTURE.md` to reflect Phase 1 implementation (`server/`) while keeping Phase 2 (optional accounts + E2EE sync) documented for future work.

<a id="v0220"></a>

### `v0.22.0` (2026-12-12) — Smart Context & Web

- **Feature Focus**: Live Web Browsing Tools, Changelog-Aware Updates & Smart OS Environment Injection
- **Summary**: Issue #5 Fixes & Cross-Platform P0 UX Hardening (Updater Daemon Restart + PATH Sync, Viewport Wrapping + Gemini `<tool_call>` Tolerance, Quick Button Removal, Windows WebView2 Z-Order, Non-Blocking Bug Reporting, Settings Key Flush & TUI Bracketed Paste).
- **Components Touched**: `src/web.rs, src/context.rs, src/agent.rs, src/updater.rs, .ai/UX_CHECKLIST.md`
- **Change Counts**: 0 Added, 0 Changed, 0 Fixed/Security

<a id="v0210"></a>

### `v0.21.0` (2026-12-12) — Visual Redesign

- **Feature Focus**: Pixel-Level GUI/TUI Visual Audit & Typography, Spacing, Hover & Card Hierarchy Polish
- **Summary**: Live Web Browsing Integrity, Cumulative Multi-Version Changelogs, Intelligent OS Context Engine, Cloud Architecture Blueprint & End-to-End UX Audit.
- **Components Touched**: `assets/style*.css, src/ui/*, src/bin/hyprpilot-tui.rs, src/markdown.rs`
- **Change Counts**: 4 Added, 0 Changed, 5 Fixed/Security

**Added**

- **Live Web Browsing & Weather (`src/web.rs`, `src/agent.rs`, `src/daemon.rs`, `src/preview.rs`)**: — Added zero-API-key live tools `get_weather` (`wttr.in/?format=j1` with Open-Meteo geocoding/forecast fallback), `web_search` (DuckDuckGo HTML search with `uddg=` unwrapping + Wikipedia OpenSearch fallback), and `web_fetch` (1 MiB capped fetch converted to readable Markdown with `<noscript>`/`<svg>` stripping). — Enforced SSRF validation (`validate_public_url`, `validate_public_url_dns`, `is_public_ip`) blocking loopback, RFC1918 private networks, link-local/cloud-metadata (`169.254.169.254`), CGNAT, ULA, and multi-hop redirect targets to private IPs. — Auto-allowed read-only web tools (`classify_tool_call_with_policy`) whenever `web_search_enabled` is on (default `true`), independent of System Agent Mode. — Added stateful `ToolTagStreamFilter` holdback buffer in `src/daemon.rs` to stop split `<tool_call>` tags from leaking into live SSE deltas, live step progress broadcasts, and a max-step exhaustion notice (`MAX_AGENT_STEPS`).
- **Intelligent OS & Environment Context Engine (`src/context.rs`, `src/storage/config.rs`, `src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`)**: — Added `OnceLock`-cached `detect_environment()` capturing OS/distro, desktop environment, shell, package managers (`pacman`, `apt`, `brew`, `winget`, `choco`, etc.), dev tools, and local date/time/timezone. — Built layered `build_system_prompt()` so Windows/macOS prompts never receive Arch Linux instructions, added OS-aware Quick Mode labels (`Windows Quick` / `macOS Quick` / `Linux Quick`), OS-tailored Welcome suggestions, and specialized `agent_system_prompt_for(env)` + PowerShell/macOS read-only commands (`READ_ONLY_BINS`). — Added `web_search_enabled` (default `true`) and `smart_context` (default `true`) config settings with live GUI composer `Web` toggle (`web_btn` / `Alt+W`), TUI `:web` / `Alt+W` / clickable `[Web:ON/OFF]` badge, and immediate Settings toggles.
- **Cumulative Multi-Version Update Changelogs (`src/updater.rs`, `src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`)**: — Updated `src/updater.rs` to query GitHub Releases list (`/releases?per_page=30`), aggregate every intermediate non-draft/non-prerelease version skipped since `APP_VERSION` (e.g., `v0.14.0 → v0.21.0`), enrich from `CHANGELOG.md` ranges, and surface clear HTTP 403 rate-limit guidance. — Added in-app scrollable Markdown `"What's New"` dialog in GUI (`show_whats_new_dialog`, banner `"What's New"` button, and clickable update pills) and scrollable `Modal::Update` (`j`/`k`/`PgUp`/`PgDn`/mouse wheel) in TUI.
- **UX Audit & Cloud Server Blueprint (`.ai/UX_CHECKLIST.md`, `.ai/CLOUD_SERVER_ARCHITECTURE.md`, `.ai/README.md`)**: — Conducted a full user-story UX audit across 6 end-to-end journeys, recorded prioritized acceptance items in `.ai/UX_CHECKLIST.md`, and documented a `$0/mo` Cloudflare Workers + D1 + R2 analytics/sync server design (plus self-host `axum`/Turso option) in `.ai/CLOUD_SERVER_ARCHITECTURE.md`.

**Fixed**

- **Default Fallback Model IDs (`src/storage/config.rs`)**: Updated `DEFAULT_ANTHROPIC_MODEL` to `"claude-haiku-4-5"` and `DEFAULT_GEMINI_MODEL` to `"gemini-2.5-flash"` so first-run requests work before model discovery completes.
- **PDF Attachment Multi-Page Extraction (`src/attachments.rs`, `src/preview.rs`)**: Replaced `extract_pdf_text(path, Some(10))` (which extracted only page 10) with `extract_pdf_text_range(path, 1, 10)` and an empty-text guard for image-only/scanned PDFs.
- **Clean Base64 Prompt Stripping (`src/storage/db.rs`, `src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`)**: Used `extract_prompt_parts()` in `derive_title_from_prompt()`, user copy actions, and Edit/Branch loaders so inline `<!-- hyprpilot-img:... -->` payloads never leak into titles, clipboard copies, or branch editors.
- **Composer Send Sensitivity & TUI Retry UX (`src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`)**: Centralized attachment-aware `update_send_sensitivity()` in GUI, allowed attachment-only Enter sends in TUI, and added TUI `Ctrl+Shift+R` / Normal `R` / `:retry` / `:regen` + error-card retry hints.
- **Settings Persistence & Update Restart Race (`src/ui/settings.rs`, `src/ui/window.rs`)**: Prevented `connect_close_request` from reverting `linux_quick_mode` with stale values and removed `socket_path()` cleanly before spawning the updated binary on `"Restart Now"`.

<a id="v0200"></a>

### `v0.20.0` (2026-12-12) — Agent & System

- **Feature Focus**: Structured Agent Execution Cards, Blocked Empty-Shell Diagnostics & Accurate Status
- **Summary**: Cross-Surface Visual Overhaul (GTK4/Libadwaita GUI & Ratatui TUI) & Collapsible Claude Code Tool Cards.
- **Components Touched**: `src/agent.rs, src/daemon.rs, src/ui/native_chat.rs, src/bin/hyprpilot-tui.rs`
- **Change Counts**: 0 Added, 0 Changed, 0 Fixed/Security

<a id="v0192"></a>

### `v0.19.2` (2026-12-12) — Agent & System

- **Feature Focus**: Provider Config Visibility Across GUI/TUI & Full System Documentation Sync
- **Summary**: Agent Tool-Call Parsing Fix (Lightweight Models), Read-Only `wg`/`ip`/`nmcli` Support & Claude-Style Tool Command/Output Cards.
- **Components Touched**: `src/bin/hyprpilot-tui.rs, docs/manual/*, README.md`
- **Change Counts**: 0 Added, 0 Changed, 0 Fixed/Security

<a id="v0191"></a>

### `v0.19.1` (2026-12-12) — Agent & System

- **Feature Focus**: TUI Interactive `:config` Wizard Fix & System-Interactive Local/SSH Agent Mode
- **Summary**: Multi-Agent Audit Hardening (Security, Cross-Client Sync, UI/UX Polish) & Full Docs Refresh.
- **Components Touched**: `src/agent.rs, src/daemon.rs, src/ui/native_chat.rs, src/bin/hyprpilot-tui.rs`
- **Change Counts**: 0 Added, 0 Changed, 0 Fixed/Security

<a id="v0190"></a>

### `v0.19.0` (2026-12-12) — UI Modernization

- **Feature Focus**: Unified Modern GUI Shell Inspired by Claude/ChatGPT/Gemini, Portals & Issue Fixes
- **Summary**: System-Interactive Agent Mode (Local & SSH Tools, Remote Diffs, 3-Tier Safety Policy, Interactive Approval & SSH Password Prompts) + TUI `Ctrl+K` API Keys Discoverability.
- **Components Touched**: `src/ui/window.rs, src/ui/native_chat.rs, assets/style*.css`
- **Change Counts**: 2 Added, 0 Changed, 1 Fixed/Security

**Added**

- **System-Interactive Agent Engine (`src/agent.rs`, `src/daemon.rs`)**: — Added provider-agnostic multi-step tool calling (`MAX_AGENT_STEPS = 8`) in `hyprpilotd` working across OpenAI-compatible, Anthropic, and Gemini providers. — Built-in tools: `find_largest_files` (fast native recursive walker), `list_dir`, `read_file`, `write_new_file`, `ssh_read_file`, `diff_files` (local-vs-local and local-vs-remote SSH unified diff), `ssh_run`, and `run_shell`. — **3-Tier Safety Policy**: — **Hard-Blocked**: Catastrophic commands (`rm -rf /`, `rm -rf ~`, `mkfs`, `dd of=/dev/*`, fork bombs, `shutdown`/`reboot`, `chmod -R 777 /`) are permanently blocked and never offered for approval. — **Auto-Allow**: All read-only tools/pipelines and creating brand-new files (`write_new_file` when target does not exist) run automatically with live step narration. — **Interactive Approval**: Any command or tool that modifies or deletes existing files/state pauses and prompts the user with **Approve / Reject** in both GUI and TUI. — **Remote SSH & Interactive Password Prompts**: Tries passwordless `~/.ssh/config` & SSH agent (`BatchMode=yes`) first; if a host requires a password, pauses for a masked one-shot password prompt (held only in memory, never saved to disk) and authenticates via a temporary `SSH_ASKPASS` helper.
- **GUI & TUI Agent Controls (`src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`, `assets/style*.css`)**: — Added **Agent** toggle pill in GUI composer and `:agent` + clickable `Agent:ON/OFF` header badge in TUI. — Added inline Approval / SSH Password banner above the GUI composer and `Modal::AgentPrompt` in the TUI.

**Fixed**

- **TUI API Keys Discoverability (`src/bin/hyprpilot-tui.rs`)**: — Added global `Ctrl+K` shortcut, clickable `Ctrl+K: Keys` footer chip, Welcome screen missing-key banner, and Help modal (`?` / `F1`) shortcut + `:ex` command entries for `:keys` / `:apikey`, `:agent`, `:attach`, `:export`, `:import`, `:guide`, and `:bugs`.

<a id="v0180"></a>

### `v0.18.0` (2026-12-11) — Docs & Onboarding

- **Feature Focus**: Bundled HTML/TXT Installation Guides, API Key Onboarding & Settings Help
- **Summary**: Windows GUI Startup Fix, Interactive TUI API Key Manager, Provider Key Dimming & Model Token-Tier Colors (Fixes #4, Fixes #3).
- **Components Touched**: `docs/GETTING_STARTED.*, src/ui/settings.rs, src/bin/hyprpilot-tui.rs, .github/workflows/*`
- **Change Counts**: 2 Added, 0 Changed, 1 Fixed/Security

**Added**

- **Interactive TUI API Key Manager (`:keys` / `:apikey`, `src/bin/hyprpilot-tui.rs`, `src/storage/config.rs`)** (Fixes #4): — Added `Modal::ApiKeys` displaying every provider, masked key status (`✓ sk-a••••9x2z`, `○ Local`, `✗ No API key`), and the exact `config.toml` storage path. — Supports inline masked/revealed key editing (`Enter`/`e`, `Tab` to reveal/mask, `d` to clear) and direct access via `:keys` or pressing `a` inside the Provider Picker (`Ctrl+P`).
- **Dimmed Unconfigured Providers & Color-Coded Model Tiers (`src/ai/models.rs`, `src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`, `assets/style*.css`)** (Fixes #3): — Added `ModelTier` (`Free`, `Fast`, `Standard`, `Flagship`) and `classify_model_tier()` shared between GUI and TUI. — Providers without a configured API key are now visually grayed out with a `No key` / `[no key]` indicator in both the GUI provider dropdown and TUI Provider Picker. — Models are color-coded with tier badges (`Free` emerald, `Fast` sky blue, `Std` neutral, `Heavy` amber) in both GUI and TUI model pickers.

**Fixed**

- **Windows GTK4 GUI Startup & Runtime Paths (`src/main.rs`, `scripts/bundle-windows-gtk.sh`)** (Fixes #4): — Added `configure_windows_gtk_runtime()` on Windows before GTK4/GLib initializes: sets `GSETTINGS_SCHEMA_DIR`, `XDG_DATA_DIRS`, `GDK_PIXBUF_MODULEDIR`, and rewrites `loaders.cache` with absolute paths into `GDK_PIXBUF_MODULE_FILE` so `hyprpilot.exe` launches cleanly from any working directory, PATH, or Start Menu shortcut. — Defaults `GSK_RENDERER=cairo` on Windows (when unset) to prevent OpenGL/WGL/Vulkan driver crashes on laptops and virtualized GPUs. — Fixed `scripts/bundle-windows-gtk.sh` `loaders.cache` prefix stripping for MSYS2 Windows paths and added `%LOCALAPPDATA%\hyprpilot\gui-startup.log` panic logging.

<a id="v0170"></a>

### `v0.17.0` (2026-12-11) — Distribution & QA

- **Feature Focus**: Windows PowerShell Installer Rewrite & Cross-Platform Hotkey Fixes
- **Summary**: Embedded Microsoft Edge WebView2 HTML Rendering & Web Portals on Windows.
- **Components Touched**: `scripts/install-windows.*, .github/workflows/release.yml`
- **Change Counts**: 4 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Windows Embedded WebView2 Engine (`src/ui/win_webview.rs`)**: — Added `WinWebViewHost` using `gdk4-win32` (`gdk_win32_surface_get_handle`), `raw-window-handle`, and `wry` (WebView2) to host native Chromium child views directly inside the Windows GTK4 window (`HWND`), synchronized with GTK4 widget bounds, DPI scale factor, and visibility. — Added automatic `WebView2Loader.dll` discovery and bundling in `scripts/bundle-windows-gtk.sh` for self-contained MSYS2 UCRT64 Windows releases.
- **Live HTML / SVG Preview Panel on Windows (`src/ui/preview.rs`)**: — Local `.html`/`.htm` files (with Windows `\\?\` extended path normalization), inline HTML artifacts, and `.svg` documents now render live inside the Preview sheet via sandboxed Edge WebView2 (external `http`/`https` links open in the user's default browser).
- **Embedded Web Portals on Windows (`src/ui/web_portal.rs`)**: — Persistent multi-tab AI Web Portals (ChatGPT, Claude, Gemini, Perplexity, etc.) now run natively inside HyprPilot on Windows using Edge WebView2 with persistent cookies/storage under `data_dir()/webdata/webview2` and Back / Forward / Reload / Open External toolbar controls.
- **Inline HTML Artifact Actions & Cross-Platform Browser Fallback (`src/ui/markdown_gtk.rs`, `src/ui/mod.rs`)**: — Inline HTML code blocks in chat now provide **Open Live Preview** (launches directly in the WebView2 Preview panel on Windows) and **Open in Browser** (`open_html_in_browser`, writing a temp `.html` file and opening the system browser on Windows/macOS).

<a id="v0160"></a>

### `v0.16.0` (2026-12-11) — Distribution & QA

- **Feature Focus**: In-App Bug Reporter to GitHub Issues + Automated Issue Triage Pipeline
- **Summary**: Cycle 4 — Native Package Manager Distribution Manifests (Arch AUR `PKGBUILD`, macOS Homebrew Formula, Windows WinGet) & Release Automation.
- **Components Touched**: `src/bug_report.rs, src/ui/*, src/bin/hyprpilot-tui.rs`
- **Change Counts**: 1 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Native Package Manager Manifests (`packaging/aur/PKGBUILD`, `packaging/homebrew/hyprpilot.rb`, `packaging/winget/`, `scripts/gen-packaging.sh`)**: — Added Arch AUR `hyprpilot-bin` `PKGBUILD`, macOS Homebrew formula (`hyprpilot.rb`), and Windows WinGet 1.6.0 portable zip manifests (`NoorulIslam.HyprPilot`). — Added `scripts/gen-packaging.sh` and wired it into `.github/workflows/release.yml` to automatically stamp every release's version and real SHA-256 checksums into a `hyprpilot-packaging-<tag>.tar.gz` asset.

<a id="v0150"></a>

### `v0.15.0` (2026-12-11) — Distribution & QA

- **Feature Focus**: Animated Cross-Platform Installers (Linux/Windows/macOS) & Default Global Hotkeys
- **Summary**: Cycle 3 — Conversation Export (`.md`, styled `.html`, `.json`) & Import (`.json`) in GUI and TUI.
- **Components Touched**: `scripts/install-linux.sh, scripts/install-macos.sh, scripts/install-windows.*, packaging/*`
- **Change Counts**: 2 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Conversation Export & Import (`src/export.rs`)**: — Export any saved conversation to clean GitHub-flavored Markdown (`.md`), self-contained Obsidian Slate HTML (`.html`), or portable JSON (`.json`). — Import HyprPilot JSON exports (or standard `{role, content}` JSON message arrays) directly into SQLite `HistoryDb`.
- **GUI & TUI Controls (`src/ui/window.rs`, `src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`)**: — GUI overflow menu (`⋯`) → **Export Chat (.md/.html/.json)** and **Import Chat (JSON)** using native file dialogs. — TUI `:export [path.md|html|json]` and `:import <path.json>` commands.

<a id="v0140"></a>

### `v0.14.0` (2026-12-11) — Cross-Platform

- **Feature Focus**: Full Windows GTK4 + WebView2 GUI & Cross-Platform Tray/Hotkey Enablement
- **Summary**: Cycle 2 — File & Image Attachments (`+` Composer Button, `:attach` in TUI) + Native Multimodal Vision Across OpenAI, Anthropic, and Gemini.
- **Components Touched**: `src/platform/*, src/ui/web_portal.rs, .github/workflows/release.yml`
- **Change Counts**: 2 Added, 0 Changed, 0 Fixed/Security

**Added**

- **File & Image Attachments (`src/attachments.rs`)**: — Supports images (`png`, `jpg`, `jpeg`, `webp`, `gif`, up to 12 MB, base64-encoded), PDFs (text extracted via Poppler), and UTF-8 code/text files (up to 512 KB). — Translates attached images into native multimodal vision payloads for **OpenAI-compatible** (`image_url` data URI), **Anthropic Claude** (`image` base64 source block), and **Google Gemini** (`inlineData` part) in `src/ai/`. — Displays clean `[Image: filename.png]` labels in chat bubbles instead of raw base64.
- **GUI & TUI Attachment Controls (`src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`, `assets/style*.css`)**: — Added a `+` Attach button (`hp-plus-symbolic`) in the GUI composer toolbar opening a native file picker, with removable `.hypr-attach-chip` pills above the input. — Added `:attach <path>` and `:attach clear` in the TUI.

<a id="v0130"></a>

### `v0.13.0` (2026-12-11) — Cross-Platform

- **Feature Focus**: Cross-Platform OS Abstraction (`src/platform/`), CI Matrix Optimization & macOS/Windows Targets
- **Summary**: Cycle 1 — First-Run API Key Onboarding CTA, Claude/ChatGPT/Gemini GUI Visual Polish, and Workspace Cleanup.
- **Components Touched**: `src/platform/*, src/storage/config.rs, .github/workflows/release.yml`
- **Change Counts**: 1 Added, 1 Changed, 0 Fixed/Security

**Added**

- **First-Run API Key Onboarding Card (`src/ui/native_chat.rs`, `src/ui/window.rs`, `assets/style*.css`)**: — Automatically displays a sleek, non-intrusive `"Connect an AI provider to start chatting"` card on the Welcome screen whenever the active provider requires a token and has no API key yet, with 1-click **Add API Key** (opens Settings) and **Setup Guide** CTAs; auto-hides the moment a key is added or Ollama is selected.

**Changed**

- **Claude / ChatGPT / Gemini Visual Synthesis (`assets/style.css`, `assets/style_light.css`)**: — Refined Welcome hero typography (`32px`, tight `-0.4px` tracking) and elevated circular jump-to-latest pill (`border-radius: 999px`) across Dark & Light themes. — Cleaned up untracked local scratch directories (`examples/`, `shots/`).

<a id="v0122"></a>

### `v0.12.2` (2026-12-10) — Updates & CLI

- **Feature Focus**: Rich `--help` CLI Docs, Visible GUI/TUI Update Indicators & One-Click Self-Updater
- **Summary**: Bundled Cross-Platform Getting Started Guide (`GETTING_STARTED.html` & `.txt`) + In-App API Key Onboarding (GUI & TUI).
- **Components Touched**: `src/cli_help.rs, src/updater.rs, src/ui/window.rs, src/bin/hyprpilot-tui.rs`
- **Change Counts**: 2 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Bundled Platform & API Key Guides (`docs/GETTING_STARTED.html`, `docs/GETTING_STARTED.txt`)**: — Shipped alongside every platform release package (Arch Linux `.tar.gz`, Ubuntu/Debian `.deb` under `/usr/share/doc/hyprpilot/`, macOS `.tar.gz`, and Windows `.zip`). — Covers step-by-step installation per OS, free & paid API key generation (Gemini, Groq, OpenRouter `:free`, local Ollama, OpenAI, Anthropic, DeepSeek), adding keys via GUI Settings or TUI `config.toml`, shortcuts, updater, and bug reporting.
- **In-App Setup & API Key Guide (`src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`, `src/cli_help.rs`)**: — **GUI**: Overflow menu → **Setup & API Key Guide** modal with direct browser links to provider key portals, a one-click **Open Settings** button, and the exact shared `config.toml` path. — **TUI**: Added `:guide` (`:onboarding` / `:apikey`) command opening the formatted Markdown onboarding & API key guide directly in `Modal::MarkdownViewer`.

<a id="v0121"></a>

### `v0.12.1` (2026-12-10) — UX & Architecture

- **Feature Focus**: Conversation Export/Import, Branching Edits, Pinned Chats & Code Index Automation
- **Summary**: Windows Installer Quoting Fix + Bug Reporting Without `gh` CLI (Fixes #1).
- **Components Touched**: `src/export.rs, src/storage/db.rs, src/daemon.rs, scripts/gen_code_index.py`
- **Change Counts**: 0 Added, 0 Changed, 2 Fixed/Security

**Fixed**

- **Windows Installer (`scripts/install-windows.bat`, `scripts/install-windows.ps1`, `scripts/bundle-windows-gtk.sh`)**: — Moved the Windows installer logic out of an inline `cmd.exe` PowerShell string (where `cmd.exe` quote handling and `EnableDelayedExpansion` mangled `!Space` and nested quotes) into a dedicated `install-windows.ps1` invoked cleanly by `install.bat`.
- **Bug Reporting Without `gh` CLI (`src/bug_report.rs`, `src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`) — Fixes #1**: — Clarified zero-setup browser submission for users without `gh` CLI installed. — Added an optional **Direct GitHub API Token** (`PasswordEntryRow`, never saved to disk) for 1-click submission without `gh`. — Added **Track a browser-submitted issue #** in the GUI **Report a Bug** dialog and `:bugs track <N>` in the TUI (powered by GitHub's public unauthenticated Issues API) so users without `gh` still receive automatic in-app **Fixed** / **Rejected** notifications.

<a id="v0120"></a>

### `v0.12.0` (2026-12-10) — UX & Architecture

- **Feature Focus**: TUI Theme Tokens, Layout Presets, Multimodal Image Attachments & Streaming Code Copy
- **Summary**: Animated Cross-Platform Installers (Linux, macOS, Windows) with Default Keybindings + Built-in Bug Reporting, Diagnostics & Fix Notifications.
- **Components Touched**: `src/attachments.rs, src/markdown.rs, src/bin/hyprpilot-tui.rs, assets/style*.css`
- **Change Counts**: 3 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Animated Cross-Platform Installers (`scripts/install-linux.sh`, `scripts/install-macos.sh`, `scripts/install-windows.bat`)**: — Bundled as `install.sh` (Linux & macOS) and `install.bat` (Windows) inside every release archive with animated progress bars/spinners, proper OS install locations (`/usr/local/bin` or `~/.local/bin` on Linux, `/opt/homebrew/bin` + `/Applications/HyprPilot.app` on macOS, `%ProgramFiles%\HyprPilot` or `%LOCALAPPDATA%\Programs\HyprPilot` + PATH + Start Menu on Windows), and default shortcut setup (`Super+Space` GUI, `Alt+Space` TUI; plus GNOME `gsettings`, Hyprland, `skhd`, and Windows AutoHotkey v2 helper).
- **In-App Bug Reporter & Status Notifications (`src/bug_report.rs`, `src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`, `src/main.rs`)**: — Captures sanitized diagnostics (OS, arch, desktop, version/build, provider kind, model, daemon reachability — never API keys or chat history) and submits directly to GitHub Issues (via `HYPRPILOT_GITHUB_TOKEN`/`GITHUB_TOKEN` or `gh` CLI, with pre-filled browser fallback). — GUI overflow menu → **Report a Bug** modal (with expandable diagnostics preview & tracked bug history), TUI `:bug <title>` / `:bugs`, and CLI `--report-bug "<title>"`. — Automatically polls GitHub's public Issues API on startup for any bugs reported from this machine and notifies the user inside the app when their bug is marked **Fixed** or **Rejected**.
- **Automated Bug Triage & Release Notification Pipeline (`.github/workflows/bug-triage.yml`, `.ai/prompts/bug_triage.md`)**: — Validates and auto-labels incoming bug reports (`bug`, `triaged`, `priority:p1`/`p2`, `os:*`, or `needs-info` for incomplete reports), and automatically labels/closes `Fixes #N` issues as `fixed` when a release is published so reporters are notified in-app.

<a id="v0111"></a>

### `v0.11.1` (2026-12-10) — Visual Redesign

- **Feature Focus**: Cohesive TUI Modals, Sidebar Breathing Room, Hover Tooltips & Welcome Recents
- **Summary**: Self-Contained Windows x86_64 GTK4 GUI Release (`hyprpilot.exe` + MSYS2 UCRT64 DLL/Schema Bundle).
- **Components Touched**: `src/bin/hyprpilot-tui.rs, src/ui/window.rs, src/ui/native_chat.rs`
- **Change Counts**: 2 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Windows GTK4/Libadwaita GUI (`scripts/bundle-windows-gtk.sh`, `.github/workflows/release.yml`, `.github/workflows/ci.yml`)**: — Builds all four Windows binaries (`hyprpilot.exe`, `hyprpilot-tui.exe`, `hyprpilot-toggle.exe`, `hyprpilotd.exe`) natively on MSYS2 UCRT64 with `--no-default-features --features gui`. — Automatically bundles all transitive GTK4 / Libadwaita / GLib / Pango / Cairo / librsvg DLLs, compiled GSettings schemas, `gdk-pixbuf` loaders, and GLib helpers into a portable, zero-install `hyprpilot-v0.11.1-windows-x86_64.zip`.
- **Windows `.exe` Updater Relaunch (`src/ui/window.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: — Uses `platform::fs::binary_filename` when relaunching `hyprpilot.exe` / `hyprpilot-tui.exe` after an in-app update.

<a id="v0110"></a>

### `v0.11.0` (2026-12-10) — Visual Redesign

- **Feature Focus**: GUI Keyboard Shortcuts (`Ctrl+G`, `Ctrl+P`, etc.) & Dual-Theme Design Alignment
- **Summary**: Cross-Platform Support — Ubuntu / Debian (`.deb`), macOS Apple Silicon (GTK4 GUI + TUI), Windows x86_64 (TUI + Daemon), and Fast Cached Multi-OS CI.
- **Components Touched**: `src/ui/window.rs, src/ui/settings.rs, assets/style*.css`
- **Change Counts**: 1 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Cross-Platform Support (`feat/cross-platform`) — Ubuntu/Debian, macOS, and Windows**: — Added `src/platform/` abstraction layer (`ipc.rs`, `process.rs`, `fs.rs`, `clipboard.rs`, `desktop.rs`) supporting Unix domain sockets on Linux/macOS, authenticated loopback TCP IPC on Windows, cross-platform process detachment/relaunch, private file permissions, Windows safe `.exe` rename-aside replacement, and OS clipboard auto-detection (`wl-copy`, `xclip`/`xsel`, `pbcopy`, `clip.exe`, OSC 52). — Made `gui` (`gtk4`, `libadwaita`) and `web-portal` (`webkit6`) optional Cargo features (`default = ["gui", "web-portal"]`) and targeted `libadwaita v1_5` for Ubuntu 24.04 compatibility; added a browser-launcher Web Portals fallback when `web-portal` is disabled. — Added non-Hyprland desktop integration (`hyprpilot-toggle` IPC `TOGGLE`, system terminal auto-detection, and desktop-aware Settings UI on GNOME/KDE/X11/macOS/Windows). — Added `scripts/build-deb.sh` for Debian/Ubuntu `.deb` packaging. — Upgraded `src/updater.rs` with pure-Rust FIPS 180-4 SHA-256 verification and OS/arch-aware `.tar.gz`/`.zip` extraction. — Upgraded `.github/workflows/ci.yml` and `.github/workflows/release.yml` with multi-OS builds (Arch, Ubuntu 24.04 `.deb`, macOS Apple Silicon GTK4+TUI, Windows x86_64 TUI+Daemon), `Swatinem/rust-cache@v2`, `concurrency` cancellation, `paths-ignore`, and smart job gating so routine commits stay fast.

<a id="v0101"></a>

### `v0.10.1` (2026-12-10) — Visual Redesign

- **Feature Focus**: GTK4 Welcome Screen Recents, Sidebar Auto-Open & TUI `Ctrl+M` Keybind Fix
- **Summary**: Always-Visible Version & One-Click Update Indicators in GUI Sidebar, GUI Top Bar, and TUI Header Bar.
- **Components Touched**: `src/ui/window.rs, src/ui/native_chat.rs, src/bin/hyprpilot-tui.rs`
- **Change Counts**: 2 Added, 0 Changed, 0 Fixed/Security

**Added**

- **GUI Sidebar Footer & Top Bar Update Controls (`src/ui/window.rs`, `assets/style.css`, `assets/style_light.css`)**: — Added an always-visible version & update row (`vX.Y.Z` + `Check` / `Latest` / `→ vNEW` / `Restart` badge) in the sidebar footer right below `Settings`. — Added a compact top-bar update pill (`↑ vNEW` / `Restart vNEW`) in the `HeaderBar` when a newer version is available so updates stay visible and one-click installable even when the sidebar is collapsed. — Clicking either control when an update is available immediately downloads, SHA-256 verifies, and installs all four binaries with live progress, then switches to one-click `Restart`.
- **Clickable TUI Header Version & Update Pill (`src/bin/hyprpilot-tui.rs`)**: — Always displays the current version (`vX.Y.Z`) in the 1-row TUI header, transitioning to `vX.Y.Z → vNEW` in Terracotta when an update is available and `✓ Restart` once installed. — Registered `MouseAction::CheckOrInstallUpdate` on the header pill so clicking it checks for updates, immediately downloads & installs when an update is available, or restarts (`exec`) into the newly installed TUI.

<a id="v0100"></a>

### `v0.10.0` (2026-12-10) — Engineering Process

- **Feature Focus**: `.ai/` Engineering Knowledge Base, Detailed Changelog & Automated Release Workflows
- **Summary**: Built-in App Updater (GUI, TUI & CLI) and Rich Friendly CLI `--help` Across All Four Binaries.
- **Components Touched**: `.ai/*, CHANGELOG.md, .github/workflows/*`
- **Change Counts**: 2 Added, 0 Changed, 0 Fixed/Security

**Added**

- **Built-in Self-Updater (`src/updater.rs`, `src/ui/window.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: — Checks GitHub Releases (`noorulislam770/hyprpilot`) against `CARGO_PKG_VERSION`, downloads the architecture-matched release tarball (`hyprpilot-<tag>-linux-<arch>.tar.gz`), verifies its SHA-256 digest against `SHA256SUMS.txt`, and atomically replaces all four binaries (`hyprpilot`, `hyprpilot-tui`, `hyprpilot-toggle`, `hyprpilotd`) plus the desktop SVG icon without corrupting running processes. — **GUI**: Silent background check on launch reveals a sleek slide-down update banner (`.hypr-update-banner`) with `Update Now`, `Release Notes`, live download/verify/install progress, and one-click `Restart Now`; also accessible via the overflow menu (`Check for Updates`) and Settings → **Updates**. — **TUI**: Silent background check on connect shows a subtle `↑ vX.Y.Z` header badge + status notice; `:update` opens `Modal::Update` with release notes, live progress, and one-key `r` in-place restart (`exec`). — **CLI**: Added `--check-update` and `--update` flags to both `hyprpilot` and `hyprpilot-tui`.
- **Rich, Friendly CLI `--help` for All 4 Binaries (`src/cli_help.rs`, `src/main.rs`, `src/bin/hyprpilot-tui.rs`, `src/bin/hyprpilot-toggle.rs`, `src/bin/hyprpilotd.rs`)**: — Added comprehensive `--help` / `-h` output (overview, usage, every flag/mode, interactive commands, examples, config/data/socket paths, environment variables, and related binaries) to `hyprpilot`, `hyprpilot-tui`, `hyprpilot-toggle`, and `hyprpilotd`. — Added clear error messages on unknown flags instead of silently ignoring them.

<a id="v090"></a>

### `v0.9.0` (2026-12-10) — UI Modernization

- **Feature Focus**: Full GTK4 GUI Redesign (Headerbar, Message Cards, Modals & TUI Parity)
- **Summary**: Sprint 3 — TUI Compact Sidebar, Curated Footer, Empty-State Harmony, and Dark/Light Focus Parity.
- **Components Touched**: `src/ui/window.rs, src/ui/native_chat.rs, src/ui/preview.rs, assets/style*.css`
- **Change Counts**: 0 Added, 3 Changed, 0 Fixed/Security

**Changed**

- **TUI Compact History Sidebar (`src/bin/hyprpilot-tui.rs`)**: — Replaced 3-row boxed cards with clean 2-row cards (showing ~50% more conversations at once) with a Sky Focus (`theme::ACCENT_PRIMARY`) active left gutter and bold title, plus inline `★` pin and `⑂` branch badges. — Updated sidebar mouse hit-testing and scrollbar math to match the 2-row card stride.
- **TUI Quiet Footer, Empty State & Tips Default (`src/bin/hyprpilot-tui.rs`, `src/storage/config.rs`)**: — Curated the TUI footer to 5–6 context-relevant chips per mode (`Insert`, `Normal`, `Search`, `Command`) instead of a noisy 13-chip wall; removed unused `MouseAction` variants (`ToggleZen`, `CycleFocus`, `Quit`). — Added a time-of-day greeting (`✦ Good morning/afternoon/evening`) to the TUI empty state for GUI parity without duplicating the header's `provider · model` metadata. — Changed `TuiConfig.show_tips` default to `false` (still toggleable anytime via `:tips` or Help Tab 5).
- **Light-Theme Token Alignment & `:focus-visible` Rings (`assets/style_light.css`, `assets/style.css`)**: — Aligned Light-theme `.model-badge` (`#9E4725` Terracotta) and `.hypr-edit-banner` (`#1B5D8C` Sapphire Focus) to `.ai/DESIGN_SYSTEM.md`. — Added keyboard `:focus-visible` Sky/Sapphire Focus outlines across `.hypr-header-action`, `.suggestion-chip`, `.hypr-mode-chip`, `.hypr-welcome-recent-card`, and `.hypr-recents > row`.

<a id="v080"></a>

### `v0.8.0` (2026-12-10) — UI Modernization

- **Feature Focus**: Ratatui TUI Overhaul, Modal Polish & Spaced Chat History Sidebar
- **Summary**: Sprint 2 — Conversation Management (Rename & Pin), Thread/Table/Artifact Polish, and Settings & Web Portal Hardening.
- **Components Touched**: `src/bin/hyprpilot-tui.rs`
- **Change Counts**: 3 Added, 2 Changed, 0 Fixed/Security

**Added**

- **Rename & Pin conversations across Daemon, GUI & TUI (`src/storage/db.rs`, `src/daemon.rs`, `src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`)**: — Idempotent SQLite migration adds `pinned` and `parent_conversation_id` to `conversations`, sorting pinned threads first (`ORDER BY pinned DESC, updated_at DESC, id DESC`). — Added `DaemonCmd::RenameConversation`, `DaemonCmd::SetConversationPinned`, and backward-compatible `WireConversation.pinned` / `is_branch` fields (`#[serde(default)]`). — GUI Recents rows now include a `"Pinned"` group, a pin icon (`hp-pin-symbolic`), and a hover `⋯` overflow menu (`Pin/Unpin`, `Rename` dialog, `Delete`). — TUI supports `:rename <title>`, `:pin`, and `p` to toggle pin in `Modal::History`.
- **Settings `"Test"` connection button (`src/ui/settings.rs`)**: Tests the selected provider's credentials/endpoint in the background and reports model count and round-trip latency in ms.
- **One-click `Retry` on failed replies & streaming cursor (`src/ui/native_chat.rs`)**: Error cards now include an inline `Retry` button (`regenerate_last_reply`), and active Markdown streams show a subtle pulsing Terracotta `▍` cursor.

**Changed**

- **Thread tables, artifact titles & auto-titles (`src/ui/markdown_gtk.rs`, `src/storage/db.rs`, `assets/style*.css`)**: — Inline artifacts now extract real titles from HTML/SVG `<title>` tags or Markdown `# Heading` lines instead of generic labels. — GFM tables render with tinted header cells (`.md-table-th`), row dividers (`.md-table-td`), and subtle alternating row shading (`.md-table-row-alt`). — `derive_title_from_prompt` strips leading markdown markers/code fences and trims cleanly on word boundaries.
- **Settings safety & Shortcuts dialog (`src/ui/settings.rs`, `src/ui/window.rs`, `src/ui/web_portal.rs`)**: — Deleting a provider profile now requires confirmation via `adw::AlertDialog`. — Collapsed `"Add Custom Provider"` behind an `adw::ExpanderRow` and unified `.hypr-success-banner` / `.hypr-error-banner` classes on Hyprland hotkey actions. — Split multi-shortcut entries in the Keyboard Shortcuts dialog into individual `.hypr-keycap` pills separated by `/`. — Web Portal `Back` and `Forward` buttons automatically enable/disable based on `can_go_back()` / `can_go_forward()`.

<a id="v070"></a>

### `v0.7.0` (2026-12-10) — Stability & Docs

- **Feature Focus**: Maintainer Manual Call Graphs, TUI Panic Fix & Visual Surface Hardening
- **Summary**: Sprint 1 Design Engineering Overhaul (GUI + TUI): fixes silent CSS breakage, unifies 100% bundled `hp-*-symbolic` icons, declutters the Welcome/Header/Composer chrome, adds the TUI `:edit` picker modal + GUI branch indicator, and upgrades TUI Markdown & layout to truecolor Obsidian Slate parity.
- **Components Touched**: `src/manual.rs, docs/manual/08_code_index.md, src/bin/hyprpilot-tui.rs`
- **Change Counts**: 3 Added, 2 Changed, 2 Fixed/Security

**Added**

- **TUI `:edit` prompt picker modal (`src/bin/hyprpilot-tui.rs`)**: Running `:edit` without a number on chats with 2+ user prompts opens `Modal::EditPicker` (`↑/↓`, `1-9`, `Enter`, mouse click, `Esc`) to pick any earlier prompt to edit and branch.
- **GUI branch indicator in Recents (`src/ui/native_chat.rs`, `assets/style*.css`)**: Branched conversations strip the noisy `" (branch)"` suffix in the Recents title and show a Sky Focus `⑂` badge (`.hypr-recent-branch-badge`).
- **7 new bundled `hp-*-symbolic` icons (`src/ui/icons.rs`)**: Added `hp-settings-symbolic`, `hp-chevron-left-symbolic`, `hp-chevron-right-symbolic`, `hp-refresh-symbolic`, `hp-external-link-symbolic`, `hp-server-symbolic`, and `hp-pin-symbolic` so zero unbundled theme icons remain in `src/ui/`.

**Changed**

- **GUI Header, Sidebar & Welcome Declutter (`src/ui/window.rs`, `src/ui/native_chat.rs`, `assets/style*.css`)**: — Styled `adw::ViewSwitcher` inside a Linear/Raycast segmented track (`.hypr-switcher-track`) with an elevated active pill. — Made `New chat` a borderless flat nav row and `Search chats` recessed until focus; updated sidebar footer to `"Settings [Ctrl ,]"` for visual symmetry. — Hid redundant `"New chat"` header title on the empty Welcome page, removed the permanent `:checked` Sky Focus outline from `sidebar_btn` (`.hypr-sidebar-toggle`), removed duplicate model caption text and `↻` button from the composer cluster, and delayed the `"Connecting to hyprpilotd..."` banner by `250ms` to prevent startup flash. — Gated `.hypr-welcome-recent` to only display when the sidebar is collapsed and positioned it below the suggestion chips so the hero greeting stays anchored.
- **TUI Quiet Chrome & Truecolor Markdown (`src/markdown.rs`, `src/bin/hyprpilot-tui.rs`)**: — Replaced all raw 16-color `Color::Light*` ANSI constants in `src/markdown.rs` with `.ai/DESIGN_SYSTEM.md` Obsidian Slate truecolor RGB tokens. — Reduced the TUI header from a 3-row boxed bar to a sleek 1-row borderless bar (`theme::BG_HEADER`), reclaiming 2 vertical rows for the transcript. — Simplified verbose parenthetical Composer and Models border titles to `" Prompt "`, `" Normal "`, `" Streaming "`, and `" Models "`.

**Fixed**

- **Unclosed CSS block comments (`assets/style.css`, `assets/style_light.css`)**: Closed malformed `/* ---` headers that had silently disabled `.code-copy-btn`, `.code-preview-btn`, and `.claude-pill-toggle` in both dark and light themes.
- **TUI historical model attribution & display-width hitboxes (`src/bin/hyprpilot-tui.rs`)**: Used `m.model` per historical message instead of always displaying the active model; aligned wrapped multi-line user prompt continuation rows with a clean hanging indent; replaced `.chars().count()` with `UnicodeWidthStr::width()` across header/footer/copy/preview/sidebar layout calculations.

<a id="v061"></a>

### `v0.6.1` (2026-12-02) — Reliability

- **Feature Focus**: Daemon `BUILD_ID` Handshake & Safe Multi-Client Replaceability
- **Summary**: Finishes the visual QA pass that was interrupted during v0.6.0.
- **Components Touched**: `src/daemon.rs, build.rs`
- **Change Counts**: 0 Added, 0 Changed, 4 Fixed/Security

**Fixed**

- **Header no longer overflows on narrow windows (`src/ui/window.rs`)**: an `adw::Breakpoint` at `max-width: 720sp` switches the sidebar to overlay mode, makes the Chat / Web Portals switcher icon-only, and caps the chat title at 10 characters. The default title cap drops from 28 to 20 characters.
- **`Ctrl+U` (clear composer) could panic with a `RefCell` double borrow (`src/ui/native_chat.rs`)**: the buffer is now cleared after `borrow_mut()` is dropped, because the composer's `changed` handler borrows the pane state.
- **`Ctrl+K` / `Ctrl+G` history search did not always focus the search entry**: focus is grabbed again on the next main-loop tick, after `OverlaySplitView` has mapped the revealed sidebar.
- **Missing window icon when running without `make install` (`src/ui/icons.rs`)**: the bundled `dev.noor.HyprPilot.svg` is written to the runtime icon cache together with the `hp-*` symbolic icons.

<a id="v060"></a>

### `v0.6.0` (2026-12-02) — Stability & Docs

- **Feature Focus**: Interactive Preview Engine Hardening & Rustdoc Reference Portal
- **Summary**: Release v0.6.0
- **Components Touched**: `src/preview.rs, src/manual.rs, docs/*`
- **Change Counts**: 1 Added, 1 Changed, 0 Fixed/Security

**Added**

- **Unified non-Vim shortcuts in the GUI (`src/ui/window.rs`, `src/ui/native_chat.rs`, `src/ui/preview.rs`)**: — Added `Ctrl+G` / `F4` / `Alt+H` (alongside `Ctrl+K`) to open the sidebar and focus chat history search. — Added `Ctrl+P` / `F2` / `Alt+P` to switch AI provider and `Ctrl+M` / `F3` / `Alt+M` to switch AI model via searchable composer dropdowns. — Added `Ctrl+R` / `F5` (refresh models), `Ctrl+L` (toggle Linux Quick mode), `Ctrl+O` (open local file chooser in Preview), `Ctrl+Y` (copy last assistant reply), `Ctrl+U` (clear composer), `Ctrl+X` (stop active stream when no text is selected), `Ctrl+Shift+R` (regenerate last reply), `Ctrl+Shift+E` (edit & branch last prompt), `Alt+Up`/`Down` (recall prompt history), `Alt+1`/`2` (view switch), and `F1` / `Ctrl+?` (**Keyboard Shortcuts** dialog + menu entry).

**Changed**

- **GUI Preview toggle shortcut (`src/ui/window.rs`)**: Moved preview sheet toggle from `Ctrl+P` to `Ctrl+E` (matching the TUI) alongside `Ctrl+3`, freeing `Ctrl+P` for provider switching.

<a id="v052"></a>

### `v0.5.2` (2026-12-02) — Reliability

- **Feature Focus**: Concurrent Multi-Chat Streaming & Per-Message Model/Latency Stats
- **Summary**: GUI header logo, automatic sidebar open on startup & fullscreen, welcome recent chats, button hover tooltips across the GUI, and TUI `Ctrl+M` Insert-mode model switcher fix.
- **Components Touched**: `src/daemon.rs, src/ai/mod.rs, src/storage/db.rs`
- **Change Counts**: 2 Added, 1 Changed, 1 Fixed/Security

**Added**

- **GUI welcome recent chats (`src/ui/native_chat.rs`, `assets/style*.css`)**: On a new chat, the welcome screen shows up to 3 most recent conversations above the time-of-day greeting (seeded immediately from SQLite history on startup and kept synced via `refresh_history`).
- **GUI button hover tooltips (`src/ui/*.rs`)**: Added descriptive hover tooltips across remaining header/menu actions (`Sidebar toggle (Ctrl+B)`, `More options`, switcher, menu rows), inline artifact tabs, PDF preview controls, Web Portal tabs, edit-banner Cancel, and Settings buttons/pickers.

**Changed**

- **GUI startup, fullscreen & header logo (`src/ui/window.rs`)**: — The chat history sidebar now opens automatically on startup and whenever entering fullscreen mode (`connect_fullscreened_notify`). — Added the `✦ HyprPilot` brand mark to the headerbar (`hypr-header-brand`) whenever the sidebar is collapsed/closed.

**Fixed**

- **TUI `Ctrl+M` in Insert mode (`src/bin/hyprpilot-tui.rs`)**: Removed `KeyCode::Char('m')` from the Insert-mode newline shortcut (`Ctrl+J` / `Shift+Enter` / `Alt+Enter`) so `Ctrl+M` reliably opens the Model switcher modal while typing.

<a id="v051"></a>

### `v0.5.1` (2026-11-30) — Reliability

- **Feature Focus**: Daemon Lifecycle Guards & Graceful Client Reconnect
- **Summary**: Release v0.5.1
- **Components Touched**: `src/daemon.rs`
- **Change Counts**: 0 Added, 0 Changed, 2 Fixed/Security

**Fixed**

- **The daemon crashed when the GUI and TUI were open together after an upgrade.** A GUI still running the previous build saw the new daemon's build ID, sent `QuitDaemon`, and killed the daemon mid-chat. It then spawned a new daemon from disk, which also didn't match its build, and the loop repeated, disconnecting the TUI each time. An unforced `QuitDaemon` is now ignored while another client is connected or a reply is streaming. `hyprpilot-tui --quit` still always stops the daemon (`force: true`).
- Clients reap the `hyprpilotd` process they spawn, so a daemon that exits early (for example because another one already owns the lock) no longer stays behind as a zombie.

<a id="v050"></a>

### `v0.5.0` (2026-11-29) — Foundation

- **Feature Focus**: Shared `hyprpilotd` Session Daemon, Multi-Provider AI & Live Preview Pane
- **Summary**: Completes the 2026-11-29 review backlog: reliability fixes for Stop, config saving, daemon upgrades and reconnects, plus edit-and-branch and TUI layout presets.
- **Components Touched**: `src/daemon.rs, src/ai/*, src/preview.rs`
- **Change Counts**: 5 Added, 4 Changed, 15 Fixed/Security

**Added**

- **Edit & branch**: — Edit any earlier prompt and resend it. HyprPilot creates a new `"<title> (branch)"` chat with the conversation up to that point; the original chat is never modified. — GUI: the Edit button on a user message, with a banner above the composer that has a Cancel button. — TUI: `:edit [N]`. — Implementation: new `DaemonCmd::BranchFrom` and `HistoryDb::branch_conversation`.
- **TUI layout presets**: `:layout save <name>`, `:layout load <name>`, `:layout delete <name>` and `:layout list`. Each preset stores the pane split, preview side and Zen mode under `[layouts.<name>]` in `tui.toml`.
- **App icon and launcher entries**: — `assets/dev.noor.HyprPilot.svg` is installed into the user's `hicolor` theme. — The new `dev.noor.HyprPilot.desktop` and `dev.noor.HyprPilotTui.desktop` match the Wayland app IDs. They replace the old `hyprpilot*.desktop` files. — The icon ships in the release tarballs.
- **Per-provider `max_output_tokens`** sets the output cap for providers that require one (Anthropic). The default is now 8192 (was a hard-coded 4096).
- **TUI clipboard fallback**: without `wl-copy` (SSH, X11), copies go to the terminal clipboard via OSC 52.

**Changed**

- **Default Anthropic model** is now `claude-opus-5-5` (was `claude-sonnet-4-20250514`, with a `claude-3-5-haiku-latest` fallback).
- **Minimum supported Rust** is now declared: `rust-version = "1.92"`.
- **`unicode-width`** is now a direct dependency. It was already in the lockfile.
- **Protocol**: — `DaemonEvent::Hello` gained `replaceable` (default `true`, so older daemons are still replaced). — New `DaemonCmd` variants: `BranchFrom`, `SaveLayout`, `LoadLayout`, `DeleteLayout`.

**Fixed**

- **Stop now cancels the provider request**: the HTTP connection closes, so no further tokens are generated or billed. Before, only the relay stopped while the request kept running. The partial answer is kept; a stop before the first token saves nothing (no `[Stopped]` placeholder).
- **Config changes no longer overwrite each other**: — The daemon re-reads `config.toml` and `tui.toml` before every change it saves. — GUI Settings reloads from disk when it opens. — Before, a model switch or quick-mode toggle could revert edits made in Settings or by hand.
- **Two installs no longer kill each other's daemon**: a client from a different build replaces `hyprpilotd` only when the daemon is idle or its binary was upgraded on disk. Otherwise it shares the running daemon.
- **GUI no longer freezes at startup** while the daemon is spawned; the connection is made in the background.
- **TUI reconnects without freezing**: it retries forever with backoff. A prompt the daemon never acknowledges no longer locks the input.
- **Settings stays responsive** while hotkeys are applied (`hyprctl reload` runs in the background).
- **`hyprpilot --preview <relative path>`** now works when the GUI was started from another directory.
- **Custom-header authentication** now works for Anthropic and Gemini providers without a token.
- **Hyprland binds now work when the install path contains spaces or quotes** (the command is quoted and escaped).
- **Failed or stopped requests no longer break the next request** to providers that require alternating turns.
- **Long reasoning pauses no longer time out**: the idle read timeout went from 90 s to 300 s.
- **Model lists are complete for Anthropic and Gemini** (paginated).
- **TUI**: — CJK text and emoji are measured as two columns, so they no longer overflow panes. — Scroll limits in the viewers, the copy picker and the `--view` pager match the wrapped text. — The terminal is always restored after an error or a panic. — Long chats are no longer re-parsed every frame.
- **GUI IPC**: a client that connects and never writes can no longer block later toggle requests.
- **External links** open through GTK (`UriLauncher`) instead of a never-reaped `xdg-open` process.

**Security**

- **Sandboxed previews**: HTML/SVG previews of model output run with: — no automatic popups; — no cross-file reads from `file://` pages; — clicked links opened in the default browser instead of inside the preview. The isolated web session from v0.4.0 is kept.

<a id="v041"></a>

### `v0.4.1` (2026-11-29) — Foundation

- **Feature Focus**: Hyprland Geometry Clamping & Toggle Window State Restoration
- **Summary**: The conversation column now uses the window width, and stale docs are corrected.
- **Components Touched**: `src/hyprland/*, src/bin/hyprpilot-toggle.rs`
- **Change Counts**: 0 Added, 0 Changed, 1 Fixed/Security

**Fixed**

- **GUI conversation column was too narrow on wide windows (`src/ui/native_chat.rs`)**: The thread and composer were capped at a fixed 780px, leaving about 60% of a wide window empty. The column is now proportional: 84% of the chat area, clamped to 760–1200px so lines stay readable. It follows window resizes and sidebar toggles.

<a id="v040"></a>

### `v0.4.0` (2026-11-29) — Foundation

- **Feature Focus**: Ratatui TUI Companion (`hyprpilot-tui`) & Live Terminal File Previews
- **Summary**: Redesigned GUI chat window and the preview engine moved into the conversation.
- **Components Touched**: `src/bin/hyprpilot-tui.rs, src/markdown.rs`
- **Change Counts**: 1 Added, 2 Changed, 2 Fixed/Security

**Added**

- **Bundled icon set (`src/ui/icons.rs`)**: `hp-*-symbolic` icons installed to `~/.cache/hyprpilot/icons/`, so the UI renders the same under any icon theme.

**Changed**

- **GUI chat window redesign (`src/ui/native_chat.rs`, `src/ui/markdown_gtk.rs`, `src/ui/window.rs`, `assets/style*.css`)**. It combines the strongest patterns from Claude, ChatGPT, DeepSeek, and Kimi: — **New chat**: a time-of-day greeting with the composer **centered** under it and suggestion chips below. The composer docks to the bottom once a conversation starts. — **Messages**: right-aligned user bubbles with hover Copy and **Edit in composer**. Assistant replies are unboxed reading text under an avatar, name, and model chip, with an action bar (Copy, Regenerate on the newest reply only, response stats). — **Streaming**: an animated "Thinking" indicator until the first token, then **Markdown rendered live** as tokens arrive (throttled) instead of raw text. — **Code blocks**: cleaner cards with a language label and an icon Copy button that confirms with a check mark. — **Composer**: a rounded card with a Linux Quick mode chip, compact provider and model pickers, refresh, and a round **Send / Stop** button. A muted model and key-hint line sits below it. — **Jump to latest**: a floating button appears when you scroll up. — **Header**: sidebar toggle, title, Chat / Web Portals switcher, a file-preview button, and one **overflow menu** (Settings, Fullscreen, Hide, Quit). This replaces a row of ambiguous icons.
- **Preview engine moved into the chat (`src/ui/markdown_gtk.rs`, `src/ui/window.rs`, `src/ui/preview.rs`)**: The right-hand preview side panel is gone. — `html`, `svg`, and `markdown` code blocks in replies render as **inline artifacts**: live previews inside the message with Preview / Code tabs, Copy, and Expand. — Expand, `Ctrl+P` / `Ctrl+3`, the header file button, and `--preview` open the full viewer as a **sheet over the conversation** in the same window. `Esc` closes it. — Only the newest reply opens artifacts on the Preview tab; older replies start on Code, so long histories don't spawn a web view per artifact.

**Fixed**

- **Broken icons under non-Adwaita themes**: under Breeze and similar themes, the Chat / Web Portals tabs and other controls showed "missing image" glyphs, because GTK falls back only to `hicolor`.
- **Duplicate error text**: a failed reply is no longer repeated in the status line above the composer when the thread already shows the new error card.

**Security**

- **Isolated previews**: model-generated HTML and SVG previews, inline and in the viewer, now run in an **ephemeral WebKit network session**. They no longer share cookies or storage with signed-in Web Portals.

<a id="v030"></a>

### `v0.3.0` (2026-11-29) — Foundation

- **Feature Focus**: SQLite Chat History, Multi-Provider Registry & Custom System Prompts
- **Summary**: Redesigned GUI Recents sidebar and a fix for recent chats not opening in the main window.
- **Components Touched**: `src/storage/*, src/ai/*`
- **Change Counts**: 0 Added, 2 Changed, 1 Fixed/Security

**Changed**

- **GUI Recents sidebar redesign (`src/ui/native_chat.rs`, `assets/style.css`, `assets/style_light.css`)**: Replaced the heavy bordered two-line chat cards with flat single-line rows grouped by recency (**Today**, **Yesterday**, **Previous 7 days**, **Previous 30 days**, **Older**). The open chat is marked with a Sky Focus tint and a 2px accent bar; streaming chats show a pulsing Terracotta dot. Delete buttons appear only on hover, keyboard focus, or for the open chat. Model and last-activity time moved into row tooltips. The green "New chat" button became a quiet full-width action with a `Ctrl N` keycap. The sidebar header lines up with the 56px header bar, and the inner frame margins are gone. Rows are now real `ListBox` activations, so arrow keys + Enter work, and rows carry accessible labels. The dark and light themes follow the design-system palette.
- **IPC**: `WireConversation` gained an optional `updated_at` (RFC 3339) field (`#[serde(default)]`, backward compatible) to power the recency groups.

**Fixed**

- **GUI: clicking a recent chat did not change the main view (`src/ui/native_chat.rs`, `src/ui/window.rs`)**. There were three causes: — Opening a chat from the shared sidebar never switched away from **Web Portals**, so the thread loaded out of sight. The window now switches to the Chat view and closes an overlaid sidebar on narrow windows. — When the GUI had no daemon connection, the click was silently dropped. It now renders the saved thread directly from the local SQLite history and reconnects in the background. — A daemon `Shutdown` (also sent when a newer build replaces the daemon) left the GUI holding a dead connection forever. The GUI now reconnects, spawning the new daemon.

<a id="v021"></a>

### `v0.2.1` (2026-11-29) — Foundation

- **Feature Focus**: WebKitGTK Web Portal Mode & Hyprland Config Sync Fixes
- **Summary**: Patch release from a full-codebase review: prevents config/token loss, keeps unsaved GUI Settings edits, hardens TUI CLI parsing, and documents the four-binary release layout. No config, database, or IPC changes; upgrading from 0.2.0 needs no migration.
- **Components Touched**: `src/ui/web_portal.rs, src/hyprland/*`
- **Change Counts**: 0 Added, 0 Changed, 6 Fixed/Security

**Fixed**

- **Config data-loss guard (`src/storage/config.rs`, `src/daemon.rs`, `src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`)**: A `config.toml` / `tui.toml` that failed to parse used to fall back silently to defaults (`load().unwrap_or_default()`); the next model, provider, portal, or Quick Mode change then saved those defaults over the user's providers and API tokens. New `AppConfig::load_or_recover` / `TuiConfig::load_or_recover` first copy the unreadable file to `<name>.broken-<unix-secs>` (mode `0o600`) and log the parse error with the backup path.
- **GUI Settings edits no longer discarded (`src/ui/native_chat.rs`, `src/ui/settings.rs`)**: Every daemon `GlobalSnapshot` re-read `config.toml` into the shared config, wiping unsaved edits (theme, default view, Esc behaviour, system prompt, providers) made in the open Settings dialog. The reload is now skipped while the dialog is open (`settings_dialog_open()`); the dialog still saves on close.
- **TUI one-shot argument validation (`src/bin/hyprpilot-tui.rs`)**: Mistyped flags (`--verison`, `-v`) and non-existent file paths (`notes.md`) were sent to the AI provider as prompts and saved to history. They now fail with a usage hint (exit code 1); prompts beginning with `-` can be sent after `--` (`hyprpilot-tui -- -rf meaning`).
- **TUI inspector model click (`src/bin/hyprpilot-tui.rs`)**: Clicking the scrolled Models list selected the wrong model because the list's scroll offset was ignored.
- **Reproducible CI & release builds (`.github/workflows/*.yml`, `scripts/docs.sh`, `scripts/release.sh`)**: All builds use `--locked`; `ci.yml` no longer masks lockfile drift with `|| cargo test`; `docs.sh` drops `--offline` only when `CI=true`, replacing the `sed` patch in `ci.yml` and fixing the same latent issue in `release.yml`; release notes no longer include the trailing `---` changelog separator.
- **README (`README.md`)**: Documented all four binaries (including `hyprpilotd`), GitHub Release download + checksum verification, runtime dependencies (`poppler`, `wl-clipboard`, supported terminals), CLI usage, upgrade behaviour, full data/config paths, config recovery, and the release process.

<a id="v020"></a>

### `v0.2.0` (2026-11-29) — Foundation

- **Feature Focus**: Native AI Chat Pane, Streaming Markdown & Instant Hotkey Toggle
- **Summary**: Comprehensive architectural hardening, TUI/GUI visual & behavioral unification, AI multi-agent engineering workspace, semantic CLI versioning, and automated GitHub Release binary publishing.
- **Components Touched**: `src/ui/native_chat.rs, src/bin/hyprpilot-toggle.rs`
- **Change Counts**: 6 Added, 2 Changed, 5 Fixed/Security

**Added**

- **AI Multi-Agent Workspace (`.ai/`) & Root Entry (`AGENTS.md`)**: — `.ai/README.md`, `.ai/ARCHITECTURE.md`, `.ai/DESIGN_SYSTEM.md`, `.ai/CONVENTIONS.md`, `.ai/TASKS.md`, `.ai/history/SESSION_LOG.md`, and reusable specialist prompts in `.ai/prompts/` (`architecture-audit.md`, `qa-verification.md`, `ui-ux-cohesion.md`) so any AI model or engineer can immediately inspect invariants, color tokens, design rules, and session history. — Updated `CONTEXT.md` to match `v0.2.0` daemon/UI architecture.
- **Semantic Versioning & `--version` CLI Support (`src/lib.rs`, all 4 binaries)**: — Exported `hyprpilot::APP_VERSION` (`env!("CARGO_PKG_VERSION")`). — Added `--version` / `-V` flags across `hyprpilot`, `hyprpilot-tui`, `hyprpilotd`, and `hyprpilot-toggle`, including `HYPRPILOT_BUILD_ID` output where applicable, plus version branding in Help/Manual UI headers.
- **Release & CI Automation (`.github/workflows/`, `scripts/release.sh`, `CHANGELOG.md`)**: — Added `CHANGELOG.md` with complete itemized version history. — Added `.github/workflows/ci.yml` (offline-clean Arch Linux test, doc, and release build verification). — Added `.github/workflows/release.yml` (triggers on `v*.*.*` tags or manual dispatch, extracts matching `CHANGELOG.md` notes, runs `cargo test` + `./scripts/docs.sh check`, builds optimized release binaries, generates SHA-256 checksums, publishes `hyprpilot-vX.Y.Z-linux-x86_64.tar.gz` + stable rolling `hyprpilot-linux-x86_64.tar.gz`, and marks the release as GitHub `Latest`). — Added `scripts/release.sh` with `--dry-run`, `--skip-push`, and `--upload-gh` modes for local validation, packaging into `dist/v<VERSION>/`, binary installation into `~/.local/bin/`, and git tag creation.
- **Maintainer Documentation Portal (`docs/manual/`, `scripts/gen_code_index.py`, `scripts/docs.sh`)**: — Full architectural manual with SVG diagrams (`docs/assets/*.svg`), automated complete codebase symbol & call-graph indexing across 26 files (`08_code_index.md`, `code_ref/*.md`), HTML source viewer pages, and strict `./scripts/docs.sh check` / `serve` workflows.
- **TUI Editing, Search & Preview Controls (`src/bin/hyprpilot-tui.rs`)**: — Added char-indexed `input_cursor` with `Left`/`Right`/`Home`/`End`/`Delete`/`Ctrl+A`/`Alt+E`, multi-line `Shift+Enter`/`Alt+Enter` newlines, `Alt+Up`/`Down` prompt history recall, muted composer placeholder, `pending_send` guard, and clickable `[■ Stop (Ctrl+X)]` button during streaming. — Added live `/` filtering inside Provider, Model, and History modals (`q` to close, `r` to fetch models, `d` to delete chats in History modal, and helpful empty-state rows). — Added Preview toolbar navigation (`[◀]`, `[▶]`, `[Copy (y)]`, `[Full]`, `[×]`), `Copy All (y)` click hitbox in `Modal::PreviewFull`, and expanded Help Tab 5 configurator to all 16 settings/keybinds (adding `help` and `new_chat` bindings).
- **GUI UX Enhancements (`src/ui/`)**: — Added composer placeholder overlay, automatic empty/offline `send_btn` disabling, `pending_send` debounce, uniform 2x2 welcome suggestion chips (`set_homogeneous(true)`), live welcome model badge sync, `.hypr-empty-state` sidebar hints, and `adw::AlertDialog` conversation deletion confirmation. — Added `ProviderKind` selector (`OpenAiCompatible`, `Anthropic`, `Gemini`), unique provider/portal ID deduplication, live provider selector refresh, profile deletion (`Delete Profile`), active Web Portal tab persistence (`SetActivePortal`), portal load spinner, click-to-copy URL pill, and non-clobbering model fetches in Settings.

**Changed**

- **TUI & Markdown Visual Cohesion (`src/bin/hyprpilot-tui.rs`, `src/markdown.rs`)**: — Calibrated all terminal colors to the shared Obsidian Slate + Sky Focus (`#69BEE1`) + Terracotta (`#D97757`) + Emerald (`#76D098`) palette, eliminating unreadable raw `Color::DarkGray`/`Color::White`. — Quieted header badge noise (solid fill strictly on `Mode` and active `Live` badges), added active conversation title to the transcript border, and added a `+?:?` overflow indicator in narrow footers. — Redesigned chat history sidebar rows into 2-line cards with top/bottom breathing margins and 1-row card separation. — Preserved blockquote (`"▎ "`) and code gutter (`"▍ "`) prefixes across wrapped lines and rendered `"error"` responses as structured callout cards.
- **GTK4 Theme & Stylesheets (`assets/style.css`, `assets/style_light.css`, `src/ui/markdown_gtk.rs`)**: — Rebuilt dark and light GTK stylesheets to match the Obsidian Slate palette with distinct `.hypr-preview-info`, `.hypr-preview-error`, `.hypr-success-banner`, `.hypr-error-banner`, and `.hypr-composer-placeholder` classes. — Made inline `<code>` spans theme-aware via `adw::StyleManager::is_dark()` and auto-reset `Copy` / `Copy All` button labels back after `1.4s`.

**Fixed**

- **Daemon Lockstep Handshake, Concurrency & Crash Resistance (`src/daemon.rs`, `build.rs`, `Cargo.toml`)**: — Hashed all `src/**/*.rs` + `Cargo.toml` in `build.rs` so client/daemon `BUILD_ID` mismatch upgrades always trigger on source changes. — Enforced lockstep `DaemonEvent::Hello` -> `DaemonCmd::Handshake` startup with `read_line_unbuffered` so initial `GlobalSnapshot`/`ConversationSync` frames are never dropped in `BufReader`. — Added `hyprpilotd.daemon.lock` and `hyprpilotd.spawn.lock` PID lockfiles with `0o700` runtime directory permissions to eliminate competing daemon races. — Added `tokio` `"signal"` graceful shutdown (`SIGTERM`/`SIGINT`/`QuitDaemon`) with SQLite WAL checkpointing (`checkpoint_wal`) replacing abrupt `std::process::exit(0)`. — Stopped volatile `message_stats_cache` loss by migrating SQLite `messages` (`model`, `stats_json`); guarded `spawn_stream_task` against zombie writes after `DeleteConversation`; preserved prior replies in `RegenerateLast` until replacement succeeds; preserved `local_notice` across `GlobalSnapshot`; prevented valid active model overrides in `spawn_daemon_fetch`; fixed false auto-preview opens when switching chats.
- **Security & Atomicity (`src/storage/config.rs`, `src/ui/mod.rs`)**: — Implemented `write_atomic_file` creating temp files with `0o600` permissions *before* writing API keys/headers (`fsync` + atomic `rename`); removed hardcoded Gemini model string rewrites. — Spawned a reaper thread (`child.wait()`) for `wl-copy` in both GUI and TUI to prevent `<defunct>` zombie processes.
- **AI SSE & Preview Fixes (`src/ai/*`, `src/preview.rs`)**: — Switched SSE reader to raw byte buffering (`Vec<u8>`) before UTF-8 decoding (fixes split multi-byte characters and parses trailing EOF data lines without trailing `\n`) with explicit HTTP connect/read timeouts (`15s`/`90s`). — Coalesced consecutive same-role turns for Anthropic and Gemini, concatenated all Gemini `parts`, and added OpenAI HTTP 400 fallback without `stream_options`. — Hash-keyed rendered PDF PNG cache filenames by `(canonical_path, mtime)` with a 24-file LRU cap and skipped HTML comments/`<script>`/`<style>` blocks cleanly.
- **TUI Scrollbars, Keybinds, Search & Hitboxes (`src/bin/hyprpilot-tui.rs`)**: — Introduced `render_inner_scrollbar` so inner modal/sidebar scrollbars never overwrite headers, tabs, or footers. — Fixed `start_mode = "normal"`, `show_tips = false`, dynamic custom `keybinds` dispatch, `1:1` `[Copy]` block alignment via `extract_fenced_blocks`, transcript `Search` jumping cleanly to match `1/N` (instead of skipping to `2/N`), exact substring/drag column highlighting, left-side preview focus click, `Ctrl+W` invalid follow-up fallthrough, `PreviewFull` kind-aware width rendering, and `CopyPicker`/`CopyLines` scrolling.
- **GUI Async I/O, IPC & Libadwaita Markup (`src/main.rs`, `src/ui/*`)**: — Eliminated GUI single-instance socket unlink race in `src/main.rs` and offloaded `snapshot_and_save_geometry()` off the GTK main thread. — Moved PDF inspection/rendering/text extraction and file reads in `PreviewPane` to worker threads with `render_gen` stale guards; encoded `file://` URIs via `gio::File::uri()`. — Fixed Web Portal deleted-`WebView` leakage in `WebPortalPane::rebuild_tabs`, restored active chat title on view switches, fixed table Pango tag leaks in `markdown_gtk.rs`, and escaped Libadwaita Pango markup strings cleanly (`--self-test` zero warnings).

<a id="v010"></a>

### `v0.1.0` (2026-11-28) — Foundation

- **Feature Focus**: Initial Hyprland GTK4/Libadwaita Shell, Web Portals & Keybind Sync
- **Summary**: Initial public implementation and multi-client daemon unification of HyprPilot.
- **Components Touched**: `src/ui/window.rs, src/main.rs, Cargo.toml`
- **Change Counts**: 6 Added, 0 Changed, 0 Fixed/Security

**Added**

- Native GTK4 + Libadwaita GUI (`hyprpilot`) with Claude-inspired layout, WebKitGTK 6.0 persistent web portals (`ChatGPT`, `Claude`, `Copilot`, `Gemini`, `DeepSeek`), inline Pango Markdown cards, code syntax cards, Stop/Regenerate controls, Dark/Light themes, and graphical Settings with Hyprland shortcut recorder.
- Fast Hyprland keybind toggle (`hyprpilot-toggle`) supporting floating 50% centered launch, saved workspace/monitor-clamped geometry restoration, Kitty font zoom preservation, and Lua/`.conf` Hyprland rule generation (`--install-hyprland`).
- Multi-format built-in preview engine (`HTML`, `SVG`, `PDF` via Poppler, `Markdown`, `Images`, plain/code files) accessible in-chat via `Preview ↗` or CLI (`--preview`, `--render`, `--view`).
- Ratatui Terminal UI (`hyprpilot-tui`) featuring Neovim/Emacs modal editing (`Insert`, `Normal`, `Search`, `Command`), Zen mode + configurable 3-pane workspace, artifact preview pane, Clean Section Copy & Visual Line-Range modals, Model Specs modal, interactive 5-tab Help & Configurator, and `~/.config/hyprpilot/tui.toml`.
- Shared multi-chat session daemon (`hyprpilotd`) with SQLite WAL history (`HistoryDb`), concurrent per-chat SSE streaming (`OpenAI-compatible`, `Anthropic`, `Gemini`), automatic lightweight model ranking, and real-time multi-client event broadcasting.
- Behavior integration suite (`tests/behavior_integration.rs`) and `--self-test` GTK verification mode.

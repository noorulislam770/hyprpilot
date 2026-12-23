# Session & Engineering History Log

Chronological decision & engineering ledger so any AI model or maintainer has complete context.

---

## v0.35.0 — Native Anthropic/Gemini Tools, MCP Client, OS Keyring, Failover Priorities, Workspace Context & Ubuntu 22.04 TUI (2026-12-23)

- **Wave 1 — Core zero-dependency upgrades**:
  - **Native tool calling for Anthropic & Gemini (`src/agent.rs`, `src/ai/{anthropic,gemini,mod}.rs`)**: Extracted shared `builtin_tool_specs` emitting OpenAI, Anthropic (`input_schema`), and Gemini (`functionDeclarations` + `toolConfig`) schemas identically. Added streaming `tool_use`/`input_json_delta` and `functionCall` conversion to canonical `<tool_call>` XML, `StreamEvent::Activity` keep-alives, and 1-retry HTTP 400 fallback without `tools`.
  - **Auto-Failover priority order & cooldown memory (`src/storage/config.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Added `failover_provider_order`, `DaemonCmd::SetFailoverOrder`, per-provider `QuotaOrRateLimit` cooldown tracking (`Retry-After` clamped 15–300s, default 60s), Settings priority row, and TUI `:failover order <ids|clear>` / `:failover status`.
  - **Editable adaptive profile notes & E2EE profile sync (`src/profile.rs`, `src/sync.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Added persistent `user_notes`, `DaemonCmd::UpdateUserProfileNotes`, Settings editor, TUI `:profile notes [text|clear]`, and AES-256-GCM sync inside `PortableSettingsSync` (`merge_synced_profile`, zero server changes).
  - **Per-project workspace instructions (`src/context.rs`, `src/storage/config.rs`, `src/daemon.rs`, `src/ui/{native_chat,settings}.rs`, `src/bin/hyprpilot-tui.rs`)**: Discovers `.hyprpilot.md`, `.hyprpilot`, or `AGENTS.md` upward to `.git` or `$HOME` (UTF-8 safe truncation at 4,000 chars); wired `cwd` on `SendPrompt`/`BranchFrom`, Settings toggle, and TUI `:workspace [on|off]`.
  - **Release workflow resilience (`.github/workflows/release.yml`)**: Added `include_macos` and `macos_runner` (`macos-latest`/`macos-15`/`macos-14`) `workflow_dispatch` inputs plus 45-minute build timeouts while keeping tag pushes strictly requiring all platforms.
- **Wave 2 — MCP client & OS keyring**:
  - **Pure-Rust MCP client (`src/mcp.rs`, `src/agent.rs`, `src/ai/*.rs`, `src/context.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Supports `stdio` (process-tree guarded line-delimited JSON-RPC 2.0) and Streamable HTTP (`application/json` + `text/event-stream` with `Mcp-Session-Id`). Exposes tools as `mcp__<server>__<tool>` across OpenAI/Anthropic/Gemini with approval gating, Holotable `mcp` domain, GUI **Settings → MCP Servers**, and TUI `:mcp [list|refresh|add|toggle|remove]`.
  - **Opt-in OS Keyring backend (`src/platform/keyring.rs`, `src/storage/config.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Moves API keys and sync tokens out of `config.toml` into `secret-tool` (Linux), `/usr/bin/security` (macOS), or PowerShell DPAPI (Windows) via `@keyring` sentinels with graceful fallback.
- **Included from `main`**: Ubuntu 22.04 TUI-only edition (PR `#16`, `6869f4f` + `a87e24d`).

## Unreleased — Ubuntu 22.04 TUI Edition (PR `#16`, rebased)

- **Why**: A user on Ubuntu 22.04.5 (GNOME 42 on Wayland, glibc 2.35) had installed the 24.04 `hyprpilot_0.29.0_amd64.deb`. apt accepted it, but every binary exited at load time with `GLIBC_2.38/2.39 not found`. Ubuntu 22.04 has GTK 4.6 and libadwaita 1.1, but the GUI uses about 25 widgets and APIs that need GTK 4.14 and libadwaita 1.5 (`ToolbarView`, `AlertDialog`, `OverlaySplitView`, `Breakpoint`, `SwitchRow`, `EntryRow`, `FileDialog`, `UriLauncher`, `CssProvider::load_from_string`). WebKitGTK 6.0 is available on 22.04 as a backport.
- **Decision**: Support Ubuntu 22.04 with the TUI only, without backporting the GUI. Backporting would need parallel UI code paths across about 7k lines. The non-GUI binaries already build with `--no-default-features`.
- **Changes**: `gui_binary_available()` plus a TUI fallback in `toggle_or_launch`. `build-deb.sh --tui-only` builds the `hyprpilot-tui` package, and the full `.deb` now declares version minimums (`libc6 >= 2.39`, `libgtk-4-1 >= 4.14.0`, `libadwaita-1-0 >= 1.5.0`, `libwebkitgtk-6.0-4 >= 2.46.0`). The installer chooses the edition by glibc version and by running each binary with `--version`, warns about GNOME's Super+Space input-source binding, and two existing bugs are fixed (exit status 1 from the EXIT trap; the shortcut note lost in a subshell). New `ubuntu-2204-tui` CI job and `build-ubuntu-2204-tui` release job.
- **Verified on 22.04**: `cargo test --locked --no-default-features` passed 97 tests with 0 warnings. The release binaries need at most `GLIBC_2.34`. The TUI `.deb` builds and contains only the three binaries. A sandboxed `install.sh` run (temporary HOME, stub `gsettings`) installed the TUI edition, skipped a GUI binary that could not load, set both GNOME shortcuts, printed the conflict note and exited 0. `hyprpilot-toggle` opened the TUI in a terminal while the broken `/usr/bin/hyprpilot` was on `PATH`. Not run locally: `docs.sh check`, because rustdoc for the GUI needs the GTK dev headers, and CI covers it.

## v0.34.1 — Multi-Hop SSH, Daemon Isolation & Rotating GZIP Logs (2026-12-22)

- **Multi-hop SSH & pipe reaping (`src/agent.rs`, `src/daemon.rs`)**: Replaced `-o BatchMode=yes` with an isolated `0o700`/`0o600` per-hop `SSH_ASKPASS` helper (`SSH_ASKPASS_REQUIRE=force`, `ServerAliveInterval=10`, `ServerAliveCountMax=2`, `NumberOfPasswordPrompts=1`), hop label extraction (`parse_ssh_prompt_target`), host-key prompt detection, per-hop in-memory password prompting, and `ProcessGroupKillGuard` + 250ms post-exit pipe draining to prevent hangs on orphaned `ProxyJump`/grandchild processes.
- **Daemon isolation & shutdown panic fix (`src/platform/process.rs`, `src/daemon.rs`)**: Added `isolate_daemon_process()` (`SIGTTIN`/`SIGTTOU`/`SIGPIPE` ignored + `setsid()`), `setsid()` in `detach_command()`/`isolate_child_command()`, fixed the shutdown Tokio reactor panic inside `runtime.block_on(async { tokio::time::timeout(...).await })`, replaced bare `.lock().unwrap()` calls in `handle_daemon_cmd`, and added 5s client socket write timeouts.
- **Rotating GZIP daemon logs (`src/logging.rs`, `src/storage/config.rs`, `src/cli_help.rs`)**: Added owner-only (`0o600`) structured logging to `daemon_log_dir()` with daily/5 MiB rotation, pure-Rust RFC 1952 GZIP compression (`.gz`), and automatic 30-day archive pruning on startup, rollover, and every 6 hours.
- **Validation**: `cargo test --offline --locked` passed (`127` lib + `21` TUI + `6` integration = `154 passed`), zero compiler/doc warnings, `python3 docs/site_gen/gen_site.py --check` (`78 HTML pages`), and `hyprpilot --self-test` (`GUI_SELF_TEST_OK`).

## v0.34.0 — Auto-Failover Mode & Adaptive Prompt Context (2026-12-21)

- **Auto-Failover Mode (`src/storage/config.rs`, `src/ai/mod.rs`, `src/daemon.rs`, `src/ui/{native_chat,settings,window}.rs`, `src/bin/hyprpilot-tui.rs`, `assets/style*.css`)**: Added `AppConfig.auto_failover` (default `false`), token/quota/context/output-cutoff classification (`TokenFailureKind`, `compact_history_for_context_limit`, `extract_retry_after_secs`), `build_failover_candidates` (strictly honoring `route_agent_tasks_to_local`), one same-model retry followed by dynamic mid-task provider switching with handoff context, `StreamProviderSwitched`, GUI `Failover` chip (`Alt+F`) + Settings switch, and TUI header badge + `:failover [on|off]`.
- **Adaptive Prompt Context (`src/profile.rs`, `src/context.rs`, `src/storage/{config,db}.rs`, `src/sync.rs`, `src/daemon.rs`, `src/ui/{native_chat,settings}.rs`, `src/bin/hyprpilot-tui.rs`)**: Added local `0o600` `~/.config/hyprpilot/user_profile.toml` summarizing OS/tooling, recurring topics (tech, Linux, finance, etc.), and answer style after ≥5 new user messages + 2 min idle (30 min cooldown) with secret/attachment redaction, optional 20s-bounded LLM refinement, subtle notice (`"Updated your prompt preferences for better answers"`), system prompt injection via `build_system_prompt_with_profile`, E2EE sync, Settings `Refresh`/`Reset`, and TUI `:profile [on|off|refresh|clear]`.
- **Validation**: `cargo test --offline --locked` passed (`121` lib + `21` TUI + `6` integration = `148 passed`), zero compiler/doc warnings, `python3 docs/site_gen/gen_site.py --check` (`77 HTML pages`), and `hyprpilot --self-test` (`GUI_SELF_TEST_OK`).

## v0.33.0 — Unbounded Agent Steps & Auto-Allow Safe Navigation/Search/New Files (2026-12-21)

- **Removed 8-step ceiling (`src/agent.rs`, `src/daemon.rs`, `scripts/gen_design_docs.py`)**: Replaced `MAX_AGENT_STEPS = 8` loop with an unbounded step counter (status shows `Running (step N): ...` / `Analyzing tool results (step N • ...)`), kept Stop/stall-watchdog/duplicate-loop protections, and added `tool_call_may_mutate_state` so successful mutations clear `seen_tool_signatures` for follow-up reads.
- **Expanded safe auto-allow rules (`src/agent.rs`)**: Added lexical `is_protected_system_path`, safe heredoc stripping (`strip_safe_heredocs`), `cd`-aware local new-file redirection handling (`echo hi > new.txt`, `cat << 'EOF' > new.txt ...`), local `mkdir`/`touch` on non-protected paths, harmless `/dev/null`/`2>&1`/`1>&2` redirections, navigation/builtins (`cd`, `pushd`, `popd`, `true`, `false`, `test`, `[`, `[[`, `export`, bare `env`, `command`/`time`), read-only inspection tools, safe `awk`, expanded read-only `git`, and `tar -t`/`unzip -l`. Existing-file overwrites, protected/sensitive paths (`~/.ssh`, `/etc`, etc.), shell substitutions, and remote SSH writes still require approval.
- **Validation**: Added unit test `auto_allows_navigation_search_and_new_file_creation_while_guarding_overwrites` and 10-step daemon test `daemon_runs_more_than_eight_tool_steps_without_stopping`; `cargo test --offline --locked` passed (`106` lib + `21` TUI + `6` integration = `133 passed`).

## v0.32.1 — Groq Native Tool Calling, Empty-Turn Diagnostics & Windows PATH Self-Test (2026-12-20)

- **Issue `#17` (`src/agent.rs`, `src/ai/{mod,openai_compat}.rs`, `src/daemon.rs`, `src/ui/native_chat.rs`)**: Declared OpenAI `tools`/`tool_choice: "auto"` schemas under active tool policies so Groq `openai/gpt-oss-120b` no longer fails with `"Tool choice is none, but model called a tool"`. Added multi-chunk `delta.tool_calls` assembly into canonical `<tool_call>` XML, `StreamEvent::Activity` stall-watchdog keep-alives on `delta.reasoning`/`delta.reasoning_content`/tool chunks, `x_groq.usage` extraction, HTTP 400 `failed_generation` recovery, legacy `tools`/`stream_options` fallback, and unconditional post-layout scrolling for GUI error cards.
- **Issue `#15` (`src/ai/gemini.rs`, `src/daemon.rs`)**: Surfaced Gemini `promptFeedback.blockReason`, converted empty/malformed-tool-call non-cancelled turns into actionable errors (without persisting blank assistant rows), and broadcast clear status notices when a prompt arrives while a stream or approval prompt is active.
- **Issue `#11` & CI (`scripts/install-windows.{bat,ps1}`, `.github/workflows/ci.yml`)**: Removed the trailing-backslash `-SourceDir "%~dp0"` quoting bug from the `.bat` wrapper, extracted pure PATH helpers with non-fatal uninstall warnings, added `-SelfTestPath` to native PowerShell CI on Windows, and dropped the duplicate headless test pass on `macos-latest`.
- **Housekeeping**: Fast-forwarded `main` to `e73f15d`, updated stale `/home/noor/hyprpilot` references in `.ai/` to `/mnt/shared126/hyprpilot`, and refreshed `.ai/ARCHITECTURE.md`. Left Ubuntu 22.04 (`#13` / PR `#16`) untouched per user request.
- **Validation**: `cargo test --offline --locked` (104 lib, 21 TUI, 6 integration = 131 passed), `cargo check --offline --locked --no-default-features`, `./scripts/docs.sh check`, and `python3 docs/site_gen/gen_site.py --check` (`76 HTML pages`) all pass with zero warnings.

## v0.32.0 — Star Wars Tactical Holotable & Engineering Telemetry Inspector (2026-12-17)

- **GTK4 Tactical Holotable (`src/ui/holotable.rs`, `src/ui/markdown_gtk.rs`, `src/ui/native_chat.rs`, `src/ui/window.rs`, `assets/style*.css`)**: Replaced the basic trace card with a Cairo vector holographic canvas (`SYS`, `FS`, `WEB`, `SSH`, `DIFF` hex emitters, animated cubic Bezier photon packets, sonar radar rings, pure-Cairo vector status icons, hover callouts, inline Engineering Telemetry Inspector Deck, and `Ctrl+T`/`Cmd+T` `960×640` pan/zoom modal) with strong draw-func state ownership + weak widget refs.
- **Ratatui TUI HUD & Braille Topology (`src/markdown.rs`, `src/bin/hyprpilot-tui.rs`)**: Upgraded inline traces to an animated `[AI CORE] ══▸ ...` schematic pipeline and added `Modal::HoloGraph` (`:holo` / `Ctrl+T`) with Braille topology, domain filtering (`f`), node stepping (`←`/`→`), scrollable telemetry inspector, and command/output copy (`c`/`y`).
- **Telemetry & Exports (`src/agent.rs`, `src/daemon.rs`, `src/export.rs`)**: Extended `ToolTraceNode` with backward-compatible fields (`turn`, `domain`, `risk`, `target`, `args_preview`, `output_preview`, `output_bytes`, `truncated`, `started_at_ms`, `duration_ms`), populated across all daemon lifecycle events, and stripped internal `hyprpilot-trace` fences from Markdown/HTML exports.
- **Validation & live fixes**: Tested both GUI and TUI end-to-end against an isolated live daemon + mock SSE backend (`GUI_TEST_CAPTURE_OK`, zero `Gtk-WARNING`s; `TUI_TEST_CAPTURE_OK`), fixing stacked-turn vertical spacing (`pad_y = 34.0`), lock-bracket clearance, and TUI Braille right-border label clamping. `cargo test --offline --locked` (99 lib, 21 TUI, 5 integration), `cargo check --offline --locked --no-default-features`, `./scripts/docs.sh check`, `python3 docs/site_gen/gen_site.py --check`, and `hyprpilot --self-test` all pass.

## v0.31.0 — Cross-Provider Tool Execution Graph (2026-12-17)

- **Agent and Web Search observability (`src/agent.rs`, `src/daemon.rs`)**: Added structured per-call trace nodes and live lifecycle events, including approval/password waits, execution, and terminal outcomes. Purpose labels are user-facing task cues, not hidden reasoning.
- **GTK and TUI (`src/ui/markdown_gtk.rs`, `src/ui/native_chat.rs`, `src/markdown.rs`, `src/bin/hyprpilot-tui.rs`)**: Added compact expandable GTK execution graphs, inline TUI graphs, and `:trace` to expand/compact tool outputs. Completed traces persist with assistant replies; model history and copied replies omit the internal metadata.
- **Validation and release**: `cargo test --offline --locked` passed (95 library, 20 TUI, 5 integration tests); docs check and GTK self-test passed. Commit `1fe5c3e` was tagged and pushed as `v0.31.0`; GitHub Actions published 13 release assets for Linux, macOS Apple Silicon, and Windows. Telemetry deploy workflow passed.

## v0.30.0 — Agent Prompt Timeout & Daemon Diagnostics (2026-12-16)

- **Issue #15 investigation**: Local conversation history near the issue timestamp shows a request to check `libpcap` on `server128` over SSH, followed by two “do it” prompts with no assistant reply. The previous daemon launch redirected stderr to `/dev/null`; no daemon log or matching journal/OOM entry was found, so this is a likely trigger rather than a confirmed root cause.
- **Fix**: Approval and SSH-password prompts now expire after five minutes, and daemon stderr is captured in a private `~/.local/state/hyprpilot/daemon.log` with one 2 MB rotated backup. Passwords and command contents are not logged.
- **Validation**: `cargo test --offline --locked` passes (92 library, 19 TUI, 5 integration); telemetry server tests pass (9 tests); maintainer docs and the generated portal check pass (75 HTML pages). Includes prompt response/timeout and log rotation/privacy tests. Issue #15's root cause remains unconfirmed pending a reproduction.
- **Release**: Commit `f170548` (co-authored by Muhammad Iqrash Qureshi) published as `v0.30.0` with 13 assets. Telemetry server `v0.3.1` deployed and health-checked. All release builds and cross-platform CI passed; Windows GUI self-test runs from the staged bundle after follow-up `166ebce`.

## v0.30.0 — Local AI Offload (2026-12-16)

- **Issue #12 (`src/daemon.rs`, `src/attachments.rs`, Settings)**: Added opt-in Agent Mode routing to a selected loopback OpenAI-compatible provider, with explicit errors and no cloud fallback. Added optional local PDF/image parsing through LiteParse's OCRia Nano-1 backend (Markdown, first 10 pages, bounded output); GUI and TUI attachment loading run in background workers.
- **Validation**: `cargo check --offline --all-targets`, full `cargo test --offline` (89 library, 19 TUI, 5 integration), and `./scripts/docs.sh check` pass. OCRia inference was not run: this machine's `lit` resolves to LLVM's test runner, not LiteParse; the parser now detects that collision and reports setup guidance.

## v0.30.0 — GUI Zoom Controls (2026-12-16)

- **Issue #9 (`src/ui/mod.rs`, `src/ui/window.rs`, `src/storage/config.rs`)**: Added app-local GTK stylesheet zoom from 70% to 180%, Ctrl/Cmd + `+` / `-` / `0` shortcuts, Ctrl/Cmd + mouse-wheel support, overflow-menu controls, and a persisted `gui_zoom_percent` preference. Existing zoom remains unchanged for preview content.
- **Validation**: Full offline tests, `./scripts/docs.sh check`, and `hyprpilot --self-test` pass. The zoom key/wheel gestures were not manually exercised.

## v0.30.0 — Windows GUI & Installer Follow-up (2026-12-16)

- **Issues #10/#11 (`.github/workflows/ci.yml`, `scripts/install-windows.ps1`)**: Added the live GUI self-test to the native Windows GTK CI job. Expanded PATH-update error handling so failures while reading, composing, or writing the PATH remain non-fatal and end with manual instructions.
- **Validation**: Linux checks and native Windows CI pass; PowerShell near-limit PATH execution remains unverified.

## `v0.29.1` — Public Documentation Portal & Reliability Fixes (2026-12-16)

- **Static docs portal (`docs/site_gen/`, `/docs/`)**: Built a dependency-free generator over the product README, maintainer manual, code-reference chapters, live Rust source, and shared SVGs. Added keyboard-searchable docs, symbol/source navigation, responsive theme-aware UI, interactive architecture flows, and server-container generation/deployment.
- **Issue follow-ups (#10, #11, #13, #14, #15)**: Marked the Windows GUI as a GUI-subsystem executable, made Windows PATH registration a reported non-fatal installer step, tightened `.deb` runtime dependency minimums to match GTK4/Libadwaita/WebKitGTK APIs, retained the last TUI conversation across client relaunches, and capped shell/SSH subprocess output memory. Issue #15's daemon-crash root cause is not confirmed; more reproduction/log evidence is still needed.

## `v0.29.0` — Public Product Landing Page (2026-12-14)

- **Server public site (`server/src/landing.rs`, `server/src/lib.rs`)**: Replaced the root redirect to `/admin` with a responsive product SPA covering HyprPilot features, supported platforms, installation and setup, dynamically fetched latest GitHub release, privacy and optional encrypted sync, and contribution links. The existing analytics dashboard and its authenticated operations remain at `/admin`. Bumped the server crate to `0.3.0`.

---

## `v0.28.1` — Server Version on Dashboard & Faster Client Telemetry (2026-12-13, Antigravity)

- `/v1/health` returns `server_version` + `uptime_secs`; `/admin` shows the exact server version. `hyprpilotd` flushes telemetry every 2 min and after every reply (`TELEMETRY_FLUSH_INTERVAL_SECS`). Pulled the bot's `chore(packaging)` checksum commit (`3a0ab01`) before releasing.

---

## `v0.28.0` — Issue #7 Polish, Cloud Phase 2 E2EE Sync & Packaging Checksums (2026-12-13, Antigravity)

- **GitHub Issue #7 Fixed (`src/ui/markdown_gtk.rs`, `src/agent.rs`, `src/ui/native_chat.rs`, `assets/style*.css`)**: Added CSS styling for every tool-card widget class, `$ ` body command bar prefix, word-char output wrapping, safe fence/backtick handling, ellipsized pill status bar, and unified Welcome/Thread/Composer gutters + placeholder alignment.
- **Cloud Phase 2 E2EE Sync (`src/sync.rs`, `src/storage/{db,config}.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`, `server/src/{db,lib,dashboard}.rs`)**: Added `PBKDF2-HMAC-SHA256` (210k rounds) + `AES-256-GCM` zero-knowledge cross-device sync (`users`, `user_tokens`, `sync_records`, `sync_tombstones`, conflict branch preservation), admin password rotation, telemetry reset, GUI Settings E2EE controls, and TUI `:sync` commands.
- **Packaging Checksum Automation (`scripts/gen-packaging.sh`, `.github/workflows/release.yml`)**: Added `--from-release` SHA-256 extractor and automatic post-release `packaging/` checksum commit workflow.

---

## `v0.27.0` — Live Fly.io Telemetry, Protected Analytics Console & Default-On Opt-Out Client (2026-12-12, Antigravity)

- **Fly.io Production Server & CI/CD (`server/`, `.github/workflows/deploy-server.yml`)**: Deployed `hyprpilot-telemetry` (`https://hyprpilot-telemetry.fly.dev`) with persistent 1 GB `/data` SQLite WAL volume, `HYPRPILOT_ADMIN_USER=noor` / `HYPRPILOT_ADMIN_PASS=pilot1234` login session cookie auth, and GitHub Actions auto-deploy via `FLY_API_TOKEN`.
- **Analytics Web Console (`server/src/dashboard.rs`, `server/src/db.rs`, `server/src/schema.rs`, `server/src/lib.rs`)**: Built multi-tab executive dashboard (`/admin`) displaying DAU/WAU/MAU stickiness %, daily vitals trend SVG charts, AI model usage share (%) donut, OS/version/tool metrics, `bug_reported` telemetry + live GitHub Issues sync, and JSON/CSV export.
- **Default-On Opt-Out Client (`src/telemetry.rs`, `src/storage/config.rs`, `src/daemon.rs`, `src/bug_report.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Wired `DEFAULT_TELEMETRY_ENDPOINT = "https://hyprpilot-telemetry.fly.dev"`, `telemetry_enabled = true` default (opt-out anytime in GUI Settings or TUI `:telemetry off`), `model` & `bug_reported` events, real GUI/TUI frontend tagging, and 20s initial / 30m periodic flushes.

---

## `v0.26.0` — Word Design/HLD/LLD Suite, Shared SVGs & Extended Release Atlas (2026-12-12, Antigravity)

- **Single-Source Generator (`docs/design/architecture_spec.json`, `scripts/gen_design_docs.py`)**: Built zero-external-Python-dependency generator (stdlib OOXML + `/usr/bin/rsvg-convert` 2x rasterizer) producing `HyprPilot_Design_Document.docx`, `HyprPilot_HLD.docx`, and `HyprPilot_LLD.docx` (verified cleanly via LibreOffice PDF export).
- **Shared Diagrams & Static Docs (`docs/assets/*.svg`, `docs/manual/09_*`, `10_*`, `src/manual.rs`, `scripts/docs.sh`)**: Generated 7 shared architecture/release SVGs (`system-landscape`, `hld-component-map`, `lld-daemon-ipc-flow`, `cloud-telemetry-sync`, `security-trust-boundaries`, `release-evolution-timeline`, `release-metrics-chart`), added Cloud/Design Docs chapter and full per-release Extended Release Atlas (`v0.1.0`–`v0.26.0`), and bundled `.docx` + manual links into `scripts/docs.sh`.

---

## `v0.25.0` — UX Checklist P1/P2 Closure & Cross-Platform Parity (2026-12-12, Antigravity)

- **Agent & Streaming Polish (`src/agent.rs`, `src/daemon.rs`, `src/ui/native_chat.rs`, `src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`)**: Added `conversation_title` on `AgentPromptRequest` with `"From chat"` / `"Jump to chat"` in GUI, `Esc` approval reject in GUI, up to 3 SSH password retries, and `finish_reason: "stopped"` on canceled partial replies.
- **Preview, Settings, Portals & Export (`src/preview.rs`, `src/ui/preview.rs`, `src/ui/settings.rs`, `src/ui/web_portal.rs`, `src/export.rs`, `src/ui/window.rs`)**: Added `2 MiB` bounded reads + `"Open Externally"` + image zoom + prior-tab restoration on Preview close; Settings configured/active badges + multi-line System Prompt + portal URL validation/clear cookies + Retry on check errors; editable portal URL bar + macOS `rebuild_tabs()`; safe `pulldown-cmark` HTML export + suggested filename + `FileFilter`s + per-message `model` JSON import + preserved export/import toast.
- **Cross-Platform Parity (`src/ui/window.rs`, `src/cli_help.rs`, `src/bin/hyprpilot-tui.rs`, `scripts/install-{windows.ps1,macos.sh}`)**: Added macOS `⌘` shortcuts, TUI `:update` background download re-attach, dynamic runtime paths in `cli_help.rs`, Windows `-Uninstall` + process cleanup + Start Menu icons, and macOS SHA-256 verification + Homebrew guidance.

---

## `v0.24.0` — Issue #6 Fix (`analyze_dir`, Stall Watchdog, Live Status) & Daily-Driver UX (2026-12-12, Antigravity)

- **GitHub Issue #6 Fixed (`src/agent.rs`, `src/daemon.rs`, `src/ui/native_chat.rs`)**: Added auto-allowed native recursive directory inventory tool `analyze_dir` (file type breakdown, sizes, created/modified date ranges, largest files, 250k/15s budget), timestamps on `list_dir_sync`, timeout guards on blocking FS scans, `ToolTagStreamFilter` fenced ```` ```tool_call ```` handling, 20s SSE heartbeat + 120s/180s stall watchdog, duplicate tool call loop breaker, and live GUI streaming status updates (`Running` / `Analyzing` / `Waiting`).
- **Search, Recovery & Attachments (`src/storage/db.rs`, `src/ai/mod.rs`, `src/ui/native_chat.rs`, `src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`)**: Added `list_conversations_paged` + `DaemonCmd::SearchConversations` + pagination in GUI & TUI, GUI in-thread `Ctrl+F` find bar, `classify_friendly_error` with contextual recovery buttons/hints & `Retry-After` parsing, and GUI drag-and-drop + `Ctrl+V` clipboard image paste.

---

## `v0.23.0` — Rust Axum Telemetry Server & Opt-In Anonymous Client Telemetry (2026-12-12, Antigravity)

- **Standalone Server (`server/`)**: Built self-contained `hyprpilot-telemetry-server` (`axum 0.8` + `rusqlite` WAL + `tower-http`, isolated `[workspace]`) with `/v1/health`, rate-limited `/v1/telemetry/events` (`64 KiB` cap, strict schema/UUIDv4/PII validation, UTC-day `installations` & `daily_rollups`), bearer-protected `/v1/admin/summary`, and embedded dark `/admin` dashboard (`server/Dockerfile`, `server/README.md`).
- **Opt-In Client Telemetry (`src/telemetry.rs`, `src/storage/config.rs`, `src/daemon.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Added zero-dependency UUIDv4 generator, bounded 100-event ring buffer, `telemetry_enabled: false` strict opt-in default, `DaemonCmd::RecordTelemetry`/`FlushTelemetry`, 6h + 2s shutdown flushes, GUI `Privacy & Telemetry` Settings controls, and TUI `:telemetry` command.

---

## `v0.22.0` — Issue #5 Fixes & Cross-Platform P0 UX Hardening (2026-12-12, Antigravity)

- **GitHub Issue #5 Triaged & Fixed**:
  - **Multi-binary Updater + Daemon Restart (`src/updater.rs`, `src/daemon.rs`, `src/ui/window.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Added `resolve_install_dir_checked()` (clear elevation error for protected dirs), `sync_existing_binary_mirrors()` across writable `PATH` dirs, Windows `DLL`/`share`/`lib`/`etc` runtime syncing, `stop_running_daemon_for_upgrade()`, and active-stream restart confirmation dialog.
  - **Viewport Overflow & Gemini `<tool_call>` Tolerance (`src/ui/markdown_gtk.rs`, `src/ui/native_chat.rs`, `src/agent.rs`, `src/daemon.rs`)**: Set `WrapMode::WordChar` on Markdown/banner labels, constrained `summary_lbl` (`1..=72`), disabled horizontal natural-width propagation on scrollers, and added case-insensitive `<tool_call ...>`, EOF unclosed block, and fenced ` ```tool_call ` parsing + SSE filtering.
  - **Removed Quick Linux Button (`src/ui/native_chat.rs`, `src/ui/settings.rs`, `src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`, `src/context.rs`)**: Removed GUI/TUI Quick Linux buttons/Settings toggle/`Ctrl+L` in favor of automatic `smart_context` while keeping `linux_quick_mode` serde-compatible.
- **Remaining P0 UX Hardening**: Added `OverlayGuard` + Windows WebView2 URL sync (`src/ui/web_portal.rs`, `src/ui/preview.rs`, `src/ui/window.rs`), non-blocking TUI `:bug`/`:bugs track`, live GUI tracked-bug refresh + `"View Issue ↗"` + multi-bug banner, Onboarding `initial_tab = Some("providers")`, Settings provider edit auto-flush on close/`Test`, TUI bracketed paste (`EnableBracketedPaste` + `Event::Paste`), and `:keys` auto-activation + background `t: Test`.

---

## `v0.21.0` — Live Web Browsing, Cumulative Update Changelogs, Smart OS Context & UX Audit (2026-12-12, Antigravity)

- **Live Web Browsing Integrity (`src/web.rs`, `src/agent.rs`, `src/daemon.rs`, `src/preview.rs`)**: Added zero-API-key `get_weather` (`wttr.in` + Open-Meteo fallback), `web_search` (DuckDuckGo HTML + Wikipedia fallback), and SSRF-safe `web_fetch` (blocking loopback/RFC1918/link-local/metadata/CGNAT + redirect checks + 1 MiB cap + `<noscript>`/`<svg>`-stripped Markdown). Auto-allowed read-only web tools via `classify_tool_call_with_policy`, replaced raw chunk matching with stateful `ToolTagStreamFilter` holdback buffering, and added live step progress + max-step exhaustion notices.
- **Intelligent OS Context Engine (`src/context.rs`, `src/storage/config.rs`, `src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`)**: Added `OnceLock`-cached `detect_environment()` + `build_system_prompt()`, OS-aware Quick Mode labels (`Windows Quick` / `macOS Quick` / `Linux Quick`), OS-tailored welcome chips and `agent_system_prompt_for(env)` + PowerShell/macOS `READ_ONLY_BINS`, plus `web_search_enabled` / `smart_context` config flags and `Alt+W` / `:web` toggles.
- **Cumulative Multi-Version Changelogs (`src/updater.rs`, `src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`)**: Queried `/releases?per_page=30` to aggregate every skipped release between `APP_VERSION` and latest (with `CHANGELOG.md` range fallback and HTTP 403 rate-limit guidance), rendered inside a scrollable GUI `"What's New"` dialog and scrollable TUI `Modal::Update`.
- **UX Audit, P0 Fixes & Cloud Blueprint (`.ai/UX_CHECKLIST.md`, `.ai/CLOUD_SERVER_ARCHITECTURE.md`)**: Audited 6 end-to-end journeys (14 P0 / 18 P1 / 8 P2), fixed default Anthropic/Gemini fallback models, PDF page `1..=10` extraction (`extract_pdf_text_range`), base64 image stripping in titles/copy/edit-branch, TUI retry hints (`Ctrl+Shift+R` / `R` / `:retry`), attachment-aware send sensitivity, Settings `connect_close_request` toggle preservation, and `"Restart Now"` IPC socket cleanup.

---

## `v0.20.0` — Cross-Surface Visual Overhaul & Collapsible Claude Tool Cards (2026-12-12, Antigravity)

- **Design Audit**: Ran 3 parallel Design Director audits (GUI Visual Director, GUI Modals/Components Designer, TUI Visual Director) anchored by live `gui_before.png` screenshot inspection.
- **GTK4 GUI Overhaul (`src/ui/icons.rs`, `src/ui/markdown_gtk.rs`, `src/ui/native_chat.rs`, `src/ui/window.rs`, `src/ui/preview.rs`, `src/ui/web_portal.rs`, `src/ui/settings.rs`, `assets/style*.css`)**: Added 6 fill-only `hp-*-symbolic` icons, collapsible `.hypr-tool-card` accordions (`coalesce_tool_cards`) with unified diffs, compact composer (`36–200px`) with middle-ellipsized pickers, active sidebar bar widget + single-row footer, redesigned Approval/SSH banners, Preview semantic badges & empty-state CTA, Web Portal toolbar reorder, Settings quick provider pills & `.hypr-switcher-track`, and unified `@define-color` tokens.
- **Ratatui TUI Overhaul (`src/markdown.rs`, `src/bin/hyprpilot-tui.rs`)**: Added Claude Code-style tool cards (`●` + `│`/`└` connectors without code-copy pill leakage), diff syntax highlighting, rounded tables, expanded `mod theme` (`BG_SURFACE`, `BG_SURFACE_SUBTLE`, `BG_MODAL`, lifted `TEXT_MUTED`), 80-col safe chrome + `F1:Help` footer hint, 3-row separated History cards with scrollbar margin, base64 attachment extraction in user turns, composer attachment chips, and elevated `BG_MODAL` frames across all modals.

---

## `v0.19.2` — Tolerant Tool-Call Parsing, Read-Only `wg`/`ip`/`nmcli` & Claude-Style Tool Output Cards (2026-12-12, Antigravity)

- **Agent Engine (`src/agent.rs`, `src/daemon.rs`)**: Fixed flat/aliased tool-call JSON payloads (e.g. `gemini-flash-lite-latest` emitting top-level `"command"` or `"cmd"`), added read-only `wg`/`ip`/`nmcli` to `AutoAllow`, suppressed live `<tool_call>` raw JSON, and rendered Claude-style `**✓ Ran** · \`<command>\`` + fenced stdout/stderr output cards in both GUI and TUI.

---

## `v0.19.1` — 3-Agent Audit Hardening, Live TUI↔GUI Sync & Docs Refresh (2026-12-12, Antigravity)

- **Audit Agents**: Ran parallel Systems Architect, QA Engineer, and UI/UX Designer audits across `v0.17.0`–`v0.19.0`.
- **Security & Daemon (`src/agent.rs`, `src/daemon.rs`)**: Hardened shell safety classifier (`$(...)`/backticks/newlines/`&`, `$HOME`/`/bin/rm`/`>/dev/sd`, command-name hard-blocks, removed mutating bins from `READ_ONLY_BINS`), added SSH `--` host validation + `TempSecretFileGuard` `Drop` + `0o700` creation + `kill_on_drop(true)` + exit-255 gating, queued concurrent agent prompts, and stripped raw `<tool_call>` blocks before SQLite persistence.
- **TUI↔GUI Sync & Polish (`src/bin/hyprpilot-tui.rs`, `src/ui/native_chat.rs`, `src/ui/window.rs`, `src/ui/settings.rs`, `src/ui/win_webview.rs`, `assets/style*.css`, `src/ai/models.rs`)**: Switched TUI `:keys` save to `DaemonCmd::ReloadConfig` + `FetchModels`, fixed `Option<HashSet<String>>` 0-configured state, synced Inspector `Auth` & tier colors + header `fixed_w`, added `Alt+A` Agent Mode shortcut, refreshed GUI onboarding CTA & `w_badge` on `GlobalSnapshot`, fixed WCAG AA contrast, and broke Windows `WinWebViewHost` `Rc` cycle.
- **Docs**: Refreshed `README.md`, `docs/GETTING_STARTED.txt`, `src/cli_help.rs`, and `.ai/ARCHITECTURE.md`.

---

## `v0.19.0` — System-Interactive Agent Mode & TUI `Ctrl+K` Discoverability (2026-12-12, Antigravity)

- **System Agent Engine (`src/agent.rs`, `src/daemon.rs`)**: Added multi-step provider-agnostic tool calling in `hyprpilotd` with `find_largest_files`, `list_dir`, `read_file`, `write_new_file`, `ssh_read_file`, `diff_files` (local & remote SSH unified diffs), `ssh_run`, and `run_shell`. Enforces 3-tier safety (hard-blocked catastrophic commands, auto-run read-only & new-file creation, interactive approval for modify/delete) plus interactive masked SSH password prompts when passwordless auth is unavailable.
- **GUI & TUI Integration (`src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`, `assets/style*.css`)**: Added **Agent** toggle pill + inline Approval/SSH Password banner in GUI, `:agent` + clickable `Agent:ON/OFF` header badge + `Modal::AgentPrompt` in TUI, and `Ctrl+K` shortcut / footer chip / Welcome banner / Help modal entries for API Keys.

---

## `v0.18.0` — Windows GUI Startup Fix, TUI `:keys` Modal, Provider Dimming & Model Tier Colors (2026-12-11, Antigravity)

- **Windows GUI Launch Fix (`src/main.rs`, `scripts/bundle-windows-gtk.sh`)** (Fixes #4): Configured `GSETTINGS_SCHEMA_DIR`, `XDG_DATA_DIRS`, `GDK_PIXBUF_MODULEDIR`, absolute-path `GDK_PIXBUF_MODULE_FILE`, `GSK_RENDERER=cairo` default, and `gui-startup.log` panic hook on Windows.
- **TUI Interactive API Keys Modal (`src/bin/hyprpilot-tui.rs`, `src/storage/config.rs`)** (Fixes #4): Added `Modal::ApiKeys` (`:keys`, or `a` in Provider Picker) showing `config.toml` storage path, masked key previews, and inline masked/revealed key editing.
- **Provider Dimming & Model Tier Colors (`src/ai/models.rs`, `src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`, `assets/style*.css`)** (Fixes #3): Grayed out unconfigured providers with `No key` badges and color-coded models by token/cost tier (`Free`, `Fast`, `Std`, `Heavy`) across both GUI and TUI.

---

## `v0.17.0` — Embedded Microsoft Edge WebView2 on Windows (2026-12-11, Antigravity)

- **Windows WebView2 Host (`src/ui/win_webview.rs`, `Cargo.toml`, `scripts/bundle-windows-gtk.sh`)**: Added `WinWebViewHost` (`gdk4-win32` + `raw-window-handle` + `wry` 0.50) to embed native Chromium WebView2 child windows inside the GTK4 `HWND` with automatic DPI-aware bounds/visibility syncing and `WebView2Loader.dll` bundling in MSYS2 UCRT64 releases.
- **Preview, Web Portals & Inline HTML (`src/ui/preview.rs`, `src/ui/web_portal.rs`, `src/ui/markdown_gtk.rs`, `src/ui/mod.rs`)**: Wired live HTML/SVG rendering into the Windows Preview sheet, persistent multi-tab WebView2 Web Portals, and **Open Live Preview** / **Open in Browser** actions for inline HTML artifacts. Verified 5/5 green on GitHub Actions (`feat/windows-webview2` run `48764801323`, confirming `WebView2Loader.dll` bundled).

---

## `v0.16.0` — Cycle 4: Native Package Manager Manifests (AUR, Homebrew, WinGet) (2026-12-11, Antigravity)

- **Packaging (`scripts/gen-packaging.sh`, `packaging/{aur,homebrew,winget}/`, `.github/workflows/release.yml`)**: Added Arch AUR `hyprpilot-bin` `PKGBUILD`, macOS Homebrew `hyprpilot.rb`, and Windows WinGet 1.6.0 manifests, with automated SHA-256 stamping on every GitHub Release.

---

## `v0.15.0` — Cycle 3: Conversation Export & Import (.md, .html, .json) (2026-12-11, Antigravity)

- **Export/Import Engine (`src/export.rs`)**: Added Markdown, Obsidian Slate self-contained HTML, and portable JSON export, plus JSON import into SQLite `HistoryDb`.
- **GUI & TUI (`src/ui/window.rs`, `src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`)**: Added **Export Chat** & **Import Chat** actions in GUI overflow menu and `:export` / `:import` commands in TUI.

---

## `v0.14.0` — Cycle 2: File & Image Attachments + Multimodal Vision (2026-12-11, Antigravity)

- **Attachments & Vision (`src/attachments.rs`, `src/ai/{openai_compat,anthropic,gemini}.rs`)**: Added image (PNG/JPG/WebP/GIF), PDF, and UTF-8 code/text file attachment support with native multimodal vision payloads across OpenAI-compatible, Anthropic Claude, and Google Gemini.
- **GUI & TUI (`src/ui/native_chat.rs`, `src/bin/hyprpilot-tui.rs`, `assets/style*.css`)**: Added `+` Attach button + removable `.hypr-attach-chip` pills in the GUI composer and `:attach <path>` / `:attach clear` in the TUI.

---

## `v0.13.0` — Cycle 1: First-Run Onboarding CTA & Claude/ChatGPT/Gemini Visual Polish (2026-12-11, Antigravity)

- **Welcome Onboarding CTA (`src/ui/native_chat.rs`, `src/ui/window.rs`)**: Added auto-toggling `.hypr-onboarding-card` on the Welcome screen when the active provider needs an API key, with 1-click **Add API Key** and **Setup Guide** actions.
- **Visual Polish (`assets/style.css`, `assets/style_light.css`)**: Refined Welcome hero scale/tracking and circular floating jump-to-latest pill across Dark & Light themes; removed untracked `examples/` & `shots/` scratch folders.

---

## `v0.12.2` — Bundled Getting Started Guides & In-App API Key Onboarding (2026-12-10, Antigravity)

- **Bundled Guides (`docs/GETTING_STARTED.html`, `docs/GETTING_STARTED.txt`)**: Created offline-ready HTML + plain-text step-by-step install, API key, shortcut, updater, and bug-report guides, bundled into Arch, Ubuntu/Debian `.deb`, macOS, and Windows release archives.
- **In-App Onboarding (`src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`, `src/cli_help.rs`)**: Added **Setup & API Key Guide** dialog to GUI overflow menu (with clickable provider key links and 1-click **Open Settings**) and `:guide` command to TUI.

---

## `v0.12.1` — Windows Installer Fix + Bug Triage Cycle (#1 Fixed, #2 Rejected) (2026-12-10, Antigravity)

- **Windows Installer (`scripts/install-windows.ps1`, `scripts/install-windows.bat`, `scripts/bundle-windows-gtk.sh`)**: Extracted PowerShell installer into `install-windows.ps1` invoked via `powershell -File` from `install.bat`, fixing `cmd.exe` quote/`!Space` delayed-expansion errors on Windows.
- **Bug Triage**: Rejected & closed invalid Issue #2 (`rejected,invalid`, `not planned`); fixed valid Issue #1 by adding optional in-app GitHub PAT submission + **Track Issue #** (`track_existing_issue_blocking` via public GitHub API) in GUI & TUI (`:bugs track <N>`).

---

## `v0.12.0` — Animated Cross-Platform Installers + Built-in Bug Reporting & Triage Pipeline (2026-12-10, Antigravity)

- **Installers (`scripts/install-linux.sh`, `scripts/install-macos.sh`, `scripts/install-windows.bat`)**: Added animated TUI installers for Linux, macOS (`.app` bundle + Homebrew bin), and Windows (Program Files / LocalAppData + PATH + Start Menu + AutoHotkey helper), bundled into every release archive with default `Super+Space` (GUI) & `Alt+Space` (TUI) shortcut setup.
- **Bug Reporter (`src/bug_report.rs`, `src/ui/window.rs`, `src/bin/hyprpilot-tui.rs`, `src/main.rs`)**: Added sanitized diagnostics capture, GitHub Issues submission (token / `gh` CLI / pre-filled browser), local `reported_bugs.json` tracker, GUI **Report a Bug** modal, TUI `:bug`/`:bugs`, CLI `--report-bug`, and automatic startup notifications when reported bugs become `Fixed` or `Rejected`.
- **Triage Pipeline (`.github/workflows/bug-triage.yml`, `.ai/prompts/bug_triage.md`)**: Auto-validates/labels incoming issues and marks `Fixes #N` issues as `fixed` on release publish.

---

## `v0.11.1` — Self-Contained Windows x86_64 GTK4 GUI (`hyprpilot.exe`) (2026-12-10, Antigravity)

- **Windows GUI & Bundler (`scripts/bundle-windows-gtk.sh`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`)**: Added MSYS2 UCRT64 GTK4/Libadwaita build producing `hyprpilot.exe`, `hyprpilot-tui.exe`, `hyprpilot-toggle.exe`, and `hyprpilotd.exe` with all transitive DLLs, compiled GSettings schemas, and `gdk-pixbuf` loaders in a portable `.zip`.
- **Verification**: 5/5 green CI run `48491445707` (Ubuntu 24.04 `.deb`, Arch Linux, macOS Apple Silicon GTK4 GUI, Windows MSVC headless, and Windows UCRT64 GTK4 GUI).

---

## `v0.11.0` — Cross-Platform Release: Ubuntu/Debian, macOS & Windows + Fast Multi-OS CI (2026-12-10, Antigravity)

- **Platform Layer (`src/platform/`)**: Added `ipc.rs` (Unix sockets + Windows authenticated loopback TCP), `process.rs` (detachment, `exec`/relaunch, multi-OS terminal launcher), `fs.rs` (private perms + atomic/Windows rename-aside executable replace), `clipboard.rs` (`wl-copy`/`xclip`/`xsel`/`pbcopy`/`clip.exe`), and `desktop.rs` (Hyprland/Wayland/X11/macOS/Windows detection & Poppler hints).
- **Feature Decoupling & Compatibility (`Cargo.toml`, `src/ui/web_portal.rs`, `src/ui/settings.rs`)**: Made `gui` and `web-portal` optional Cargo features; targeted `libadwaita v1_5` for Ubuntu 24.04; added browser-launcher Web Portals fallback when `web-portal` is disabled and desktop-aware Settings/toggle outside Hyprland.
- **Packaging & Updater (`scripts/build-deb.sh`, `src/updater.rs`)**: Added `.deb` package builder and pure-Rust FIPS 180-4 SHA-256 + `.tar.gz`/`.zip` cross-platform updater.
- **CI Optimization (`.github/workflows/ci.yml`, `.github/workflows/release.yml`)**: Verified 4/4 green across Arch Linux, Ubuntu 24.04 (`.deb`), macOS Apple Silicon (GTK4 GUI + TUI), and Windows x86_64 (run `48407568104`); added `Swatinem/rust-cache@v2`, `concurrency` cancellation, `paths-ignore`, and smart heavy-job gating so normal commits only run cached Ubuntu + Windows while PRs/`main`/`[full-ci]` run all 4 OSes.

---

## `v0.10.1` — Always-Visible Clickable Update Controls in GUI & TUI (2026-12-10, Antigravity)

- **GUI (`src/ui/window.rs`, `assets/style.css`, `assets/style_light.css`)**: Added an always-visible version/update row (`vX.Y.Z` + `Check`/`Latest`/`→ vNEW`/`Restart`) in the sidebar footer and a compact `↑ vNEW` / `Restart vNEW` pill in the top `HeaderBar`; clicking downloads, verifies SHA-256, installs all four binaries, and offers one-click restart.
- **TUI (`src/bin/hyprpilot-tui.rs`)**: Always shows `vX.Y.Z` (or `vX.Y.Z → vNEW` / `✓ Restart`) in the 1-row header with a `MouseAction::CheckOrInstallUpdate` hitbox so clicking checks, downloads & installs, or restarts (`exec`) in place.
- **Docs & Verification**: Updated `README.md`, `CHANGELOG.md`, `.ai/TASKS.md`, `.ai/history/SESSION_LOG.md`, and `docs/manual/`; verified `cargo test --offline --locked` (65 passed, 0 warnings), `./scripts/docs.sh check`, and `--self-test` (`GUI_SELF_TEST_OK`).

---

## `v0.10.0` — Built-in App Updater & Rich CLI `--help` Across All 4 Binaries (2026-12-10, Antigravity)

- **Updater (`src/updater.rs`)**: Added GitHub Releases update checker, semantic version comparison, streaming tarball downloader, `SHA256SUMS.txt` verification, and atomic binary replacement across all 4 binaries + SVG icon.
- **GUI & TUI Integration (`src/ui/window.rs`, `src/ui/settings.rs`, `src/bin/hyprpilot-tui.rs`)**: Added silent startup update check, slide-down GUI update banner (`Update Now`, `Release Notes`, live progress, `Restart Now`), overflow menu `Check for Updates`, Settings `Updates` group, TUI header `↑ vX.Y.Z` badge, `:update` modal (`Modal::Update`) with live progress and in-place `exec` restart, plus CLI `--check-update` and `--update`.
- **CLI Help (`src/cli_help.rs`)**: Added comprehensive, friendly `--help` / `-h` and unknown-flag handling to `hyprpilot`, `hyprpilot-tui`, `hyprpilot-toggle`, and `hyprpilotd`.
- **Verification**: `cargo test --offline --locked` (65 passed, 0 warnings), `./scripts/docs.sh check` clean, `./target/release/hyprpilot --self-test` (`GUI_SELF_TEST_OK`).

---

## `v0.9.0` — Sprint 3: TUI Compact Sidebar, Curated Footer & Dark/Light Focus Parity (2026-12-10, Antigravity + Design Engineer)

- **TUI (`src/bin/hyprpilot-tui.rs`, `src/storage/config.rs`)**: Compacted history sidebar from 3-row boxed cards to clean 2-row cards with Sky Focus (`theme::ACCENT_PRIMARY`) active left gutter/title and `★`/`⑂` badges (updating mouse hit-testing & scrollbar math); curated footer to 5–6 context-relevant chips per mode and removed 3 dead `MouseAction` variants; added time-of-day greeting (`✦ Good morning/afternoon/evening`) to TUI empty state; defaulted `TuiConfig.show_tips` to `false`.
- **GUI CSS (`assets/style.css`, `assets/style_light.css`)**: Aligned Light-theme `.model-badge` (`#9E4725`) and `.hypr-edit-banner` (`#1B5D8C`) to `.ai/DESIGN_SYSTEM.md`; added `:focus-visible` Sky/Sapphire Focus outlines across interactive controls and Recents rows.
- **Verification**: `cargo test --offline --locked` (61 passed, 0 warnings), `./scripts/docs.sh check` clean, `./target/release/hyprpilot --self-test` (`GUI_SELF_TEST_OK`), Design Gatekeeper approved.

---

## `v0.8.0` — Sprint 2: Rename & Pin, Editorial Thread/Tables & Settings Hardening (2026-12-10, Antigravity + Design Engineer)

- **Backend (`src/storage/db.rs`, `src/daemon.rs`)**: Added idempotent `pinned` and `parent_conversation_id` migrations, `ORDER BY pinned DESC, updated_at DESC, id DESC`, `rename_conversation`, `set_conversation_pinned`, word-boundary `derive_title_from_prompt`, `WireConversation.pinned`/`is_branch`, and `DaemonCmd::RenameConversation`/`SetConversationPinned`.
- **GUI & TUI**: Added `"Pinned"` Recents group, `hp-pin-symbolic`, hover `⋯` overflow menu (Pin/Rename/Delete) with neutral hover tint, TUI `:rename`/`:pin`/`p`; real `<title>`/`# H1` artifact titles, editorial table styling, one-click `Retry` inside error cards, Terracotta streaming cursor `▍`; Settings provider delete confirmation `adw::AlertDialog`, collapsible Add Custom Provider, `"Test"` connection latency check, individual `.hypr-keycap` pills in Shortcuts dialog, and Web Portal Back/Forward sensitivity.
- **Verification**: `cargo test --offline --locked` (61 passed, 0 warnings), `./scripts/docs.sh check` clean, `./target/release/hyprpilot --self-test` (`GUI_SELF_TEST_OK`), Design Gatekeeper approved.

---

## `v0.7.0` — Sprint 1 Design Engineering Overhaul (2026-12-10, Antigravity + Design Engineer)

- **Process**: Spawned dedicated `design-engineer` subagent for a full GUI + TUI audit and strict post-sprint Gatekeeper review (`CARGO_BUILD_JOBS=2` for i5 11th gen / 16GB RAM).
- **GUI & CSS**: Fixed P0 unclosed `/*` block comments in `assets/style.css` and `assets/style_light.css` that disabled `.code-copy-btn`, `.code-preview-btn`, and `.claude-pill-toggle`; achieved 100% bundled `hp-*-symbolic` icon coverage across all `src/ui/` files; added `.hypr-switcher-track` segmented header switcher; flattened `New chat` and recessed `Search chats`; hid redundant `"New chat"` header title on Welcome; removed permanent `:checked` border on `sidebar_btn`, duplicate model caption, and composer `↻` button; delayed startup connecting banner by 250ms; gated `.hypr-welcome-recent` below suggestion chips when sidebar is collapsed; added `⑂` branch indicator in Recents.
- **TUI**: Added `Modal::EditPicker` for `:edit` without argument; replaced all raw 16-color `Color::Light*` ANSI constants in `src/markdown.rs` with Obsidian Slate truecolor RGBs; reduced TUI header to a 1-row borderless bar (`theme::BG_HEADER`); simplified Composer/Models border titles; fixed `m.model` per-message attribution, user-prompt hanging indent, and `.width()` display-width hitbox calculations.
- **Gatekeeper Catch**: Caught and fixed a 2-span prefix wrap bug in `role == "error"` before sign-off.
- **Verification**: `CARGO_BUILD_JOBS=2 cargo test --offline --locked` (61 passed, 0 warnings), `./scripts/docs.sh check` clean, `./target/release/hyprpilot --self-test` (`GUI_SELF_TEST_OK`).

---

## `v0.6.1` — Finish the v0.6.0 visual QA pass (2026-12-02, Claude Code)

- **Changes**: `adw::Breakpoint` (`max-width: 720sp`) in `build_main_window_inner` collapses the sidebar to overlay mode, sets the switcher to `ViewSwitcherPolicy::Narrow`, and caps the chat title at 10 chars (default 28 → 20); `NativeChatPane::clear_input` drops `borrow_mut()` before `set_text` (the `changed` handler re-borrows state); `focus_search` re-grabs focus on an idle tick; `icons::install` also writes the app icon into the runtime icon dir.
- **Process note**: GUI testing must use **one** instance at a time (`--self-test` uses its own app ID and exits). Earlier multi-instance probing crashed the user's laptop twice. `examples/ui_probe.rs` (an untracked screenshot harness) writes "Probe Conversation" rows into the **real** history DB, so it is not committed and should not be run as-is.
- **Verification**: `cargo test --offline --locked` (61 passed), `./scripts/docs.sh check` clean, `hyprpilot --self-test` → `GUI_SELF_TEST_OK`.

---

## `v0.6.0` — GUI Keyboard Shortcuts (2026-12-02, Antigravity; released by Claude Code)

- **Request**: bring every eligible non-Vim TUI shortcut to the GTK GUI (`Ctrl+G` history search, `Ctrl+P` provider switch, and so on).
- **Changes (`src/ui/window.rs`, `src/ui/native_chat.rs`, `src/ui/preview.rs`)**: window-level key handler for `F1`–`F5`, `Ctrl`/`Alt` chords, and `Ctrl+Shift+R`/`E`; a capture-phase controller on the composer so `GtkTextView` does not eat `Ctrl+Y`, `Ctrl+U`, `Ctrl+X` and `Alt+Up`/`Down`; in-memory prompt history (last 50); a **Keyboard Shortcuts** dialog (`F1`, `Ctrl+?`, overflow menu). The preview toggle moved from `Ctrl+P` to `Ctrl+E` (matches the TUI).
- **Process note**: Antigravity started the follow-up "interactive check + visual test" pass but stopped midway; those edits were set aside and are finished in the next release.
- **Verification**: release script gates (tests, docs check, release build, `--self-test`).

---

## `v0.5.2` — GUI Startup/Fullscreen Sidebar, Header Logo, Welcome Recents, Tooltips & TUI `Ctrl+M` (2026-12-02)

- **GUI fixes (`src/ui/`, `assets/style*.css`)**:
  - **Collapsed header logo**: added `header_brand` (`✦ HyprPilot ·`) next to the sidebar toggle button in the HeaderBar, synced via `connect_show_sidebar_notify` so the brand logo shows whenever the sidebar is closed.
  - **Auto-open sidebar**: `OverlaySplitView` now starts open on launch (`set_show_sidebar(true)`) and automatically opens on `connect_fullscreened_notify` whenever entering fullscreen mode.
  - **Welcome recent chats**: `NativeChatPane` seeds up to 3 recent conversations immediately from SQLite on startup (`db_search`) and renders clickable `.hypr-welcome-recent-card` cards above the time-of-day greeting (`greet_row`), inside a `ScrolledWindow` so short windows never clip.
  - **Hover tooltips**: added missing tooltips across header/menu controls (`Sidebar toggle (Ctrl+B)`, `More options`, switcher, menu rows), inline artifact tabs, PDF preview toolbar, Web Portal tabs, edit-banner Cancel, and Settings actions/pickers.
- **TUI fix (`src/bin/hyprpilot-tui.rs`)**:
  - Removed `KeyCode::Char('m')` from the Insert-mode newline match arm (`Ctrl+J` / `Shift+Enter` / `Alt+Enter` still insert newlines), so `Ctrl+M` opens the Model switcher modal (`Modal::Model`) while typing in Insert mode.
- **Verification**: `cargo test --offline --locked` (**61 passed**: 37 lib, 19 TUI, 5 integration), `./scripts/docs.sh check` clean, `cargo build --release --offline --locked --bins` clean, `./target/release/hyprpilot --self-test` (`GUI_SELF_TEST_OK`).

---

## `v0.5.1` — Daemon killed by a stale GUI (2026-11-30, Claude Code)

- **User report**: "the daemon is crashing" when chatting in the GUI with the TUI open.
- **Root cause**: the GUI process was still v0.4.1 (started before the v0.5.0 install; `/proc/<pid>/exe` showed `(deleted)`), and it had 8 zombie `hyprpilotd` children. On reconnect, v0.4.1 clients ignore `replaceable` and send a bare `QuitDaemon` on any build mismatch. The v0.5.0 daemon obeyed, so the TUI's stream died. The GUI then spawned the on-disk v0.5.0 daemon, which also mismatched its own build, so the loop never ended.
- **Fix**: `QuitDaemon { force }` (`#[serde(default)]`, so old clients parse as unforced). The daemon honors an unforced quit only when `quit_allowed` holds: no other client, no streams, or the binary was replaced. `hyprpilot-tui --quit` forces. `spawn_daemon_process` reaps its child on a thread.
- **Live verification** (isolated `XDG_*`, local SSE server): client A streams, then client B sends the old-style `{"cmd":"quit_daemon"}`. Installed v0.5.0: A got `shutdown` plus EOF after 1 delta and the daemon exited. Fixed build: A received all 30 remaining deltas and `stream_finished`, and the daemon stayed up.
- **User action**: a GUI process started before an upgrade keeps running the old code. Restart it (`hyprpilot --quit`, then relaunch) after installing.

---

## `v0.5.0` — Backlog Completion (2026-11-29, Claude Code)

- **Scope**: the user asked to finish the whole task list before porting HyprPilot to other platforms. All P1/P2 items and the three backlog features are done (see `.ai/TASKS.md`); 60/60 tests, zero compiler warnings, `--self-test` OK, docs check OK.
- **Design decisions**:
  - **Mixed builds**: `Hello` gained `replaceable` (serde default `true` for old daemons). A different build replaces the daemon only when it is idle or its binary changed on disk; otherwise it shares it. This stops a `~/.local/bin` install and a dev build from killing each other's streams.
  - **Config**: the files on disk are the single source of truth. The daemon reloads before every config-changing command (`DaemonCmd::mutates_config`) and every prompt. `persist_config` is false under `cfg(test)`, so unit tests never touch real files.
  - **Edit = branch**: editing an earlier prompt copies the message prefix into a new `(branch)` chat (one SQLite transaction) instead of truncating history. That keeps the old replies and avoids destructive DB edits.
  - **Preview JS kept on**: interactive artifacts need it. The risk is contained by the ephemeral session, blocked popups and file-URL reads, and external handling of links.
  - **Anthropic default model** is `claude-opus-5-5` (checked against the Claude API reference). The Gemini/OpenAI defaults were left as they were (not verifiable offline).
- **Live verification** (isolated `XDG_*` dirs under `/tmp/claude-1000`, so the user's data was never touched):
  - `replaceable` was true for the first client and false while another client was connected;
  - layout save/load round-trips through `tui.toml`;
  - an external `config.toml` edit survived `select_model`;
  - `branch_from` created `Probe chat (branch)` with the right prefix and left the original intact;
  - against a slow local SSE server, Stop closed the connection after 9 of 100 tokens and the partial reply was saved.
- **Probe gotcha**: `client_kind` is snake_case (`"tui"`). With `"Tui"` the daemon never gets a valid handshake and sends nothing after `hello`.
- **Pending from the earlier `/usage` request** (not started; the user asked to see each change first): set a cheaper model for `general-purpose` subagents (built in, so this is a user setting), and add a `CLAUDE.md` rule against reading `src/bin/hyprpilot-tui.rs` whole.

---

## `v0.4.1` — Proportional Chat Column & Doc Sweep (2026-11-29, Claude Code)

- **User report (screenshot, ~1637px window)**: the chat used about 40% of the width. Cause: the thread and composer `adw::Clamp`s were fixed at 780px. Fix: `thread_column_width` (84% of the viewport, 760–1200px), driven by `scrolled.hadjustment().connect_changed`. That signal fires on every viewport resize, so no tick callback is needed. Covered by a unit test.
- **Same screenshot showed a ~40px-wide sidebar strip** (active-row trash icon and footer rule visible). It did **not reproduce**: at default and wide sizes `OverlaySplitView` reports `collapsed=false sidebar_w=289`. Possibly a frame mid-animation of the sidebar hide. Ask the user how to trigger it if it reappears.
- **Doc sweep**: a repo-wide grep for stale terms (`Paned`, `Preview tab`, `RECENTS`, old `claude-history-*` classes, old versions) found `docs/manual/03_gui_engine.md`, `.ai/DESIGN_SYSTEM.md`, and `CONTEXT.md`. All are fixed.

---

## `v0.4.0` — GUI Chat Window Redesign + In-Chat Preview Engine (2026-11-29, Claude Code)

- **Brief**: redesign the main chat window by combining the best of Claude, ChatGPT, DeepSeek, and Kimi, and move the preview engine *into* the chat window instead of a side panel. See `CHANGELOG.md` → Unreleased for the feature list.
- **Key decisions**:
  - **Previews**: artifacts are inline cards. The full `PreviewPane` became a `Revealer` sheet over the chat (`gtk4::Overlay`) with an opaque backdrop, since inline WebViews otherwise show through the sheet margin.
  - **Lazy web views**: they are built only when the Preview tab is first shown, and only the newest reply auto-opens Preview.
  - **Isolation**: every model-content WebView uses `webkit6::NetworkSession::new_ephemeral()`.
  - **Live Markdown while streaming**: a hidden anchor `Label` stays the `live_label` (`StreamFinished` removes `anchor.parent()`), and the Markdown box is its next sibling.
  - **Icons**: bundled `hp-*` icons, because the user runs **Breeze** and GTK doesn't fall back to Adwaita.
- **Visual verification harness**: a temporary `examples/ui_shot.rs` (git-excluded, deleted before release; recreate from this description if needed) builds the real main window in an isolated environment (own D-Bus session, XDG dirs, copied `history.db`, runtime dir under 108 bytes), optionally:
  - opens a chat (`SHOT_ROW`), scrolls (`SHOT_SCROLL`), or clicks Expand (`SHOT_EXPAND`);
  - sends a prompt (`SHOT_PROMPT`) against a slow local mock OpenAI SSE server, to capture Thinking, streaming, and done states.
  - Captures use `grim`. Mock provider TOML must use snake_case enums (`kind = "open_ai_compatible"`, `auth_mode = "none"`). A wrong value triggered the v0.2.1 config backup as designed.
- **Verification**: `cargo test --offline --locked` 48 passed (adds the bundled-icon test); docs check clean; `--self-test` OK. Dark and light themes, a 760px-narrow window, the artifact Preview / Code / Expand flow, and live streaming were all checked visually.

---

## `v0.3.0` — GUI Recents Redesign & Chat-Open Fix (2026-11-29, Claude Code)

- **Bug (user report: "clicking recent chats doesn't change the main window")** had three independent causes, all fixed in `src/ui/native_chat.rs` / `src/ui/window.rs`:
  1. The sidebar is shared by the Chat and Web Portals views, but opening a chat never switched views. Fix: new `NativeChatPane::set_on_conversation_opened` callback switches to `native` and closes an overlaid (collapsed) sidebar.
  2. `send_daemon` silently no-ops without a connection. Fix: `load_conversation` renders from SQLite (`conversation_view_from_local_db` → `apply_conversation_view`) and schedules a reconnect.
  3. `DaemonEvent::Shutdown` (sent on build-upgrade `QuitDaemon`) used to end the event loop *without* reconnecting, which left a dead handle. Fix: treat it like `Disconnected`.
  - The user's running GUI was an old build attached to a daemon that a newer build had replaced, which hit cause 3. Old GUI processes must be restarted once to pick up the fix.
- **Redesign**: see `CHANGELOG.md` → Unreleased and the `.ai/DESIGN_SYSTEM.md` "Recents Sidebar" rule. Shared helpers: `daemon::wire_messages_from_db`, `impl From<ConversationSummary> for WireConversation`.
- **Verification**: `cargo test --offline --locked` 47 passed (adds 3 recency-grouping tests); docs check clean; `--self-test` OK. Dark and light screenshots were taken from an isolated instance (own D-Bus session via `dbus-run-session`, own XDG dirs, copied `history.db`). A temporary in-process probe activated a `ListBoxRow` against an isolated daemon, both connected and after a daemon shutdown, and confirmed that the thread renders, the active row is highlighted, and the view-switch callback fires. The probe was deleted after use.
- **Testing gotchas**:
  - Hyprland 0.57 uses Lua dispatchers: `hyprctl dispatch 'hl.dsp.send_shortcut({ mods = "CTRL", key = "B", window = "pid:N" })'`.
  - Every injected key re-activates the window, and `connect_is_active_notify` refocuses the composer, so keyboard-driving the sidebar from outside is unreliable. Use an in-process probe instead.

---

## `v0.2.1` — Full-Code Review Fixes & Patch Release (2026-11-29, Claude Code)

### Context
- Antigravity committed `3285433` and created annotated tag `v0.2.0` locally, but `git push origin main v0.2.0` failed inside its sandbox (`Bad owner or permissions on /etc/ssh/ssh_config.d/20-systemd-ssh-proxy.conf`). The maintainer then pushed `v0.2.0` manually; `release.yml` run `46237324399` published **GitHub Release v0.2.0** (from `3285433`) on 2026-11-29.
- A full read-only review of every source file (5 parallel reviewers: daemon/storage/tests, TUI ×2, GTK GUI, AI/preview/Hyprland) found no P0s; the highest-impact P1s were fixed as `v0.2.1`, and the rest went to `.ai/TASKS.md`.
- Rule reaffirmed: never move or force-push a published tag; ship fixes as a new PATCH version.

### Fixes (see `CHANGELOG.md` → `[0.2.1]`)
- `AppConfig::load_or_recover` / `TuiConfig::load_or_recover` back up unparsable config before defaults are used (prevents token/provider wipe on next save).
- GUI skips `GlobalSnapshot` disk reload while Settings is open (`ui::settings::settings_dialog_open`).
- `hyprpilot-tui` one-shot `oneshot_prompt_from_args` rejects unknown flags/missing files; `--` separator for dash-prefixed prompts.
- Inspector model-list click accounts for `ListState::offset()`.
- `--locked` everywhere; `docs.sh` is offline locally and online when `CI=true`.
- README rewritten for the four-binary release layout.

### Verification
- `cargo test --offline --locked`: **44 passed** (23 lib, 16 `hyprpilot-tui`, 5 integration), 0 warnings.
- `./scripts/docs.sh check`: passed, 0 warnings / broken links.
- E2E: `hyprpilotd` with a broken `config.toml` in an isolated XDG tree logged the parse error and wrote a `0600` `config.toml.broken-<ts>` byte-identical to the original.

### Gotcha for future agents
- Unix socket paths must be < 108 bytes (`SUN_LEN`): when sandbox-testing the daemon, put `XDG_RUNTIME_DIR` in a short temp dir.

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

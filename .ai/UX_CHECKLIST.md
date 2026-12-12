# HyprPilot — End-to-End UX User-Story Audit & Acceptance Checklist

This checklist captures every end-user journey across GUI (`src/ui/`), TUI (`src/bin/hyprpilot-tui.rs`), `hyprpilotd` (`src/daemon.rs`), AI/Agent/Web tools (`src/ai/`, `src/agent.rs`, `src/web.rs`), Updater (`src/updater.rs`), Storage/Export/Preview, Bug Reporter, and OS installers.

Legend: `[x]` implemented & verified · `[ ]` planned backlog

---

## 1. First-Run Onboarding & API Key Setup

- [x] **[P0] Non-Existent Fallback Default Model IDs**: Ensure `DEFAULT_ANTHROPIC_MODEL` and `DEFAULT_GEMINI_MODEL` (`src/storage/config.rs`) point to verified, currently live lightweight models (`claude-haiku-4-5`, `gemini-2.5-flash`) so first-prompt requests never hit HTTP 404 before model fetch finishes.
- [ ] **[P0] Persist Settings Toggles & Tested Keys**: Fix `src/ui/settings.rs` so toggling Quick Mode / Smart Context / Web Search saves reliably on close (`connect_close_request` no longer overwrites General toggles with stale disk values), and prompt or persist modified provider credentials cleanly. *(Partial in v0.21.0: General toggles & close-request persistence fixed; auto-prompting on unsaved edited API keys remains backlog.)*
- [ ] **[P1] Onboarding "Add API Key" Tab Targeting**: Add `initial_tab: Option<&str>` to `show_settings_dialog`, open directly on `"providers"` (`AI Providers`) from the onboarding CTA and Setup Guide, and align guide text across GUI & TUI.
- [ ] **[P1] TUI `:keys` Activation & Connectivity Test**: When saving a non-empty API key in `Modal::ApiKeys` while the active provider has no key, switch `active_provider_id` cleanly, trigger `FetchModels`, and add a `t: Test` latency check inside `Modal::ApiKeys`.
- [ ] **[P1] TUI Bracketed Paste Support**: Enable `EnableBracketedPaste` / `DisableBracketedPaste` in `TerminalGuard` and handle `Event::Paste(text)` cleanly across `Modal::ApiKeys`, `Modal::AgentPrompt`, and the multi-line composer.

---

## 2. Daily Chat Experience

- [x] **[P0] PDF Attachment Multi-Page Extraction**: Replace `extract_pdf_text(path, Some(10))` (which extracted *only* page 10) in `src/attachments.rs` with `extract_pdf_text_range(path, 1, 10)` (`src/preview.rs`) and return a helpful error if extracted text is empty (e.g., scanned/image-only PDF).
- [x] **[P0] Clean Base64 Handling on Title, Copy & Edit/Branch**: Strip inline `<!-- hyprpilot-img:... -->` payloads via `crate::attachments::extract_prompt_parts()` in `derive_title_from_prompt()` (`src/storage/db.rs`), user message `copy_button`, and Edit/Branch loaders (`native_chat.rs`, `hyprpilot-tui.rs`).
- [x] **[P0] TUI Retry / Regenerate Shortcut & Command**: Bind `Ctrl+Shift+R`, Normal-mode `R`, and `:retry` / `:regen` in `src/bin/hyprpilot-tui.rs` to send `DaemonCmd::RegenerateLast` and show a clear retry hint on TUI error cards.
- [ ] **[P1] Send Sensitivity Sync + Drag-and-Drop / Clipboard Image Paste**: Centralize `update_send_sensitivity()` in `NativeChatPane` to track both composer text and `pending_attachments`, allow attachment-only sends in TUI, and add `gtk4::DropTarget` + `Ctrl+V` texture paste on GUI composer. *(Partial in v0.21.0: centralized GUI send sensitivity & TUI attachment-only Enter sends implemented; drag-and-drop & `Ctrl+V` clipboard image paste remain backlog.)*
- [ ] **[P1] Friendly Error Classification & Recovery Actions**: Map HTTP 401/403, 404, 429 (`Retry-After`), and offline/DNS errors in `src/ai/mod.rs` to concise human guidance and contextual recovery buttons (`Open Settings`, `Switch Model`, `Retry`).
- [ ] **[P2] Stopped Partial Indicator & Non-Clobbered Export/Import Toast**: Surface a subtle `stopped` status tag on canceled replies and keep import/export toast banners visible after selecting the imported conversation.
- [ ] **[P2] Export UX & Rendered HTML Export**: Derive default filename from active conversation title, add `.md`/`.html`/`.json` `FileFilter`s, render Markdown via `pulldown-cmark` in `export::render_html`, and preserve per-message `model` metadata on JSON import.

---

## 3. Live Web Browsing & System Agent Mode

- [x] **[P0] Live Web Search, Weather & URL Fetch Tools (`src/web.rs`)**: Provide auto-allowed read-only `get_weather`, `web_search`, and `web_fetch` tools with SSRF private-IP/loopback/metadata blocking, timeouts, response size limits, and current local date/timezone injection so questions like *"What is the weather today?"* return live verified data.
- [x] **[P0] OS-Specialized Agent Prompt & PowerShell Read-Only Allowlist**: Customize `agent_system_prompt_for(env)` per OS (PowerShell examples on Windows, BSD/macOS on macOS, Linux on Linux) and add safe read-only Windows/macOS diagnostics (`ipconfig`, `systeminfo`, `tasklist`, `get-process`, `get-service`, `get-netipaddress`, `sw_vers`, `sysctl`, etc.) to `READ_ONLY_BINS`.
- [x] **[P1] Split `<tool_call>` Tag Holdback During Streaming**: Replace per-chunk `<tool_call>` substring matching in `src/daemon.rs` with a stateful `ToolTagStreamFilter` holdback buffer so split tags never leak raw JSON into live SSE deltas.
- [x] **[P1] Live Step Progress & Max-Steps Notice**: Broadcast live `"Running (step N/8): <summary>"` daemon status updates while executing tools and append a clear notice if `MAX_AGENT_STEPS` is reached on a tool turn.
- [ ] **[P1] Cross-Chat Approval Context, SSH Password Retry & Esc Reject**: Display the requesting conversation title and `"Jump to chat"` button on approval banners opened in another chat, allow SSH password retries on auth failure, fix SSH hint text, and bind `Esc` to reject in the GUI banner.

---

## 4. App Updates & Release Visibility

- [x] **[P1] Cumulative Multi-Version Changelogs**: Query GitHub Releases list (`/releases?per_page=30`) in `src/updater.rs`, aggregate all intermediate non-draft/non-prerelease versions skipped since `APP_VERSION` (e.g., `v0.14.0 → v0.21.0`), and provide `CHANGELOG.md` range-extraction fallback.
- [x] **[P1] In-App Scrollable "What's New" Viewer (GUI + TUI)**: Render cumulative multi-version release notes inside a scrollable GUI `"What's New"` dialog (`src/ui/window.rs`) and add scrolling (`j`/`k`/`PgUp`/`PgDn`/mouse wheel) to TUI `Modal::Update`.
- [ ] **[P0] Fix "Restart Now" IPC Socket Race & Streaming Warning**: Remove `socket_path()` cleanly before spawning the updated binary in both `window.rs` and `settings.rs` so the new instance never tells the dying process to `"SHOW"` and exit; confirm before restarting if `active_streams` is non-empty. *(Partial in v0.21.0: `socket_path()` removal before spawn fixed in `window.rs` & `settings.rs`; `active_streams` confirmation prompt remains backlog.)*
- [ ] **[P0] Windows Admin Install & Runtime Bundle Updates**: On Windows, detect non-writable `%ProgramFiles%` installs clearly instead of silently falling back to `~/.local/bin`, and sync updated runtime assets when unpacking a Windows `.zip` release.
- [ ] **[P1] GitHub Rate-Limit Fallback & TUI Background Download Re-Open**: Handle HTTP 403 rate limits cleanly (fallback to releases redirect / clear error + `"Open Releases"`), show `"Retry"` on GUI check failures, and keep TUI `:update` reattaching to active downloads. *(Partial in v0.21.0: HTTP 403 rate-limit messaging implemented; GUI Retry CTA & TUI background download re-attach remain backlog.)*

---

## 5. Cross-Platform Intelligence & Parity

- [x] **[P0] Intelligent OS Context Engine (`src/context.rs`)**: Auto-detect OS/distro, desktop environment, shell, and package managers (`winget`/`choco`/`brew`/`pacman`/`apt`) to tailor Quick Mode system prompts, toggle labels (`Windows Quick` / `macOS Quick` / `Linux Quick`), welcome suggestion chips, and dynamic prompt hints per platform — never injecting Arch Linux instructions on Windows or macOS.
- [ ] **[P0] Hide Win32 `WinWebViewHost` Under GTK Popovers & Dialogs**: Call `set_visible(false/true)` on active Windows WebView2 surfaces whenever GTK popovers, Settings, Shortcuts, Onboarding, or Bug Report dialogs open; sync URL changes and `"Copied URL ✓"` state on Windows portals.
- [ ] **[P1] macOS `Cmd` (`⌘`) Shortcuts & Live Portal Refresh**: Support `META_MASK` + `⌘` keycaps on macOS and implement `rebuild_tabs()` on the macOS Web Portals view.
- [ ] **[P1] Dynamic Config/Socket Paths & Unified Hotkey Docs**: Replace hardcoded `~/.config/hyprpilot` / `~/.local/share/...` / mismatched `SUPER + SPACE` references in `src/cli_help.rs`, `src/ui/settings.rs`, and `scripts/install-linux.sh` with runtime path helpers and consistent defaults.
- [ ] **[P2] Installer Parity**: Add `-Uninstall`, running-process cleanup, and Start Menu icons to `scripts/install-windows.ps1`, plus SHA-256 verification and clear missing-Homebrew guidance in `scripts/install-macos.sh`.

---

## 6. Sidebar, History Search, Preview, Web Portals, Settings & Bug Reporting

- [ ] **[P1] Uncapped History Pagination, TUI Message-Body Search & GUI In-Thread `Ctrl+F`**: Add daemon-backed `SearchConversations` supporting full message content across GUI & TUI, load older chats beyond 100, and add `Ctrl+F` find-in-thread in GUI `NativeChatPane`.
- [ ] **[P1] Preview Guardrails & Tab Restoration**: Cap `CodeOrText` reads in Preview (e.g., 2 MB with `"Open Externally"` button), support image zoom, unify `expand_user_path` for Windows `~`, and restore the previous `Chat`/`Web Portals` tab when closing Preview.
- [ ] **[P1] Settings Polish**: Show configured check/active badges on provider pills, replace single-line `custom_system_prompt` entry with a multi-line `GtkTextView`, and validate/auto-prefix URLs with error banners in `build_portals_page`.
- [ ] **[P2] Web Portals Clear Cookies & Editable URL Bar**: Add `"Clear Portal Cookies & Cache"` in Settings and direct URL entry in `WebPortalPane`.
- [ ] **[P0] Non-Blocking TUI Bug Reporting & Real GUI Diagnostics**: Move `:bug` and `:bugs track` HTTP calls onto background threads in `hyprpilot-tui.rs`, pass real status text into `DiagnosticsSnapshot::capture`, refresh `"Your Reported Bugs"` after submission, include `"View Issue ↗"`, and aggregate multi-bug resolution banners.

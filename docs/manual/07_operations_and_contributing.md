# Maintainer Runbooks, Testing & Doc-Sync Workflow

This chapter documents verification suites, release deployment, operational troubleshooting, and the policy for keeping documentation synchronized with every code change.

## Automated Test Suites

| Suite | Target | Coverage |
| --- | --- | --- |
| Library unit tests (`cargo test --offline --lib`) | `src/` | Daemon concurrent multi-chat & idle auto-follow (`daemon::tests`), SSE parsers (`ai::*`), model auto-pick, SQLite CRUD/search (`storage::db`), config hotkeys, Hyprland Lua/conf rendering & monitor clamping, Poppler & HTML preview helpers, GTK Markdown parser, Ratatui ANSI renderer |
| TUI client unit tests (`cargo test --offline --bin hyprpilot-tui`) | `src/bin/hyprpilot-tui.rs` | Scroll-lock during streaming (`scrolling_up_during_stream_keeps_scroll_position`, `scrolling_down_to_bottom_re_enables_auto_scroll`), idle auto-follow & non-blocking chat switch (`client_mirrors_idle_stream_and_allows_switching_chats`), long prompt wrapping, pane-clamped selection, copy extraction, artifact extraction |
| Integration tests (`tests/behavior_integration.rs`) | End-to-end | Local mock HTTP/SSE servers for OpenAI, Gemini, and Anthropic streaming + model discovery; SQLite regenerate + Markdown pipeline; Preview format detection & HTML/SVG helpers |
| GUI live widget smoke test (`./target/release/hyprpilot --self-test`) | `run_gui_self_test` | Exercises CSS dark/light loading, `adw::OverlaySplitView`, `PreviewPane`, `NativeChatPane` Markdown rendering & reset, and Settings open/close (requires Wayland/X11 display) |

## Build, Install & Upgrade Runbook

```bash
# 1. Verify tests & zero-warning compilation
cargo test --offline

# 2. Verify docs & intra-doc links (catches stale code references)
./scripts/docs.sh check

# 3. Build optimized release binaries
cargo build --release --offline

# 4. Install all 4 binaries
install -m 755 target/release/{hyprpilot,hyprpilotd,hyprpilot-tui,hyprpilot-toggle} ~/.local/bin/

# 5. Restart persistent GUI if already running in background (hyprpilotd auto-upgrades via BUILD_ID)
hyprpilot --quit || true
```

## Troubleshooting Runbook

- **GUI or TUI won't sync after an upgrade**: Check running processes (`ps -ef | grep hyprpilot`). While `hyprpilotd` auto-upgrades via `BUILD_ID` on new client connections, a long-lived background `hyprpilot` GUI process must be restarted (`hyprpilot --quit`) so it loads the new client code.
- **Stale socket prevents startup**: Remove leftover Unix sockets in `$XDG_RUNTIME_DIR/` (`hyprpilotd.sock`, `hyprpilot.sock`, `hyprpilot-kitty.sock`) and re-toggle.
- **PDF preview fails in GUI or TUI**: Confirm `poppler` (`pdfinfo`, `pdftoppm`, `pdftotext`) is installed (`pacman -S poppler`).
- **Copy buttons do nothing on Wayland**: Confirm `wl-clipboard` (`wl-copy`) is installed (`pacman -S wl-clipboard`).
- **Window opens on wrong monitor or off-screen**: Run `hyprctl -j monitors` and verify one monitor reports `"focused": true`; re-run `hyprpilot --install-hyprland` if rules are outdated.
- **`cargo test` or `--self-test` fails with `Failed to open display`**: Ensure `WAYLAND_DISPLAY` or `DISPLAY` is exported in the session (not inside a headless/sandboxed shell).

## Keeping Documentation In-Sync After Every Change

> **Maintainer Rule:** Documentation is part of the Definition of Done for every PR/commit.

Whenever you modify code in `src/`, update the corresponding chapter in `docs/manual/` (and SVG diagrams in `docs/assets/` if process topology, wire protocol, or schemas changed), then run:

```bash
./scripts/docs.sh check
```

1. Because `./scripts/docs.sh` automatically runs `scripts/gen_code_index.py` to regenerate [`code_index`](crate::manual::code_index) and [`code_ref`](crate::manual::code_ref) from live source code and compiles Rustdoc with `RUSTDOCFLAGS="-D warnings -D rustdoc::broken_intra_doc_links"`, **the full file/class/method inventory and call graph always stay current, and any renamed or deleted Rust symbol referenced in prose fails the doc build immediately**.
2. To view the rendered site locally at any time:

```bash
./scripts/docs.sh serve 8080
# Open http://127.0.0.1:8080/
```

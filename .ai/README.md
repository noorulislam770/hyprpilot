# `.ai/` — Multi-Agent Engineering Workspace

Welcome to the AI context hub for **HyprPilot** (`/mnt/shared126/hyprpilot`).
Any AI model or developer resuming work on this repository should read this folder first before editing code or running releases.

## Reading Order for New Agents

1. **[ARCHITECTURE.md](ARCHITECTURE.md)** — Process topology (`hyprpilot`, `hyprpilot-tui`, `hyprpilot-toggle`, `hyprpilotd`), IPC lockstep handshake, SQLite WAL storage, config separation, and hard engineering invariants.
2. **[DESIGN_SYSTEM.md](DESIGN_SYSTEM.md)** — Unified **Obsidian Slate + Sky Focus + Terracotta** visual specification shared by GTK4/Libadwaita (`assets/style*.css`) and Ratatui (`src/bin/hyprpilot-tui.rs` & `src/markdown.rs`).
3. **[CONVENTIONS.md](CONVENTIONS.md)** — Coding rules, test & doc gates (`./scripts/docs.sh check`), SemVer policy, and release checklist.
4. **[history/SESSION_LOG.md](history/SESSION_LOG.md)** — Chronological record of releases, multi-agent audit cycles, root causes fixed, and verification baselines.
5. **[TASKS.md](TASKS.md)** — Active operational status, verified test baselines, and future roadmap items.
6. **[UX_CHECKLIST.md](UX_CHECKLIST.md)** — End-to-end user-story UX audit and acceptance checklist across GUI, TUI, Agent, Updater, and cross-platform flows.
7. **[CLOUD_SERVER_ARCHITECTURE.md](CLOUD_SERVER_ARCHITECTURE.md)** — Custom Rust `axum` + SQLite WAL Phase 1 telemetry server (`server/`) and Phase 2 E2EE cross-device sync blueprint.
8. **Reproducible Word Design Suite (`docs/design/`)** — Single-source `docs/design/architecture_spec.json` + `scripts/gen_design_docs.py` generates `HyprPilot_Design_Document.docx`, `HyprPilot_HLD.docx`, `HyprPilot_LLD.docx`, 7 shared SVGs (`docs/assets/`), and extended changelog chapters (`docs/manual/09_*`, `10_*`).

## Reusable Role Prompts (`prompts/`)

When performing systematic review cycles or spawning specialist subagents, reuse the prompts in:
- [`prompts/architecture-audit.md`](prompts/architecture-audit.md) — Systems Architect audit & backend hardening
- [`prompts/qa-verification.md`](prompts/qa-verification.md) — QA Engineer functional & live-process verification
- [`prompts/ui-ux-cohesion.md`](prompts/ui-ux-cohesion.md) — UI/UX Designer TUI+GUI visual and interaction cohesion audit

## Essential Workspace Commands

```bash
cargo test --offline                        # Full unit + TUI + integration suite
./scripts/docs.sh check                     # Regenerate code index/call-graph + strict rustdoc check
cargo build --release --offline --bins      # Build all 4 release binaries
./target/release/hyprpilot --self-test      # Live GTK4 widget & Settings self-test (Wayland/X11)
./scripts/release.sh --version              # Inspect release/packaging workflow
```

> **Maintainer Rule:** Update `CHANGELOG.md`, relevant chapters in `docs/manual/`, and `.ai/history/SESSION_LOG.md` whenever behavior, protocol, configuration, or architecture changes.

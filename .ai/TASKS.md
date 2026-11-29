# Active Tasks & Roadmap

## Current Status (`v0.2.0`)
- [x] **Cycle 1–3 Fixes** committed (`5cc8e28`) across backend daemon, TUI, Markdown, and GTK4 GUI
- [x] **41/41 tests passing** (`cargo test --offline`) with zero compiler warnings
- [x] **Maintainer Docs** verified (`./scripts/docs.sh check`, 26 files indexed)
- [x] **Live QA** verified (`--self-test`, live PTY `hyprpilot-tui`, multi-client `hyprpilotd` probe)
- [x] **`.ai/` Workspace**, `CHANGELOG.md`, `v0.2.0` versioning + `--version` flags, and GitHub Release pipeline added

## Next / Future Backlog (P2 Polish & Enhancements)
- [ ] **GitHub Auth / First Release Push**: Authenticate `gh auth login` (or push tag `v0.2.0` to `origin`) so `.github/workflows/release.yml` publishes `v0.2.0` and `latest` binaries automatically on GitHub Releases.
- [ ] **Inline GUI Edit & Branch/Retry**: Allow editing an earlier user prompt in GUI/TUI and branching from that message.
- [ ] **TUI Config Export / Profiles**: Per-workspace or named TUI layout presets via `:layout save <name>`.
- [ ] **Streaming Cancel Partial Save**: Optionally persist partial assistant tokens when clicking Stop (`■ Stop`) marked `[stopped]` instead of discarding them.

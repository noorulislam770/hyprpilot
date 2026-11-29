# Engineering Conventions & Release Workflow

## 1. Code Quality Standards

- **Zero Warnings Policy**: `cargo test --offline`, `cargo build --release --offline --bins`, and `./scripts/docs.sh check` (which sets `-D warnings -D rustdoc::broken_intra_doc_links`) must all finish with zero compiler/doc warnings.
- **Small Focused Edits**: Keep UI/async side effects non-blocking, preserve existing doc comments unless code changed, and avoid duplicating logic across GUI, TUI, and daemon modules.
- **Tests First on Behavior Changes**:
  - Daemon protocol/concurrency changes belong in `src/daemon.rs` tests or `tests/behavior_integration.rs`.
  - Markdown/HTML/PDF edge cases belong in `src/markdown.rs`, `src/preview.rs`, or `src/ui/markdown_gtk.rs`.
  - TUI rendering/keybind/search regressions belong in `src/bin/hyprpilot-tui.rs` (`TestBackend` unit tests).

## 2. Semantic Versioning & Changelog Discipline

- `Cargo.toml` package version (`env!("CARGO_PKG_VERSION")`) is the single runtime source of truth, reported by `--version` / `-V` on every binary and exported as `hyprpilot::APP_VERSION`.
- Follow **Semantic Versioning (`MAJOR.MINOR.PATCH`)**:
  - `PATCH` (`0.2.x`): Bug fixes, UI polish, doc updates, packaging tweaks with backward-compatible config/IPC.
  - `MINOR` (`0.x.0`): New features, modal/UI redesigns, new config keys with backward-compatible defaults, new IPC commands.
  - `MAJOR` (`x.0.0`): Breaking config, DB schema, or protocol changes requiring migration.
- Every release must have a dated entry in `CHANGELOG.md` matching the exact version header `## [X.Y.Z] - YYYY-MM-DD`.

## 3. Release & GitHub Binary Publishing Runbook

1. Update version in `Cargo.toml` + finalize `CHANGELOG.md` + update `.ai/history/SESSION_LOG.md`.
2. Run the full verification & packaging pipeline:
   ```bash
   ./scripts/release.sh
   ```
   Or dry-run packaging locally without creating a tag/push:
   ```bash
   ./scripts/release.sh --dry-run
   ```
3. `scripts/release.sh` runs:
   - `cargo test --offline`
   - `./scripts/docs.sh check`
   - `cargo build --release --offline --bins`
   - `./target/release/hyprpilot --self-test` (when `WAYLAND_DISPLAY`/`DISPLAY` is present)
   - Installs all 4 binaries to `~/.local/bin/`
   - Packages `dist/vX.Y.Z/hyprpilot-vX.Y.Z-linux-<arch>.tar.gz`, `hyprpilot-linux-<arch>.tar.gz` (latest rolling asset name), individual binaries, and `SHA256SUMS.txt`
   - Tags `vX.Y.Z`, pushes `main` + tag to `origin` (triggering `.github/workflows/release.yml` which publishes the GitHub Release marked `Latest`), and optionally uploads via `gh` when authenticated (`--upload-gh`).

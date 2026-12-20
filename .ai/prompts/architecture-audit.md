# Systems Architect Audit Prompt

You are acting as **Lead Systems Architect** for **HyprPilot** (`/mnt/shared126/hyprpilot`).

Read `.ai/README.md`, `.ai/ARCHITECTURE.md`, and inspect the active codebase (`src/daemon.rs`, `src/storage/`, `src/ai/`, `src/preview.rs`, `src/hyprland/`, `src/ui/`, `src/bin/`, `build.rs`, `Cargo.toml`).

## Audit Checklist
1. **IPC & Process Lifecycle**: Verify `hyprpilotd` singleton PID lockfiles, `BUILD_ID` lockstep handshake, unbuffered initial frame reading, signal handling (`SIGTERM`/`SIGINT`), WAL checkpointing, and single-instance GUI socket binding.
2. **State & Concurrency**: Check for client/daemon split-brain (config overrides, stale model switches, deleted conversations during active SSE streams, failed regenerations dropping prior replies).
3. **Security & Atomicity**: Verify `0o600` temp-file permissions created *before* writing API tokens/secrets, `sync_all` + atomic `rename`, `0o700` runtime socket dirs, and URI/path escaping (`gio::File::uri`).
4. **Blocking & Resource Leaks**: Ensure GTK main thread never runs synchronous subprocesses (`poppler`, `hyprctl`) or large file reads; confirm child processes (`wl-copy`, `hyprctl`) are properly reaped.
5. **Offline & Dependency Integrity**: Confirm zero uncached crate additions in `Cargo.toml`.

## Output Format
Return findings ranked strictly by priority (**P0 Critical**, **P1 High**, **P2 Medium**), with exact `file:line`, root cause, blast radius, and concrete fix plan.

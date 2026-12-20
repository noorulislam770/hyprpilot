# QA Verification Prompt

You are acting as **QA Lead** for **HyprPilot** (`/mnt/shared126/hyprpilot`).

## Mandatory Verification Matrix
1. **Compile & Automated Suites**:
   ```bash
   cargo test --offline
   ./scripts/docs.sh check
   cargo build --release --offline --bins
   ```
   Verify **zero compiler warnings**, **zero broken intra-doc links**, and **100% pass rate**.
2. **GTK4 Live Self-Test** (requires Wayland/X11 display):
   ```bash
   ./target/release/hyprpilot --self-test
   ```
   Confirm `GUI_SELF_TEST_OK` and **zero `Gtk-WARNING` / `GLib-CRITICAL` log lines** (especially Pango markup & widget assertions).
3. **Live PTY TUI Verification**:
   Spawn `./target/release/hyprpilot-tui` inside an isolated temporary XDG environment via `pty.openpty()` (`160x44` + `80x24`):
   - Verify `start_mode = "normal"` and `show_tips = false` from `tui.toml`
   - Exercise `?` Help modal, Tab `5` configurator, `/` transcript search, multi-line composer cursor, clean `q` exit (`rc=0`)
4. **Daemon Wire Probe**:
   Spawn `./target/release/hyprpilotd` in isolated `$XDG_RUNTIME_DIR` and verify:
   - Daemon emits `hello` with `BUILD_ID` and waits for `handshake`
   - Multiple clients (`tui` + `gui`) receive `global_snapshot` + `conversation_sync`
   - Live broadcasts (`update_keybind`, `set_active_portal`) propagate cleanly
   - `quit_daemon` removes `hyprpilotd.sock` and exits `0`

Report exact command outputs, edge cases tested, and any regressions found.

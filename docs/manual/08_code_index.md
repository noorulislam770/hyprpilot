# Complete Codebase Index & Call-Graph Reference

This index is automatically generated from the live Rust source tree (`scripts/gen_code_index.py`) every time `./scripts/docs.sh` builds or checks documentation.

- **Total Files Indexed**: 26 (`15727` lines of Rust)
- **Data Types / Enums / Constants**: 91
- **Production Functions & Methods**: 287
- **Automated Tests**: 39

## Subsystem Code Reference Chapters

| Subsystem Chapter | Files Covered | Rustdoc Link |
| --- | --- | --- |
| **Shared Daemon & IPC Hub** | `src/daemon.rs`, `src/bin/hyprpilotd.rs`, `build.rs` | [`code_ref::daemon`](crate::manual::code_ref::daemon) |
| **GTK4 / Libadwaita GUI & Web Portals** | `src/main.rs`, `src/ui/mod.rs`, `src/ui/window.rs`, `src/ui/native_chat.rs`, `src/ui/markdown_gtk.rs`, `src/ui/preview.rs`, `src/ui/web_portal.rs`, `src/ui/settings.rs` | [`code_ref::gui`](crate::manual::code_ref::gui) |
| **Ratatui TUI & CLI Tools** | `src/bin/hyprpilot-tui.rs` | [`code_ref::tui`](crate::manual::code_ref::tui) |
| **AI Streaming, Telemetry, Markdown & Preview Engines** | `src/ai/mod.rs`, `src/ai/openai_compat.rs`, `src/ai/anthropic.rs`, `src/ai/gemini.rs`, `src/ai/models.rs`, `src/preview.rs`, `src/markdown.rs` | [`code_ref::ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| **Storage, Config, Hyprland Integration & Tests** | `src/lib.rs`, `src/storage/mod.rs`, `src/storage/config.rs`, `src/storage/db.rs`, `src/hyprland/mod.rs`, `src/bin/hyprpilot-toggle.rs`, `tests/behavior_integration.rs` | [`code_ref::storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |

## Cross-Subsystem Call Matrix

| Caller Subsystem | Callee Subsystem | Direct Internal Call Edges |
| --- | --- | ---: |
| [`daemon`](crate::manual::code_ref::daemon) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 32 |
| [`tui`](crate::manual::code_ref::tui) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 25 |
| [`gui`](crate::manual::code_ref::gui) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 24 |
| [`tui`](crate::manual::code_ref::tui) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 12 |
| [`gui`](crate::manual::code_ref::gui) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 10 |
| [`daemon`](crate::manual::code_ref::daemon) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 3 |
| [`gui`](crate::manual::code_ref::gui) | [`daemon`](crate::manual::code_ref::daemon) | 2 |
| [`tui`](crate::manual::code_ref::tui) | [`daemon`](crate::manual::code_ref::daemon) | 2 |

## Full Repository File Inventory

| File | Lines | Types | Functions/Methods | Tests | Reference Chapter |
| --- | ---: | ---: | ---: | ---: | --- |
| [`src/daemon.rs`](../code_ref/daemon/index.html#file-src-daemon-rs) ([src](../../../src/hyprpilot/daemon.rs.html)) | 1308 | 13 | 19 | 1 | [`daemon`](crate::manual::code_ref::daemon) |
| [`src/bin/hyprpilotd.rs`](../code_ref/daemon/index.html#file-src-bin-hyprpilotd-rs) ([src](../../../src/hyprpilotd/hyprpilotd.rs.html)) | 5 | 0 | 1 | 0 | [`daemon`](crate::manual::code_ref::daemon) |
| [`build.rs`](../code_ref/daemon/index.html#file-build-rs) ([src](../../../src/hyprpilot_build/build.rs.html)) | 23 | 0 | 2 | 0 | [`daemon`](crate::manual::code_ref::daemon) |
| [`src/main.rs`](../code_ref/gui/index.html#file-src-main-rs) ([src](../../../src/hyprpilot_bin/main.rs.html)) | 111 | 0 | 1 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/mod.rs`](../code_ref/gui/index.html#file-src-ui-mod-rs) ([src](../../../src/hyprpilot/ui/mod.rs.html)) | 64 | 2 | 3 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/window.rs`](../code_ref/gui/index.html#file-src-ui-window-rs) ([src](../../../src/hyprpilot/ui/window.rs.html)) | 622 | 0 | 8 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/native_chat.rs`](../code_ref/gui/index.html#file-src-ui-native_chat-rs) ([src](../../../src/hyprpilot/ui/native_chat.rs.html)) | 1229 | 3 | 33 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/markdown_gtk.rs`](../code_ref/gui/index.html#file-src-ui-markdown_gtk-rs) ([src](../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 554 | 3 | 6 | 1 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/preview.rs`](../code_ref/gui/index.html#file-src-ui-preview-rs) ([src](../../../src/hyprpilot/ui/preview.rs.html)) | 638 | 2 | 15 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/web_portal.rs`](../code_ref/gui/index.html#file-src-ui-web_portal-rs) ([src](../../../src/hyprpilot/ui/web_portal.rs.html)) | 324 | 2 | 6 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/settings.rs`](../code_ref/gui/index.html#file-src-ui-settings-rs) ([src](../../../src/hyprpilot/ui/settings.rs.html)) | 1076 | 3 | 10 | 1 | [`gui`](crate::manual::code_ref::gui) |
| [`src/bin/hyprpilot-tui.rs`](../code_ref/tui/index.html#file-src-bin-hyprpilot-tui-rs) ([src](../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 6139 | 33 | 57 | 14 | [`tui`](crate::manual::code_ref::tui) |
| [`src/ai/mod.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-mod-rs) ([src](../../../src/hyprpilot/ai/mod.rs.html)) | 211 | 3 | 6 | 0 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/openai_compat.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-openai_compat-rs) ([src](../../../src/hyprpilot/ai/openai_compat.rs.html)) | 94 | 0 | 3 | 1 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/anthropic.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-anthropic-rs) ([src](../../../src/hyprpilot/ai/anthropic.rs.html)) | 132 | 0 | 3 | 1 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/gemini.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-gemini-rs) ([src](../../../src/hyprpilot/ai/gemini.rs.html)) | 115 | 0 | 3 | 1 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/models.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-models-rs) ([src](../../../src/hyprpilot/ai/models.rs.html)) | 326 | 2 | 7 | 3 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/preview.rs`](../code_ref/ai_and_preview/index.html#file-src-preview-rs) ([src](../../../src/hyprpilot/preview.rs.html)) | 230 | 2 | 8 | 3 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/markdown.rs`](../code_ref/ai_and_preview/index.html#file-src-markdown-rs) ([src](../../../src/hyprpilot/markdown.rs.html)) | 647 | 2 | 19 | 2 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/lib.rs`](../code_ref/storage_and_hyprland/index.html#file-src-lib-rs) ([src](../../../src/hyprpilot/lib.rs.html)) | 29 | 3 | 0 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/mod.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-mod-rs) ([src](../../../src/hyprpilot/storage/mod.rs.html)) | 4 | 0 | 0 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/config.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-config-rs) ([src](../../../src/hyprpilot/storage/config.rs.html)) | 477 | 10 | 21 | 1 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/db.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-db-rs) ([src](../../../src/hyprpilot/storage/db.rs.html)) | 275 | 3 | 13 | 1 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/hyprland/mod.rs`](../code_ref/storage_and_hyprland/index.html#file-src-hyprland-mod-rs) ([src](../../../src/hyprpilot/hyprland/mod.rs.html)) | 777 | 5 | 40 | 4 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/bin/hyprpilot-toggle.rs`](../code_ref/storage_and_hyprland/index.html#file-src-bin-hyprpilot-toggle-rs) ([src](../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html)) | 10 | 0 | 1 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`tests/behavior_integration.rs`](../code_ref/storage_and_hyprland/index.html#file-tests-behavior_integration-rs) ([src](../../../src/hyprpilot_tests/behavior_integration.rs.html)) | 307 | 0 | 2 | 5 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |

## Top Architectural Hub Functions (Most Callers / Callees)

| Symbol | File | Outgoing Calls | Incoming Callers |
| --- | --- | ---: | ---: |
| [`build_main_window_inner`](../code_ref/gui/index.html#fn-src-ui-window-rs-build_main_window_inner-32) | `src/ui/window.rs:32` | 24 | 3 |
| [`TuiClient::handle_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1463) | `src/bin/hyprpilot-tui.rs:1463` | 17 | 2 |
| [`TuiClient::render`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-3324) | `src/bin/hyprpilot-tui.rs:3324` | 15 | 3 |
| [`handle_daemon_cmd`](../code_ref/daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-544) | `src/daemon.rs:544` | 14 | 1 |
| [`AppConfig::load`](../code_ref/storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349) | `src/storage/config.rs:349` | 4 | 10 |
| [`start_prompt_in_daemon`](../code_ref/daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-790) | `src/daemon.rs:790` | 12 | 1 |
| [`main`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-5588) | `src/bin/hyprpilot-tui.rs:5588` | 12 | 0 |
| [`toggle_tui_or_launch`](../code_ref/storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364) | `src/hyprland/mod.rs:364` | 11 | 1 |
| [`PreviewPane::open_file`](../code_ref/gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-381) | `src/ui/preview.rs:381` | 9 | 3 |
| [`TuiClient::handle_normal_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1688) | `src/bin/hyprpilot-tui.rs:1688` | 10 | 1 |
| [`run_daemon`](../code_ref/daemon/index.html#fn-src-daemon-rs-run_daemon-377) | `src/daemon.rs:377` | 10 | 1 |
| [`main`](../code_ref/gui/index.html#fn-src-main-rs-main-18) | `src/main.rs:18` | 11 | 0 |
| [`run_gui_self_test`](../code_ref/gui/index.html#fn-src-ui-window-rs-run_gui_self_test-578) | `src/ui/window.rs:578` | 10 | 1 |
| [`TuiClient::execute_vim_command`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2018) | `src/bin/hyprpilot-tui.rs:2018` | 9 | 1 |
| [`TuiClient::handle_modal_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2200) | `src/bin/hyprpilot-tui.rs:2200` | 8 | 2 |
| [`regenerate_in_daemon`](../code_ref/daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-896) | `src/daemon.rs:896` | 9 | 1 |
| [`render_markdown_lines`](../code_ref/ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-10) | `src/markdown.rs:10` | 2 | 8 |
| [`AppConfig::save`](../code_ref/storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-390) | `src/storage/config.rs:390` | 3 | 7 |
| [`NativeChatPane::refresh_history`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-670) | `src/ui/native_chat.rs:670` | 4 | 6 |
| [`NativeChatPane::handle_daemon_event`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864) | `src/ui/native_chat.rs:864` | 9 | 1 |
| [`TuiClient::send_cmd`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-697) | `src/bin/hyprpilot-tui.rs:697` | 0 | 9 |
| [`TuiClient::handle_mouse`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1073) | `src/bin/hyprpilot-tui.rs:1073` | 8 | 1 |
| [`run_oneshot`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-5368) | `src/bin/hyprpilot-tui.rs:5368` | 8 | 1 |
| [`run_hyprctl`](../code_ref/storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-run_hyprctl-82) | `src/hyprland/mod.rs:82` | 0 | 9 |
| [`restore_geometry_for`](../code_ref/storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-restore_geometry_for-314) | `src/hyprland/mod.rs:314` | 7 | 2 |
| [`sync_hyprland_config`](../code_ref/storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-624) | `src/hyprland/mod.rs:624` | 7 | 2 |
| [`Renderer::handle_event`](../code_ref/ai_and_preview/index.html#fn-src-markdown-rs-renderer-handle_event-172) | `src/markdown.rs:172` | 8 | 1 |
| [`NativeChatPane::send_daemon`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-389) | `src/ui/native_chat.rs:389` | 0 | 9 |
| [`NativeChatPane::wire_signals`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-415) | `src/ui/native_chat.rs:415` | 7 | 2 |
| [`PreviewPane::refresh_current_pdf`](../code_ref/gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-495) | `src/ui/preview.rs:495` | 5 | 4 |

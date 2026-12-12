# Complete Codebase Index & Call-Graph Reference

This index is automatically generated from the live Rust source tree (`scripts/gen_code_index.py`) every time `./scripts/docs.sh` builds or checks documentation.

- **Total Files Indexed**: 26 (`28666` lines of Rust)
- **Data Types / Enums / Constants**: 123
- **Production Functions & Methods**: 472
- **Automated Tests**: 71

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
| [`daemon`](crate::manual::code_ref::daemon) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 42 |
| [`gui`](crate::manual::code_ref::gui) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 40 |
| [`tui`](crate::manual::code_ref::tui) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 33 |
| [`tui`](crate::manual::code_ref::tui) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 30 |
| [`gui`](crate::manual::code_ref::gui) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 14 |
| [`daemon`](crate::manual::code_ref::daemon) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 6 |
| [`gui`](crate::manual::code_ref::gui) | [`daemon`](crate::manual::code_ref::daemon) | 5 |
| [`tui`](crate::manual::code_ref::tui) | [`daemon`](crate::manual::code_ref::daemon) | 4 |
| [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 2 |
| [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | [`daemon`](crate::manual::code_ref::daemon) | 1 |

## Full Repository File Inventory

| File | Lines | Types | Functions/Methods | Tests | Reference Chapter |
| --- | ---: | ---: | ---: | ---: | --- |
| [`src/daemon.rs`](../code_ref/daemon/index.html#file-src-daemon-rs) ([src](../../../src/hyprpilot/daemon.rs.html)) | 2878 | 16 | 46 | 8 | [`daemon`](crate::manual::code_ref::daemon) |
| [`src/bin/hyprpilotd.rs`](../code_ref/daemon/index.html#file-src-bin-hyprpilotd-rs) ([src](../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 | [`daemon`](crate::manual::code_ref::daemon) |
| [`build.rs`](../code_ref/daemon/index.html#file-build-rs) ([src](../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 | [`daemon`](crate::manual::code_ref::daemon) |
| [`src/main.rs`](../code_ref/gui/index.html#file-src-main-rs) ([src](../../../src/hyprpilot_bin/main.rs.html)) | 214 | 0 | 2 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/mod.rs`](../code_ref/gui/index.html#file-src-ui-mod-rs) ([src](../../../src/hyprpilot/ui/mod.rs.html)) | 95 | 2 | 5 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/window.rs`](../code_ref/gui/index.html#file-src-ui-window-rs) ([src](../../../src/hyprpilot/ui/window.rs.html)) | 2191 | 1 | 17 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/native_chat.rs`](../code_ref/gui/index.html#file-src-ui-native_chat-rs) ([src](../../../src/hyprpilot/ui/native_chat.rs.html)) | 3622 | 4 | 83 | 5 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/markdown_gtk.rs`](../code_ref/gui/index.html#file-src-ui-markdown_gtk-rs) ([src](../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 1267 | 5 | 21 | 2 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/preview.rs`](../code_ref/gui/index.html#file-src-ui-preview-rs) ([src](../../../src/hyprpilot/ui/preview.rs.html)) | 837 | 2 | 21 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/web_portal.rs`](../code_ref/gui/index.html#file-src-ui-web_portal-rs) ([src](../../../src/hyprpilot/ui/web_portal.rs.html)) | 855 | 3 | 9 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/settings.rs`](../code_ref/gui/index.html#file-src-ui-settings-rs) ([src](../../../src/hyprpilot/ui/settings.rs.html)) | 1836 | 3 | 12 | 1 | [`gui`](crate::manual::code_ref::gui) |
| [`src/bin/hyprpilot-tui.rs`](../code_ref/tui/index.html#file-src-bin-hyprpilot-tui-rs) ([src](../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 9613 | 44 | 90 | 21 | [`tui`](crate::manual::code_ref::tui) |
| [`src/ai/mod.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-mod-rs) ([src](../../../src/hyprpilot/ai/mod.rs.html)) | 422 | 5 | 10 | 2 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/openai_compat.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-openai_compat-rs) ([src](../../../src/hyprpilot/ai/openai_compat.rs.html)) | 128 | 0 | 3 | 1 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/anthropic.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-anthropic-rs) ([src](../../../src/hyprpilot/ai/anthropic.rs.html)) | 158 | 0 | 3 | 1 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/gemini.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-gemini-rs) ([src](../../../src/hyprpilot/ai/gemini.rs.html)) | 145 | 0 | 3 | 1 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/models.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-models-rs) ([src](../../../src/hyprpilot/ai/models.rs.html)) | 467 | 4 | 10 | 5 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/preview.rs`](../code_ref/ai_and_preview/index.html#file-src-preview-rs) ([src](../../../src/hyprpilot/preview.rs.html)) | 331 | 2 | 10 | 3 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/markdown.rs`](../code_ref/ai_and_preview/index.html#file-src-markdown-rs) ([src](../../../src/hyprpilot/markdown.rs.html)) | 1033 | 4 | 24 | 5 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/lib.rs`](../code_ref/storage_and_hyprland/index.html#file-src-lib-rs) ([src](../../../src/hyprpilot/lib.rs.html)) | 41 | 4 | 0 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/mod.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-mod-rs) ([src](../../../src/hyprpilot/storage/mod.rs.html)) | 4 | 0 | 0 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/config.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-config-rs) ([src](../../../src/hyprpilot/storage/config.rs.html)) | 721 | 15 | 32 | 3 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/db.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-db-rs) ([src](../../../src/hyprpilot/storage/db.rs.html)) | 518 | 3 | 21 | 3 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/hyprland/mod.rs`](../code_ref/storage_and_hyprland/index.html#file-src-hyprland-mod-rs) ([src](../../../src/hyprpilot/hyprland/mod.rs.html)) | 875 | 6 | 43 | 5 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/bin/hyprpilot-toggle.rs`](../code_ref/storage_and_hyprland/index.html#file-src-bin-hyprpilot-toggle-rs) ([src](../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html)) | 29 | 0 | 1 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`tests/behavior_integration.rs`](../code_ref/storage_and_hyprland/index.html#file-tests-behavior_integration-rs) ([src](../../../src/hyprpilot_tests/behavior_integration.rs.html)) | 314 | 0 | 2 | 5 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |

## Top Architectural Hub Functions (Most Callers / Callees)

| Symbol | File | Outgoing Calls | Incoming Callers |
| --- | --- | ---: | ---: |
| [`build_main_window_inner`](../code_ref/gui/index.html#fn-src-ui-window-rs-build_main_window_inner-102) | `src/ui/window.rs:102` | 60 | 3 |
| [`TuiClient::handle_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2278) | `src/bin/hyprpilot-tui.rs:2278` | 23 | 4 |
| [`handle_daemon_cmd`](../code_ref/daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-998) | `src/daemon.rs:998` | 25 | 1 |
| [`TuiClient::handle_modal_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3701) | `src/bin/hyprpilot-tui.rs:3701` | 22 | 2 |
| [`TuiClient::execute_vim_command`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3066) | `src/bin/hyprpilot-tui.rs:3066` | 20 | 2 |
| [`NativeChatPane::new_with_sync`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181) | `src/ui/native_chat.rs:181` | 20 | 2 |
| [`TuiClient::render_active_modal`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6317) | `src/bin/hyprpilot-tui.rs:6317` | 17 | 1 |
| [`run_daemon`](../code_ref/daemon/index.html#fn-src-daemon-rs-run_daemon-711) | `src/daemon.rs:711` | 17 | 1 |
| [`TuiClient::render`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5434) | `src/bin/hyprpilot-tui.rs:5434` | 13 | 4 |
| [`start_prompt_in_daemon`](../code_ref/daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1485) | `src/daemon.rs:1485` | 16 | 1 |
| [`render_markdown_lines`](../code_ref/ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47) | `src/markdown.rs:47` | 6 | 11 |
| [`main`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-8794) | `src/bin/hyprpilot-tui.rs:8794` | 16 | 0 |
| [`AppConfig::load`](../code_ref/storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-459) | `src/storage/config.rs:459` | 4 | 11 |
| [`NativeChatPane::refresh_history`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233) | `src/ui/native_chat.rs:2233` | 8 | 7 |
| [`PreviewPane::open_file`](../code_ref/gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-441) | `src/ui/preview.rs:441` | 12 | 3 |
| [`TuiClient::handle_normal_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2591) | `src/bin/hyprpilot-tui.rs:2591` | 13 | 1 |
| [`NativeChatPane::send_daemon`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376) | `src/ui/native_chat.rs:1376` | 0 | 14 |
| [`NativeChatPane::wire_signals`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402) | `src/ui/native_chat.rs:1402` | 12 | 2 |
| [`TuiClient::handle_insert_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2491) | `src/bin/hyprpilot-tui.rs:2491` | 11 | 2 |
| [`toggle_tui_or_launch`](../code_ref/storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_tui_or_launch-377) | `src/hyprland/mod.rs:377` | 12 | 1 |
| [`NativeChatPane::handle_daemon_event`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951) | `src/ui/native_chat.rs:2951` | 12 | 1 |
| [`NativeChatPane::append_rendered_message`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346) | `src/ui/native_chat.rs:3346` | 10 | 3 |
| [`run_gui_self_test`](../code_ref/gui/index.html#fn-src-ui-window-rs-run_gui_self_test-2145) | `src/ui/window.rs:2145` | 12 | 1 |
| [`spawn_stream_task`](../code_ref/daemon/index.html#fn-src-daemon-rs-spawn_stream_task-1856) | `src/daemon.rs:1856` | 10 | 2 |
| [`NativeChatPane::apply_conversation_view`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883) | `src/ui/native_chat.rs:2883` | 10 | 2 |
| [`TuiClient::trigger_mouse_action`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1637) | `src/bin/hyprpilot-tui.rs:1637` | 8 | 3 |
| [`main`](../code_ref/gui/index.html#fn-src-main-rs-main-19) | `src/main.rs:19` | 11 | 0 |
| [`AppConfig::save`](../code_ref/storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-510) | `src/storage/config.rs:510` | 3 | 8 |
| [`PreviewPane::refresh_current_pdf`](../code_ref/gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-609) | `src/ui/preview.rs:609` | 7 | 4 |
| [`TuiClient::send_cmd`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1141) | `src/bin/hyprpilot-tui.rs:1141` | 0 | 10 |

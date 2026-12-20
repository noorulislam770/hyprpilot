# Complete Codebase Index & Call-Graph Reference

This index is automatically generated from the live Rust source tree (`scripts/gen_code_index.py`) every time `./scripts/docs.sh` builds or checks documentation.

- **Total Files Indexed**: 26 (`35541` lines of Rust)
- **Data Types / Enums / Constants**: 135
- **Production Functions & Methods**: 527
- **Automated Tests**: 105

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
| [`daemon`](crate::manual::code_ref::daemon) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 56 |
| [`gui`](crate::manual::code_ref::gui) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 47 |
| [`tui`](crate::manual::code_ref::tui) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 34 |
| [`tui`](crate::manual::code_ref::tui) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 30 |
| [`gui`](crate::manual::code_ref::gui) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 14 |
| [`daemon`](crate::manual::code_ref::daemon) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 9 |
| [`gui`](crate::manual::code_ref::gui) | [`daemon`](crate::manual::code_ref::daemon) | 5 |
| [`tui`](crate::manual::code_ref::tui) | [`daemon`](crate::manual::code_ref::daemon) | 4 |
| [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 2 |
| [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | [`daemon`](crate::manual::code_ref::daemon) | 1 |

## Full Repository File Inventory

| File | Lines | Types | Functions/Methods | Tests | Reference Chapter |
| --- | ---: | ---: | ---: | ---: | --- |
| [`src/daemon.rs`](../code_ref/daemon/index.html#file-src-daemon-rs) ([src](../../../src/hyprpilot/daemon.rs.html)) | 5166 | 20 | 57 | 26 | [`daemon`](crate::manual::code_ref::daemon) |
| [`src/bin/hyprpilotd.rs`](../code_ref/daemon/index.html#file-src-bin-hyprpilotd-rs) ([src](../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 | [`daemon`](crate::manual::code_ref::daemon) |
| [`build.rs`](../code_ref/daemon/index.html#file-build-rs) ([src](../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 | [`daemon`](crate::manual::code_ref::daemon) |
| [`src/main.rs`](../code_ref/gui/index.html#file-src-main-rs) ([src](../../../src/hyprpilot_bin/main.rs.html)) | 216 | 0 | 2 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/mod.rs`](../code_ref/gui/index.html#file-src-ui-mod-rs) ([src](../../../src/hyprpilot/ui/mod.rs.html)) | 270 | 5 | 11 | 2 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/window.rs`](../code_ref/gui/index.html#file-src-ui-window-rs) ([src](../../../src/hyprpilot/ui/window.rs.html)) | 2415 | 1 | 18 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/native_chat.rs`](../code_ref/gui/index.html#file-src-ui-native_chat-rs) ([src](../../../src/hyprpilot/ui/native_chat.rs.html)) | 4075 | 4 | 90 | 5 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/markdown_gtk.rs`](../code_ref/gui/index.html#file-src-ui-markdown_gtk-rs) ([src](../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 1364 | 5 | 22 | 4 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/preview.rs`](../code_ref/gui/index.html#file-src-ui-preview-rs) ([src](../../../src/hyprpilot/ui/preview.rs.html)) | 978 | 3 | 24 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/web_portal.rs`](../code_ref/gui/index.html#file-src-ui-web_portal-rs) ([src](../../../src/hyprpilot/ui/web_portal.rs.html)) | 910 | 3 | 10 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/settings.rs`](../code_ref/gui/index.html#file-src-ui-settings-rs) ([src](../../../src/hyprpilot/ui/settings.rs.html)) | 2348 | 3 | 13 | 1 | [`gui`](crate::manual::code_ref::gui) |
| [`src/bin/hyprpilot-tui.rs`](../code_ref/tui/index.html#file-src-bin-hyprpilot-tui-rs) ([src](../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 10989 | 44 | 93 | 23 | [`tui`](crate::manual::code_ref::tui) |
| [`src/ai/mod.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-mod-rs) ([src](../../../src/hyprpilot/ai/mod.rs.html)) | 807 | 7 | 17 | 5 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/openai_compat.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-openai_compat-rs) ([src](../../../src/hyprpilot/ai/openai_compat.rs.html)) | 393 | 0 | 6 | 2 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/anthropic.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-anthropic-rs) ([src](../../../src/hyprpilot/ai/anthropic.rs.html)) | 158 | 0 | 3 | 1 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/gemini.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-gemini-rs) ([src](../../../src/hyprpilot/ai/gemini.rs.html)) | 162 | 0 | 3 | 2 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/models.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-models-rs) ([src](../../../src/hyprpilot/ai/models.rs.html)) | 467 | 4 | 10 | 5 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/preview.rs`](../code_ref/ai_and_preview/index.html#file-src-preview-rs) ([src](../../../src/hyprpilot/preview.rs.html)) | 337 | 2 | 10 | 3 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/markdown.rs`](../code_ref/ai_and_preview/index.html#file-src-markdown-rs) ([src](../../../src/hyprpilot/markdown.rs.html)) | 1342 | 4 | 28 | 6 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/lib.rs`](../code_ref/storage_and_hyprland/index.html#file-src-lib-rs) ([src](../../../src/hyprpilot/lib.rs.html)) | 43 | 4 | 0 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/mod.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-mod-rs) ([src](../../../src/hyprpilot/storage/mod.rs.html)) | 4 | 0 | 0 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/config.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-config-rs) ([src](../../../src/hyprpilot/storage/config.rs.html)) | 809 | 15 | 33 | 5 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/db.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-db-rs) ([src](../../../src/hyprpilot/storage/db.rs.html)) | 805 | 5 | 27 | 4 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/hyprland/mod.rs`](../code_ref/storage_and_hyprland/index.html#file-src-hyprland-mod-rs) ([src](../../../src/hyprpilot/hyprland/mod.rs.html)) | 875 | 6 | 43 | 5 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/bin/hyprpilot-toggle.rs`](../code_ref/storage_and_hyprland/index.html#file-src-bin-hyprpilot-toggle-rs) ([src](../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html)) | 29 | 0 | 1 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`tests/behavior_integration.rs`](../code_ref/storage_and_hyprland/index.html#file-tests-behavior_integration-rs) ([src](../../../src/hyprpilot_tests/behavior_integration.rs.html)) | 507 | 0 | 2 | 6 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |

## Top Architectural Hub Functions (Most Callers / Callees)

| Symbol | File | Outgoing Calls | Incoming Callers |
| --- | --- | ---: | ---: |
| [`build_main_window_inner`](../code_ref/gui/index.html#fn-src-ui-window-rs-build_main_window_inner-143) | `src/ui/window.rs:143` | 69 | 3 |
| [`handle_daemon_cmd`](../code_ref/daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1195) | `src/daemon.rs:1195` | 28 | 2 |
| [`TuiClient::handle_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451) | `src/bin/hyprpilot-tui.rs:2451` | 24 | 5 |
| [`spawn_stream_task`](../code_ref/daemon/index.html#fn-src-daemon-rs-spawn_stream_task-2371) | `src/daemon.rs:2371` | 20 | 6 |
| [`TuiClient::execute_vim_command`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262) | `src/bin/hyprpilot-tui.rs:3262` | 21 | 4 |
| [`TuiClient::handle_modal_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071) | `src/bin/hyprpilot-tui.rs:4071` | 22 | 2 |
| [`NativeChatPane::new_with_sync`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-192) | `src/ui/native_chat.rs:192` | 22 | 2 |
| [`run_daemon`](../code_ref/daemon/index.html#fn-src-daemon-rs-run_daemon-834) | `src/daemon.rs:834` | 20 | 1 |
| [`TuiClient::render`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961) | `src/bin/hyprpilot-tui.rs:5961` | 14 | 5 |
| [`TuiClient::render_active_modal`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904) | `src/bin/hyprpilot-tui.rs:6904` | 17 | 1 |
| [`start_prompt_in_daemon`](../code_ref/daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1908) | `src/daemon.rs:1908` | 16 | 2 |
| [`AppConfig::load`](../code_ref/storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-499) | `src/storage/config.rs:499` | 5 | 13 |
| [`PreviewPane::open_file`](../code_ref/gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-522) | `src/ui/preview.rs:522` | 14 | 3 |
| [`main`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-10017) | `src/bin/hyprpilot-tui.rs:10017` | 16 | 0 |
| [`NativeChatPane::send_daemon`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1439) | `src/ui/native_chat.rs:1439` | 0 | 15 |
| [`NativeChatPane::refresh_history`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2414) | `src/ui/native_chat.rs:2414` | 8 | 7 |
| [`NativeChatPane::handle_daemon_event`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3172) | `src/ui/native_chat.rs:3172` | 14 | 1 |
| [`TuiClient::handle_normal_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777) | `src/bin/hyprpilot-tui.rs:2777` | 13 | 1 |
| [`NativeChatPane::wire_signals`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1465) | `src/ui/native_chat.rs:1465` | 12 | 2 |
| [`run_gui_self_test`](../code_ref/gui/index.html#fn-src-ui-window-rs-run_gui_self_test-2366) | `src/ui/window.rs:2366` | 13 | 1 |
| [`TuiClient::handle_insert_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677) | `src/bin/hyprpilot-tui.rs:2677` | 11 | 2 |
| [`toggle_tui_or_launch`](../code_ref/storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_tui_or_launch-377) | `src/hyprland/mod.rs:377` | 12 | 1 |
| [`AppConfig::save`](../code_ref/storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-562) | `src/storage/config.rs:562` | 3 | 10 |
| [`HistoryDb::create_conversation`](../code_ref/storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173) | `src/storage/db.rs:173` | 0 | 13 |
| [`NativeChatPane::apply_conversation_view`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-3089) | `src/ui/native_chat.rs:3089` | 11 | 2 |
| [`NativeChatPane::append_rendered_message`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3712) | `src/ui/native_chat.rs:3712` | 10 | 3 |
| [`HistoryDb::add_message`](../code_ref/storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240) | `src/storage/db.rs:240` | 1 | 11 |
| [`build_general_page`](../code_ref/gui/index.html#fn-src-ui-settings-rs-build_general_page-177) | `src/ui/settings.rs:177` | 11 | 1 |
| [`TuiClient::poll_server`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316) | `src/bin/hyprpilot-tui.rs:1316` | 6 | 5 |
| [`TuiClient::trigger_mouse_action`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791) | `src/bin/hyprpilot-tui.rs:1791` | 8 | 3 |

# Complete Codebase Index & Call-Graph Reference

This index is automatically generated from the live Rust source tree (`scripts/gen_code_index.py`) every time `./scripts/docs.sh` builds or checks documentation.

- **Total Files Indexed**: 26 (`22991` lines of Rust)
- **Data Types / Enums / Constants**: 107
- **Production Functions & Methods**: 406
- **Automated Tests**: 64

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
| [`daemon`](crate::manual::code_ref::daemon) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 41 |
| [`gui`](crate::manual::code_ref::gui) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 30 |
| [`tui`](crate::manual::code_ref::tui) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 28 |
| [`tui`](crate::manual::code_ref::tui) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 13 |
| [`gui`](crate::manual::code_ref::gui) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 12 |
| [`daemon`](crate::manual::code_ref::daemon) | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | 5 |
| [`gui`](crate::manual::code_ref::gui) | [`daemon`](crate::manual::code_ref::daemon) | 3 |
| [`tui`](crate::manual::code_ref::tui) | [`daemon`](crate::manual::code_ref::daemon) | 3 |
| [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) | 2 |
| [`tui`](crate::manual::code_ref::tui) | [`gui`](crate::manual::code_ref::gui) | 1 |

## Full Repository File Inventory

| File | Lines | Types | Functions/Methods | Tests | Reference Chapter |
| --- | ---: | ---: | ---: | ---: | --- |
| [`src/daemon.rs`](../code_ref/daemon/index.html#file-src-daemon-rs) ([src](../../../src/hyprpilot/daemon.rs.html)) | 1970 | 14 | 35 | 6 | [`daemon`](crate::manual::code_ref::daemon) |
| [`src/bin/hyprpilotd.rs`](../code_ref/daemon/index.html#file-src-bin-hyprpilotd-rs) ([src](../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 | [`daemon`](crate::manual::code_ref::daemon) |
| [`build.rs`](../code_ref/daemon/index.html#file-build-rs) ([src](../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 | [`daemon`](crate::manual::code_ref::daemon) |
| [`src/main.rs`](../code_ref/gui/index.html#file-src-main-rs) ([src](../../../src/hyprpilot_bin/main.rs.html)) | 118 | 0 | 1 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/mod.rs`](../code_ref/gui/index.html#file-src-ui-mod-rs) ([src](../../../src/hyprpilot/ui/mod.rs.html)) | 69 | 2 | 4 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/window.rs`](../code_ref/gui/index.html#file-src-ui-window-rs) ([src](../../../src/hyprpilot/ui/window.rs.html)) | 1718 | 0 | 11 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/native_chat.rs`](../code_ref/gui/index.html#file-src-ui-native_chat-rs) ([src](../../../src/hyprpilot/ui/native_chat.rs.html)) | 2488 | 5 | 65 | 5 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/markdown_gtk.rs`](../code_ref/gui/index.html#file-src-ui-markdown_gtk-rs) ([src](../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 882 | 4 | 16 | 1 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/preview.rs`](../code_ref/gui/index.html#file-src-ui-preview-rs) ([src](../../../src/hyprpilot/ui/preview.rs.html)) | 755 | 2 | 18 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/web_portal.rs`](../code_ref/gui/index.html#file-src-ui-web_portal-rs) ([src](../../../src/hyprpilot/ui/web_portal.rs.html)) | 476 | 2 | 7 | 0 | [`gui`](crate::manual::code_ref::gui) |
| [`src/ui/settings.rs`](../code_ref/gui/index.html#file-src-ui-settings-rs) ([src](../../../src/hyprpilot/ui/settings.rs.html)) | 1631 | 3 | 12 | 1 | [`gui`](crate::manual::code_ref::gui) |
| [`src/bin/hyprpilot-tui.rs`](../code_ref/tui/index.html#file-src-bin-hyprpilot-tui-rs) ([src](../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 8292 | 37 | 84 | 21 | [`tui`](crate::manual::code_ref::tui) |
| [`src/ai/mod.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-mod-rs) ([src](../../../src/hyprpilot/ai/mod.rs.html)) | 286 | 3 | 8 | 1 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/openai_compat.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-openai_compat-rs) ([src](../../../src/hyprpilot/ai/openai_compat.rs.html)) | 111 | 0 | 3 | 1 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/anthropic.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-anthropic-rs) ([src](../../../src/hyprpilot/ai/anthropic.rs.html)) | 137 | 0 | 3 | 1 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/gemini.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-gemini-rs) ([src](../../../src/hyprpilot/ai/gemini.rs.html)) | 125 | 0 | 3 | 1 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/ai/models.rs`](../code_ref/ai_and_preview/index.html#file-src-ai-models-rs) ([src](../../../src/hyprpilot/ai/models.rs.html)) | 383 | 3 | 8 | 4 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/preview.rs`](../code_ref/ai_and_preview/index.html#file-src-preview-rs) ([src](../../../src/hyprpilot/preview.rs.html)) | 303 | 2 | 8 | 3 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/markdown.rs`](../code_ref/ai_and_preview/index.html#file-src-markdown-rs) ([src](../../../src/hyprpilot/markdown.rs.html)) | 773 | 2 | 21 | 4 | [`ai_and_preview`](crate::manual::code_ref::ai_and_preview) |
| [`src/lib.rs`](../code_ref/storage_and_hyprland/index.html#file-src-lib-rs) ([src](../../../src/hyprpilot/lib.rs.html)) | 35 | 4 | 0 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/mod.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-mod-rs) ([src](../../../src/hyprpilot/storage/mod.rs.html)) | 4 | 0 | 0 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/config.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-config-rs) ([src](../../../src/hyprpilot/storage/config.rs.html)) | 685 | 15 | 29 | 3 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/storage/db.rs`](../code_ref/storage_and_hyprland/index.html#file-src-storage-db-rs) ([src](../../../src/hyprpilot/storage/db.rs.html)) | 460 | 3 | 20 | 2 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/hyprland/mod.rs`](../code_ref/storage_and_hyprland/index.html#file-src-hyprland-mod-rs) ([src](../../../src/hyprpilot/hyprland/mod.rs.html)) | 875 | 6 | 43 | 5 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`src/bin/hyprpilot-toggle.rs`](../code_ref/storage_and_hyprland/index.html#file-src-bin-hyprpilot-toggle-rs) ([src](../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html)) | 29 | 0 | 1 | 0 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |
| [`tests/behavior_integration.rs`](../code_ref/storage_and_hyprland/index.html#file-tests-behavior_integration-rs) ([src](../../../src/hyprpilot_tests/behavior_integration.rs.html)) | 314 | 0 | 2 | 5 | [`storage_and_hyprland`](crate::manual::code_ref::storage_and_hyprland) |

## Top Architectural Hub Functions (Most Callers / Callees)

| Symbol | File | Outgoing Calls | Incoming Callers |
| --- | --- | ---: | ---: |
| [`build_main_window_inner`](../code_ref/gui/index.html#fn-src-ui-window-rs-build_main_window_inner-33) | `src/ui/window.rs:33` | 43 | 3 |
| [`TuiClient::handle_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083) | `src/bin/hyprpilot-tui.rs:2083` | 21 | 4 |
| [`handle_daemon_cmd`](../code_ref/daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-873) | `src/daemon.rs:873` | 23 | 1 |
| [`start_prompt_in_daemon`](../code_ref/daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1259) | `src/daemon.rs:1259` | 16 | 1 |
| [`TuiClient::execute_vim_command`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809) | `src/bin/hyprpilot-tui.rs:2809` | 14 | 2 |
| [`TuiClient::handle_modal_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191) | `src/bin/hyprpilot-tui.rs:3191` | 14 | 2 |
| [`TuiClient::render`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594) | `src/bin/hyprpilot-tui.rs:4594` | 12 | 4 |
| [`TuiClient::render_active_modal`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394) | `src/bin/hyprpilot-tui.rs:5394` | 14 | 1 |
| [`run_daemon`](../code_ref/daemon/index.html#fn-src-daemon-rs-run_daemon-630) | `src/daemon.rs:630` | 14 | 1 |
| [`NativeChatPane::refresh_history`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1346) | `src/ui/native_chat.rs:1346` | 8 | 7 |
| [`main`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-7507) | `src/bin/hyprpilot-tui.rs:7507` | 14 | 0 |
| [`render_markdown_lines`](../code_ref/ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47) | `src/markdown.rs:47` | 4 | 10 |
| [`PreviewPane::open_file`](../code_ref/gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-417) | `src/ui/preview.rs:417` | 11 | 3 |
| [`run_gui_self_test`](../code_ref/gui/index.html#fn-src-ui-window-rs-run_gui_self_test-1670) | `src/ui/window.rs:1670` | 13 | 1 |
| [`TuiClient::handle_insert_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289) | `src/bin/hyprpilot-tui.rs:2289` | 11 | 2 |
| [`TuiClient::handle_normal_key`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376) | `src/bin/hyprpilot-tui.rs:2376` | 12 | 1 |
| [`toggle_tui_or_launch`](../code_ref/storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_tui_or_launch-377) | `src/hyprland/mod.rs:377` | 12 | 1 |
| [`NativeChatPane::send_daemon`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-825) | `src/ui/native_chat.rs:825` | 0 | 13 |
| [`NativeChatPane::wire_signals`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-851) | `src/ui/native_chat.rs:851` | 11 | 2 |
| [`NativeChatPane::new_with_sync`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-163) | `src/ui/native_chat.rs:163` | 10 | 2 |
| [`NativeChatPane::append_rendered_message`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2229) | `src/ui/native_chat.rs:2229` | 9 | 3 |
| [`TuiClient::trigger_mouse_action`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450) | `src/bin/hyprpilot-tui.rs:1450` | 8 | 3 |
| [`NativeChatPane::handle_daemon_event`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1929) | `src/ui/native_chat.rs:1929` | 10 | 1 |
| [`PreviewPane::refresh_current_pdf`](../code_ref/gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-576) | `src/ui/preview.rs:576` | 7 | 4 |
| [`regenerate_in_daemon`](../code_ref/daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-1382) | `src/daemon.rs:1382` | 9 | 1 |
| [`main`](../code_ref/gui/index.html#fn-src-main-rs-main-19) | `src/main.rs:19` | 10 | 0 |
| [`AppConfig::load`](../code_ref/storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-424) | `src/storage/config.rs:424` | 4 | 6 |
| [`NativeChatPane::load_conversation`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1676) | `src/ui/native_chat.rs:1676` | 8 | 2 |
| [`NativeChatPane::apply_conversation_view`](../code_ref/gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1864) | `src/ui/native_chat.rs:1864` | 8 | 2 |
| [`truncate_ellipsis`](../code_ref/tui/index.html#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59) | `src/bin/hyprpilot-tui.rs:59` | 1 | 8 |

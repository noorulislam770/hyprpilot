# Code Reference: GTK4 / Libadwaita GUI & Web Portals

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/main.rs`](#file-src-main-rs) ([src](../../../../src/hyprpilot_bin/main.rs.html)) | 118 | 0 | 1 | 0 |
| [`src/ui/mod.rs`](#file-src-ui-mod-rs) ([src](../../../../src/hyprpilot/ui/mod.rs.html)) | 69 | 2 | 4 | 0 |
| [`src/ui/window.rs`](#file-src-ui-window-rs) ([src](../../../../src/hyprpilot/ui/window.rs.html)) | 1730 | 0 | 11 | 0 |
| [`src/ui/native_chat.rs`](#file-src-ui-native_chat-rs) ([src](../../../../src/hyprpilot/ui/native_chat.rs.html)) | 2566 | 5 | 68 | 5 |
| [`src/ui/markdown_gtk.rs`](#file-src-ui-markdown_gtk-rs) ([src](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 882 | 4 | 16 | 1 |
| [`src/ui/preview.rs`](#file-src-ui-preview-rs) ([src](../../../../src/hyprpilot/ui/preview.rs.html)) | 755 | 2 | 18 | 0 |
| [`src/ui/web_portal.rs`](#file-src-ui-web_portal-rs) ([src](../../../../src/hyprpilot/ui/web_portal.rs.html)) | 476 | 2 | 7 | 0 |
| [`src/ui/settings.rs`](#file-src-ui-settings-rs) ([src](../../../../src/hyprpilot/ui/settings.rs.html)) | 1631 | 3 | 12 | 1 |

<a id="file-src-main-rs"></a>

## File: `src/main.rs` (118 lines) — [View Full Source](../../../../src/hyprpilot_bin/main.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-main-rs-main-19"></a>

#### `main` — `private` ([L19–L118](../../../../src/hyprpilot_bin/main.rs.html#19))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`, `load_css`, `run_gui_self_test`, `send_ipc_command`.
- **Calls**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-630), [`load_css`](#fn-src-ui-mod-rs-load_css-29), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682), [`send_ipc_command`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-send_ipc_command-258), [`restore_geometry_when_mapped`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-294), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-424), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-690), [`toggle_or_launch`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_or_launch-354), [`hide_window`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-hide_window-284), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-26)
- **Called by**: *entry point / closure / external*

<a id="file-src-ui-mod-rs"></a>

## File: `src/ui/mod.rs` (69 lines) — [View Full Source](../../../../src/hyprpilot/ui/mod.rs.html)

> GTK4 / Libadwaita desktop GUI visual engine: chat surface, Markdown widgets with inline artifacts, the in-chat preview viewer, bundled icons, and WebKit portals.

### Data Structures, Enums & Constants

- **`const DARK_CSS`** (`private`, [L16–L16](../../../../src/hyprpilot/ui/mod.rs.html#16))
- **`const LIGHT_CSS`** (`private`, [L17–L17](../../../../src/hyprpilot/ui/mod.rs.html#17))

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-mod-rs-apply_theme_mode-19"></a>

#### `apply_theme_mode` — `pub` ([L19–L27](../../../../src/hyprpilot/ui/mod.rs.html#19))

```rust,ignore
pub fn apply_theme_mode(mode: &str)
```

- **What it does**: Executes `apply theme mode`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-169)

<a id="fn-src-ui-mod-rs-load_css-29"></a>

#### `load_css` — `pub` ([L29–L48](../../../../src/hyprpilot/ui/mod.rs.html#29))

```rust,ignore
pub fn load_css()
```

- **What it does**: Loads persisted data for `load css`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-19)

<a id="fn-src-ui-mod-rs-open_uri_external-52"></a>

#### `open_uri_external` — `pub` ([L52–L58](../../../../src/hyprpilot/ui/mod.rs.html#52))

```rust,ignore
pub fn open_uri_external(uri: &str)
```

- **What it does**: Opens `uri` in the user's default handler through GTK (portal-aware, no child process left to reap, works outside Hyprland/xdg-utils setups).
- **Calls**: *none (leaf)*
- **Called by**: [`show_onboarding_dialog`](#fn-src-ui-window-rs-show_onboarding_dialog-1300), [`show_bug_report_dialog`](#fn-src-ui-window-rs-show_bug_report_dialog-1398), [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-755), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-35), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-739)

<a id="fn-src-ui-mod-rs-copy_to_clipboard-60"></a>

#### `copy_to_clipboard` — `pub` ([L60–L69](../../../../src/hyprpilot/ui/mod.rs.html#60))

```rust,ignore
pub fn copy_to_clipboard(text: &str)
```

- **What it does**: Executes `copy to clipboard`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1129), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-499), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-315), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-35)

<a id="file-src-ui-window-rs"></a>

## File: `src/ui/window.rs` (1730 lines) — [View Full Source](../../../../src/hyprpilot/ui/window.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-window-rs-build_main_window-22"></a>

#### `build_main_window` — `pub` ([L22–L24](../../../../src/hyprpilot/ui/window.rs.html#22))

```rust,ignore
pub fn build_main_window(app: &adw::Application) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window`; calls `build_main_window_inner`.
- **Calls**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-window-rs-build_main_window_with_preview-26"></a>

#### `build_main_window_with_preview` — `pub` ([L26–L31](../../../../src/hyprpilot/ui/window.rs.html#26))

```rust,ignore
pub fn build_main_window_with_preview( app: &adw::Application, initial_preview: Option<&str>, ) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window with preview`; calls `build_main_window_inner`.
- **Calls**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-19)

<a id="fn-src-ui-window-rs-build_main_window_inner-33"></a>

#### `build_main_window_inner` — `private` ([L33–L1098](../../../../src/hyprpilot/ui/window.rs.html#33))

```rust,ignore
fn build_main_window_inner( app: &adw::Application, enable_ipc: bool, initial_preview: Option<&str>, ) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window inner`; calls `PreviewPane::set_on_close`, `PreviewPane::open_file`, `WebPortalPane::ensure_active_loaded`, `NativeChatPane::set_on_preview`.
- **Calls**: [`PreviewPane::set_on_close`](#fn-src-ui-preview-rs-previewpane-set_on_close-304), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-417), [`WebPortalPane::ensure_active_loaded`](#fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-272), [`NativeChatPane::set_on_preview`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-853), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-530), [`NativeChatPane::set_on_title_change`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-849), [`NativeChatPane::set_on_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_conversation_opened-859), [`WebPortalPane::set_on_portal_change`](#fn-src-ui-web_portal-rs-webportalpane-set_on_portal_change-261), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-883), [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-870), [`NativeChatPane::set_sidebar_open`](#fn-src-ui-native_chat-rs-nativechatpane-set_sidebar_open-1088), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1075), [`RecencyGroup::label`](#fn-src-ui-native_chat-rs-recencygroup-label-36), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1239), [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-875), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-280), [`NativeChatPane::set_on_open_settings`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_open_settings-1224), [`NativeChatPane::set_on_open_guide`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_open_guide-1228), [`NativeChatPane::open_provider_picker`](#fn-src-ui-native_chat-rs-nativechatpane-open_provider_picker-1097), [`NativeChatPane::open_model_picker`](#fn-src-ui-native_chat-rs-nativechatpane-open_model_picker-1103), [`NativeChatPane::focus_search`](#fn-src-ui-native_chat-rs-nativechatpane-focus_search-1079), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-1376), [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1166), [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1170), [`PreviewPane::prompt_open_file`](#fn-src-ui-preview-rs-previewpane-prompt_open_file-309), [`NativeChatPane::toggle_linux_quick`](#fn-src-ui-native_chat-rs-nativechatpane-toggle_linux_quick-1109), [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1129), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1118), [`NativeChatPane::is_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1114), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-1415), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1385), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-465), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-19), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-166), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-35), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-50), [`quit_app`](#fn-src-ui-window-rs-quit_app-1116), [`show_bug_report_dialog`](#fn-src-ui-window-rs-show_bug_report_dialog-1398), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1121), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-1100), [`toggle_fullscreen`](#fn-src-ui-window-rs-toggle_fullscreen-1191), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66), [`show_onboarding_dialog`](#fn-src-ui-window-rs-show_onboarding_dialog-1300), [`show_shortcuts_dialog`](#fn-src-ui-window-rs-show_shortcuts_dialog-1199)
- **Called by**: [`build_main_window`](#fn-src-ui-window-rs-build_main_window-22), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-26), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682)

<a id="fn-src-ui-window-rs-hide_to_background-1100"></a>

#### `hide_to_background` — `private` ([L1100–L1114](../../../../src/hyprpilot/ui/window.rs.html#1100))

```rust,ignore
fn hide_to_background(win: &adw::ApplicationWindow, app: &adw::Application)
```

- **What it does**: Executes `hide to background`; calls `snapshot_and_save_geometry`.
- **Calls**: [`snapshot_and_save_geometry`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-267)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1121)

<a id="fn-src-ui-window-rs-quit_app-1116"></a>

#### `quit_app` — `private` ([L1116–L1119](../../../../src/hyprpilot/ui/window.rs.html#1116))

```rust,ignore
fn quit_app(app: &adw::Application)
```

- **What it does**: Executes `quit app`; calls `socket_path`.
- **Calls**: [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-280)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1121)

<a id="fn-src-ui-window-rs-start_ipc_server-1121"></a>

#### `start_ipc_server` — `private` ([L1121–L1189](../../../../src/hyprpilot/ui/window.rs.html#1121))

```rust,ignore
fn start_ipc_server( win: adw::ApplicationWindow, app: adw::Application, preview_pane: Rc<PreviewPane>, set_preview_open: Rc<dyn Fn(bool)>, )
```

- **What it does**: Executes `start ipc server`; calls `PreviewPane::open_file`, `socket_path`, `expand_user_path`, `hide_to_background`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-417), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-280), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-1100), [`quit_app`](#fn-src-ui-window-rs-quit_app-1116)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-window-rs-toggle_fullscreen-1191"></a>

#### `toggle_fullscreen` — `private` ([L1191–L1197](../../../../src/hyprpilot/ui/window.rs.html#1191))

```rust,ignore
fn toggle_fullscreen(win: &adw::ApplicationWindow)
```

- **What it does**: Toggles state for `toggle fullscreen`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-window-rs-show_shortcuts_dialog-1199"></a>

#### `show_shortcuts_dialog` — `private` ([L1199–L1298](../../../../src/hyprpilot/ui/window.rs.html#1199))

```rust,ignore
fn show_shortcuts_dialog(parent: &adw::ApplicationWindow)
```

- **What it does**: Executes `show shortcuts dialog`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682)

<a id="fn-src-ui-window-rs-show_onboarding_dialog-1300"></a>

#### `show_onboarding_dialog` — `private` ([L1300–L1396](../../../../src/hyprpilot/ui/window.rs.html#1300))

```rust,ignore
fn show_onboarding_dialog<F: Fn() + 'static>(parent: &adw::ApplicationWindow, open_settings: F)
```

- **What it does**: Executes `show onboarding dialog`; calls `open_uri_external`, `config_path`.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-52), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-298)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-window-rs-show_bug_report_dialog-1398"></a>

#### `show_bug_report_dialog` — `private` ([L1398–L1680](../../../../src/hyprpilot/ui/window.rs.html#1398))

```rust,ignore
fn show_bug_report_dialog(parent: &adw::ApplicationWindow)
```

- **What it does**: Executes `show bug report dialog`; calls `RecencyGroup::label`, `open_uri_external`.
- **Calls**: [`RecencyGroup::label`](#fn-src-ui-native_chat-rs-recencygroup-label-36), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-52)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-window-rs-run_gui_self_test-1682"></a>

#### `run_gui_self_test` — `pub` ([L1682–L1730](../../../../src/hyprpilot/ui/window.rs.html#1682))

```rust,ignore
pub fn run_gui_self_test(app: &adw::Application)
```

- **What it does**: Executes `run gui self test`; calls `PreviewPane::self_test_preview`, `NativeChatPane::self_test_render_and_reset`, `NativeChatPane::toggle_linux_quick`, `NativeChatPane::clear_input`.
- **Calls**: [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-722), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-2460), [`NativeChatPane::toggle_linux_quick`](#fn-src-ui-native_chat-rs-nativechatpane-toggle_linux_quick-1109), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1118), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1239), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-280), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-465), [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-50), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-166), [`show_shortcuts_dialog`](#fn-src-ui-window-rs-show_shortcuts_dialog-1199), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-35), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-19)

<a id="file-src-ui-native_chat-rs"></a>

## File: `src/ui/native_chat.rs` (2566 lines) — [View Full Source](../../../../src/hyprpilot/ui/native_chat.rs.html)

### Data Structures, Enums & Constants

- **`const RECENT_ROW_PREFIX`** (`private`, [L23–L23](../../../../src/hyprpilot/ui/native_chat.rs.html#23))
  - *Purpose*: Widget-name prefix identifying a Recents row; the conversation id follows it.
- **`enum RecencyGroup`** (`private`, [L27–L33](../../../../src/hyprpilot/ui/native_chat.rs.html#27))
  - *Purpose*: Recency groups shown as section headers in the Recents sidebar, newest first.
  - *Variants*: `Today`, `Yesterday`, `Previous7Days`, `Previous30Days`, `Older`
- **`const QUICK_SUGGESTIONS`** (`private`, [L95–L95](../../../../src/hyprpilot/ui/native_chat.rs.html#95))
- **`struct NativeChatPane`** (`pub`, [L103–L112](../../../../src/hyprpilot/ui/native_chat.rs.html#103))
  - *Fields*: `root: gtk4::Box`, `sidebar: gtk4::Box`, `state: Rc<RefCell<ChatState>>`, `config: Rc<RefCell<AppConfig>>`, `on_title_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`, `on_preview: Rc<RefCell<Option<PreviewCallback>>>`, `on_bg_activity: Rc<RefCell<Option<Rc<dyn Fn(usize)>>>>`, `on_conversation_opened: Rc<RefCell<Option<Rc<dyn Fn()>>>>`
- **`struct ChatState`** (`private`, [L114–L159](../../../../src/hyprpilot/ui/native_chat.rs.html#114))
  - *Fields*: `daemon: Option<DaemonHandle>`, `db_search: Option<HistoryDb>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `current_streaming: bool`, `pending_send: bool`, `live_text: String`, `live_label: Option<gtk4::Label>`, `live_render_pending: bool`, `syncing: bool`, `w_badge: gtk4::Label`, `onboarding_card: gtk4::Box`, `on_open_settings: Option<Rc<dyn Fn()>>`, `on_open_guide: Option<Rc<dyn Fn()>>`, `sidebar_open: bool`, `welcome_recent_box: gtk4::Box`, `welcome_recent_flow: gtk4::FlowBox`, `history_list: gtk4::ListBox`, `row_titles: std::collections::HashMap<i64, String>`, `reconnecting: bool`, `search_entry: gtk4::SearchEntry`, `content_stack: gtk4::Stack`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-native_chat-rs-recencygroup-label-36"></a>

#### `RecencyGroup::label` — `private` ([L36–L44](../../../../src/hyprpilot/ui/native_chat.rs.html#36))

```rust,ignore
fn label(self) -> &'static str
```

- **What it does**: Executes `label` on `RecencyGroup`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`show_bug_report_dialog`](#fn-src-ui-window-rs-show_bug_report_dialog-1398), [`TuiClient::execute_vim_command`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809)

<a id="fn-src-ui-native_chat-rs-recency_group-49"></a>

#### `recency_group` — `private` ([L49–L61](../../../../src/hyprpilot/ui/native_chat.rs.html#49))

```rust,ignore
fn recency_group(updated_at: &str, today: chrono::NaiveDate) -> RecencyGroup
```

- **What it does**: Buckets an RFC 3339 timestamp by local calendar day relative to `today`. Unparseable or missing timestamps fall into `RecencyGroup::Older`.
- **Calls**: *none (leaf)*
- **Called by**: [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424), [`[test] recency_groups_follow_local_calendar_days`](#fn-src-ui-native_chat-rs-recency_groups_follow_local_calendar_days-2514), [`[test] missing_or_bad_timestamps_are_grouped_as_older`](#fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-2543)

<a id="fn-src-ui-native_chat-rs-short_timestamp-64"></a>

#### `short_timestamp` — `private` ([L64–L74](../../../../src/hyprpilot/ui/native_chat.rs.html#64))

```rust,ignore
fn short_timestamp(updated_at: &str, today: chrono::NaiveDate) -> Option<String>
```

- **What it does**: Short human label for a timestamp, used in row tooltips ("14:05", "Mon", "28 Nov").
- **Calls**: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424), [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-1674), [`[test] missing_or_bad_timestamps_are_grouped_as_older`](#fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-2543), [`[test] short_timestamps_use_time_today_and_dates_later`](#fn-src-ui-native_chat-rs-short_timestamps_use_time_today_and_dates_later-2551)

<a id="fn-src-ui-native_chat-rs-greeting_for_hour-77"></a>

#### `greeting_for_hour` — `private` ([L77–L84](../../../../src/hyprpilot/ui/native_chat.rs.html#77))

```rust,ignore
fn greeting_for_hour(hour: u32) -> &'static str
```

- **What it does**: Time-of-day greeting shown on the new-chat page.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-166)

<a id="fn-src-ui-native_chat-rs-thread_column_width-89"></a>

#### `thread_column_width` — `private` ([L89–L93](../../../../src/hyprpilot/ui/native_chat.rs.html#89))

```rust,ignore
fn thread_column_width(available: i32) -> i32
```

- **What it does**: Width of the conversation column for a chat viewport of `available` px: about 84% of the space, never narrower than a comfortable reading width and capped so lines stay readable on ultra-wide windows.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-166), [`[test] thread_column_scales_with_window_within_readable_bounds`](#fn-src-ui-native_chat-rs-thread_column_scales_with_window_within_readable_bounds-2534)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new-162"></a>

#### `NativeChatPane::new` — `pub` ([L162–L164](../../../../src/hyprpilot/ui/native_chat.rs.html#162))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>) -> Self
```

- **What it does**: Constructs a new instance `new` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-166"></a>

#### `NativeChatPane::new_with_sync` — `pub` ([L166–L736](../../../../src/hyprpilot/ui/native_chat.rs.html#166))

```rust,ignore
pub fn new_with_sync( config: Rc<RefCell<AppConfig>>, _runtime: Rc<Runtime>, enable_daemon: bool, ) -> Self
```

- **What it does**: Constructs a new instance `new with sync` on `NativeChatPane`; calls `AuthMode::requires_token`, `HistoryDb::list_conversations`, `NativeChatPane::load_conversation`, `NativeChatPane::set_branch_target`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-237), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1754), [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2426), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1239), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-761), [`greeting_for_hour`](#fn-src-ui-native_chat-rs-greeting_for_hour-77), [`thread_column_width`](#fn-src-ui-native_chat-rs-thread_column_width-89), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682)

<a id="fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-738"></a>

#### `NativeChatPane::attach_daemon_receiver` — `private` ([L738–L756](../../../../src/hyprpilot/ui/native_chat.rs.html#738))

```rust,ignore
fn attach_daemon_receiver( &self, mut rx: tokio::sync::mpsc::UnboundedReceiver<DaemonEvent>, )
```

- **What it does**: Executes `attach daemon receiver` on `NativeChatPane`; calls `NativeChatPane::handle_daemon_event`, `NativeChatPane::connect_daemon_in_background`.
- **Calls**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-761)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-761)

<a id="fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-761"></a>

#### `NativeChatPane::connect_daemon_in_background` — `private` ([L761–L836](../../../../src/hyprpilot/ui/native_chat.rs.html#761))

```rust,ignore
fn connect_daemon_in_background(&self, initial: bool)
```

- **What it does**: Connects (or reconnects) to `hyprpilotd` on a worker thread with exponential backoff. `initial` is the first connection at startup: it tries immediately and shows a neutral "Connecting" status instead of the disconnect warning.
- **Calls**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-738), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1636)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-166), [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-738), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1754)

<a id="fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-840"></a>

#### `NativeChatPane::update_config_offline` — `private` ([L840–L847](../../../../src/hyprpilot/ui/native_chat.rs.html#840))

```rust,ignore
fn update_config_offline(&self, change: impl FnOnce(&mut AppConfig))
```

- **What it does**: Without a daemon the GUI writes `config.toml` itself: reload first so the change lands on the latest on-disk state rather than this window's possibly stale copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-424)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-849"></a>

#### `NativeChatPane::set_on_title_change` — `pub` ([L849–L851](../../../../src/hyprpilot/ui/native_chat.rs.html#849))

```rust,ignore
pub fn set_on_title_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on title change` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-853"></a>

#### `NativeChatPane::set_on_preview` — `pub` ([L853–L855](../../../../src/hyprpilot/ui/native_chat.rs.html#853))

```rust,ignore
pub fn set_on_preview<F: Fn(PreviewKind, String, String) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on preview` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_conversation_opened-859"></a>

#### `NativeChatPane::set_on_conversation_opened` — `pub` ([L859–L861](../../../../src/hyprpilot/ui/native_chat.rs.html#859))

```rust,ignore
pub fn set_on_conversation_opened<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Called whenever the user opens a chat (from Recents or New chat), so the window can bring the Chat view to the front and close an overlaid sidebar.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-863"></a>

#### `NativeChatPane::emit_conversation_opened` — `private` ([L863–L868](../../../../src/hyprpilot/ui/native_chat.rs.html#863))

```rust,ignore
fn emit_conversation_opened(&self)
```

- **What it does**: Executes `emit conversation opened` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1385), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1754)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-870"></a>

#### `NativeChatPane::set_on_bg_activity` — `pub` ([L870–L873](../../../../src/hyprpilot/ui/native_chat.rs.html#870))

```rust,ignore
pub fn set_on_bg_activity<F: Fn(usize) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on bg activity` on `NativeChatPane`; calls `NativeChatPane::emit_bg_activity`.
- **Calls**: [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-893)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-875"></a>

#### `NativeChatPane::notify_config_reloaded` — `pub` ([L875–L877](../../../../src/hyprpilot/ui/native_chat.rs.html#875))

```rust,ignore
pub fn notify_config_reloaded(&self)
```

- **What it does**: Executes `notify config reloaded` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-879"></a>

#### `NativeChatPane::send_daemon_cmd` — `pub` ([L879–L881](../../../../src/hyprpilot/ui/native_chat.rs.html#879))

```rust,ignore
pub fn send_daemon_cmd(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon cmd` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-883"></a>

#### `NativeChatPane::select_active_portal` — `pub` ([L883–L885](../../../../src/hyprpilot/ui/native_chat.rs.html#883))

```rust,ignore
pub fn select_active_portal(&self, id: &str)
```

- **What it does**: Executes `select active portal` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887"></a>

#### `NativeChatPane::send_daemon` — `private` ([L887–L891](../../../../src/hyprpilot/ui/native_chat.rs.html#887))

```rust,ignore
fn send_daemon(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-875), [`NativeChatPane::send_daemon_cmd`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-879), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-883), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-1376), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1385), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-1415), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1754), [`NativeChatPane::rename_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-1802), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-1837), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1886), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-1926)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-893"></a>

#### `NativeChatPane::emit_bg_activity` — `private` ([L893–L904](../../../../src/hyprpilot/ui/native_chat.rs.html#893))

```rust,ignore
fn emit_bg_activity(&self)
```

- **What it does**: Executes `emit bg activity` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-870), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_title-906"></a>

#### `NativeChatPane::emit_title` — `private` ([L906–L910](../../../../src/hyprpilot/ui/native_chat.rs.html#906))

```rust,ignore
fn emit_title(&self, title: &str)
```

- **What it does**: Executes `emit title` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1385), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1754), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1942), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007)

<a id="fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913"></a>

#### `NativeChatPane::wire_signals` — `private` ([L913–L1073](../../../../src/hyprpilot/ui/native_chat.rs.html#913))

```rust,ignore
fn wire_signals( &self, new_chat_btn: gtk4::Button, search_entry: gtk4::SearchEntry, send_btn: gtk4::Button, stop_btn: gtk4::Button, composer: gtk4::TextView, placeholder_lbl: gtk4::Label, linux_btn: gtk4::ToggleButton, provider_dropdown: gtk4::DropDown, model_dropdown: gtk4::DropDown, chip_buttons: Vec<(gtk4::Button, &'static str)>, )
```

- **What it does**: Executes `wire signals` on `NativeChatPane`; calls `NativeChatPane::new_chat`, `NativeChatPane::refresh_history`, `NativeChatPane::send_daemon`, `NativeChatPane::update_config_offline`.
- **Calls**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1385), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887), [`NativeChatPane::update_config_offline`](#fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-840), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-1859), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-1415), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1886), [`NativeChatPane::recall_prompt_history`](#fn-src-ui-native_chat-rs-nativechatpane-recall_prompt_history-1190), [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1129), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1118), [`NativeChatPane::is_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1114)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-166), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-50)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_input-1075"></a>

#### `NativeChatPane::focus_input` — `pub` ([L1075–L1077](../../../../src/hyprpilot/ui/native_chat.rs.html#1075))

```rust,ignore
pub fn focus_input(&self)
```

- **What it does**: Executes `focus input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1385), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1754)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_search-1079"></a>

#### `NativeChatPane::focus_search` — `pub` ([L1079–L1086](../../../../src/hyprpilot/ui/native_chat.rs.html#1079))

```rust,ignore
pub fn focus_search(&self)
```

- **What it does**: Executes `focus search` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_sidebar_open-1088"></a>

#### `NativeChatPane::set_sidebar_open` — `pub` ([L1088–L1095](../../../../src/hyprpilot/ui/native_chat.rs.html#1088))

```rust,ignore
pub fn set_sidebar_open(&self, open: bool)
```

- **What it does**: Executes `set sidebar open` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-open_provider_picker-1097"></a>

#### `NativeChatPane::open_provider_picker` — `pub` ([L1097–L1101](../../../../src/hyprpilot/ui/native_chat.rs.html#1097))

```rust,ignore
pub fn open_provider_picker(&self)
```

- **What it does**: Opens modal/resource for `open provider picker` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-open_model_picker-1103"></a>

#### `NativeChatPane::open_model_picker` — `pub` ([L1103–L1107](../../../../src/hyprpilot/ui/native_chat.rs.html#1103))

```rust,ignore
pub fn open_model_picker(&self)
```

- **What it does**: Opens modal/resource for `open model picker` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-toggle_linux_quick-1109"></a>

#### `NativeChatPane::toggle_linux_quick` — `pub` ([L1109–L1112](../../../../src/hyprpilot/ui/native_chat.rs.html#1109))

```rust,ignore
pub fn toggle_linux_quick(&self)
```

- **What it does**: Toggles state for `toggle linux quick` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682)

<a id="fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1114"></a>

#### `NativeChatPane::is_streaming` — `pub` ([L1114–L1116](../../../../src/hyprpilot/ui/native_chat.rs.html#1114))

```rust,ignore
pub fn is_streaming(&self) -> bool
```

- **What it does**: Executes `is streaming` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913)

<a id="fn-src-ui-native_chat-rs-nativechatpane-clear_input-1118"></a>

#### `NativeChatPane::clear_input` — `pub` ([L1118–L1127](../../../../src/hyprpilot/ui/native_chat.rs.html#1118))

```rust,ignore
pub fn clear_input(&self)
```

- **What it does**: Executes `clear input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913)

<a id="fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1129"></a>

#### `NativeChatPane::copy_last_reply` — `pub` ([L1129–L1164](../../../../src/hyprpilot/ui/native_chat.rs.html#1129))

```rust,ignore
pub fn copy_last_reply(&self)
```

- **What it does**: Executes `copy last reply` on `NativeChatPane`; calls `copy_to_clipboard`.
- **Calls**: [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-60)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1166"></a>

#### `NativeChatPane::regenerate_last_reply` — `pub` ([L1166–L1168](../../../../src/hyprpilot/ui/native_chat.rs.html#1166))

```rust,ignore
pub fn regenerate_last_reply(&self)
```

- **What it does**: Executes `regenerate last reply` on `NativeChatPane`; calls `NativeChatPane::regenerate_last`.
- **Calls**: [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-1926)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-2275)

<a id="fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1170"></a>

#### `NativeChatPane::edit_last_prompt` — `pub` ([L1170–L1188](../../../../src/hyprpilot/ui/native_chat.rs.html#1170))

```rust,ignore
pub fn edit_last_prompt(&self)
```

- **What it does**: Executes `edit last prompt` on `NativeChatPane`; calls `NativeChatPane::set_branch_target`, `NativeChatPane::load_into_composer`.
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2426), [`NativeChatPane::load_into_composer`](#fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-2432)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-recall_prompt_history-1190"></a>

#### `NativeChatPane::recall_prompt_history` — `private` ([L1190–L1222](../../../../src/hyprpilot/ui/native_chat.rs.html#1190))

```rust,ignore
fn recall_prompt_history(&self, delta: isize) -> bool
```

- **What it does**: Executes `recall prompt history` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_open_settings-1224"></a>

#### `NativeChatPane::set_on_open_settings` — `pub` ([L1224–L1226](../../../../src/hyprpilot/ui/native_chat.rs.html#1224))

```rust,ignore
pub fn set_on_open_settings<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on open settings` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_open_guide-1228"></a>

#### `NativeChatPane::set_on_open_guide` — `pub` ([L1228–L1230](../../../../src/hyprpilot/ui/native_chat.rs.html#1228))

```rust,ignore
pub fn set_on_open_guide<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on open guide` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-1232"></a>

#### `NativeChatPane::refresh_onboarding_cta` — `pub` ([L1232–L1237](../../../../src/hyprpilot/ui/native_chat.rs.html#1232))

```rust,ignore
pub fn refresh_onboarding_cta(&self)
```

- **What it does**: Rebuilds/refreshes `refresh onboarding cta` on `NativeChatPane`; calls `AuthMode::requires_token`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1239)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1239"></a>

#### `NativeChatPane::sync_providers_from_config` — `pub` ([L1239–L1267](../../../../src/hyprpilot/ui/native_chat.rs.html#1239))

```rust,ignore
pub fn sync_providers_from_config(&self)
```

- **What it does**: Synchronizes state for `sync providers from config` on `NativeChatPane`; calls `NativeChatPane::refresh_onboarding_cta`, `NativeChatPane::sync_models_from_active_provider`.
- **Calls**: [`NativeChatPane::refresh_onboarding_cta`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-1232), [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-1269)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-166), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-2460)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-1269"></a>

#### `NativeChatPane::sync_models_from_active_provider` — `private` ([L1269–L1285](../../../../src/hyprpilot/ui/native_chat.rs.html#1269))

```rust,ignore
fn sync_models_from_active_provider(&self)
```

- **What it does**: Synchronizes state for `sync models from active provider` on `NativeChatPane`; calls `AppConfig::active_provider`, `NativeChatPane::apply_model_list`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-483), [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-1287)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1239)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-1287"></a>

#### `NativeChatPane::apply_model_list` — `private` ([L1287–L1309](../../../../src/hyprpilot/ui/native_chat.rs.html#1287))

```rust,ignore
fn apply_model_list(&self, models: Vec<String>, active_model: &str)
```

- **What it does**: Executes `apply model list` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-1269), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1311)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1311"></a>

#### `NativeChatPane::apply_global_state` — `private` ([L1311–L1374](../../../../src/hyprpilot/ui/native_chat.rs.html#1311))

```rust,ignore
fn apply_global_state(&self, gs: GlobalState)
```

- **What it does**: Executes `apply global state` on `NativeChatPane`; calls `NativeChatPane::apply_model_list`, `NativeChatPane::refresh_history`, `settings_dialog_open`, `AppConfig::load`.
- **Calls**: [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-1287), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424), [`settings_dialog_open`](#fn-src-ui-settings-rs-settings_dialog_open-38), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-424)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007)

<a id="fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-1376"></a>

#### `NativeChatPane::fetch_models_for_active` — `pub` ([L1376–L1383](../../../../src/hyprpilot/ui/native_chat.rs.html#1376))

```rust,ignore
pub fn fetch_models_for_active(&self)
```

- **What it does**: Asynchronously fetches `fetch models for active` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_chat-1385"></a>

#### `NativeChatPane::new_chat` — `pub` ([L1385–L1413](../../../../src/hyprpilot/ui/native_chat.rs.html#1385))

```rust,ignore
pub fn new_chat(&self)
```

- **What it does**: Constructs a new instance `new chat` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::emit_conversation_opened`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-906), [`NativeChatPane::emit_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-863), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1075), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-2494)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-2460)

<a id="fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-1415"></a>

#### `NativeChatPane::stop_streaming` — `pub` ([L1415–L1422](../../../../src/hyprpilot/ui/native_chat.rs.html#1415))

```rust,ignore
pub fn stop_streaming(&self)
```

- **What it does**: Executes `stop streaming` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424"></a>

#### `NativeChatPane::refresh_history` — `private` ([L1424–L1672](../../../../src/hyprpilot/ui/native_chat.rs.html#1424))

```rust,ignore
fn refresh_history(&self)
```

- **What it does**: Rebuilds/refreshes `refresh history` on `NativeChatPane`; calls `NativeChatPane::refresh_welcome_recents`, `HistoryDb::list_conversations`, `NativeChatPane::emit_bg_activity`, `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-1674), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-237), [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-893), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887), [`NativeChatPane::rename_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-1802), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-1837), [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-166), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1311), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1385), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1754), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1942), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-1674"></a>

#### `NativeChatPane::refresh_welcome_recents` — `private` ([L1674–L1752](../../../../src/hyprpilot/ui/native_chat.rs.html#1674))

```rust,ignore
fn refresh_welcome_recents( &self, container: &gtk4::Box, flow: &gtk4::FlowBox, history: &[WireConversation], active_streams: &[ActiveStreamSummary], today: chrono::NaiveDate, )
```

- **What it does**: Rebuilds/refreshes `refresh welcome recents` on `NativeChatPane`; calls `NativeChatPane::load_conversation`, `short_timestamp`.
- **Calls**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1754), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1754"></a>

#### `NativeChatPane::load_conversation` — `private` ([L1754–L1779](../../../../src/hyprpilot/ui/native_chat.rs.html#1754))

```rust,ignore
fn load_conversation(&self, id: i64, title: &str)
```

- **What it does**: Loads persisted data for `load conversation` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::emit_conversation_opened`, `NativeChatPane::send_daemon`, `NativeChatPane::conversation_view_from_local_db`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-906), [`NativeChatPane::emit_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-863), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887), [`NativeChatPane::conversation_view_from_local_db`](#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-1782), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1942), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-761), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1075)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-166), [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-1674)

<a id="fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-1782"></a>

#### `NativeChatPane::conversation_view_from_local_db` — `private` ([L1782–L1800](../../../../src/hyprpilot/ui/native_chat.rs.html#1782))

```rust,ignore
fn conversation_view_from_local_db(&self, id: i64, title: &str) -> Option<ConversationView>
```

- **What it does**: Builds a read-only conversation view from the local history database.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-269), [`wire_messages_from_db`](../daemon/index.html#fn-src-daemon-rs-wire_messages_from_db-77)
- **Called by**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1754)

<a id="fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-1802"></a>

#### `NativeChatPane::rename_conversation` — `private` ([L1802–L1835](../../../../src/hyprpilot/ui/native_chat.rs.html#1802))

```rust,ignore
fn rename_conversation(&self, id: i64, current_title: &str)
```

- **What it does**: Executes `rename conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424)

<a id="fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-1837"></a>

#### `NativeChatPane::delete_conversation` — `private` ([L1837–L1857](../../../../src/hyprpilot/ui/native_chat.rs.html#1837))

```rust,ignore
fn delete_conversation(&self, id: i64, title: &str)
```

- **What it does**: Deletes persisted record for `delete conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-1859"></a>

#### `NativeChatPane::send_current_prompt` — `private` ([L1859–L1884](../../../../src/hyprpilot/ui/native_chat.rs.html#1859))

```rust,ignore
fn send_current_prompt(&self)
```

- **What it does**: Serializes and transmits `send current prompt` on `NativeChatPane`; calls `NativeChatPane::send_prompt_text`.
- **Calls**: [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1886)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1886"></a>

#### `NativeChatPane::send_prompt_text` — `private` ([L1886–L1924](../../../../src/hyprpilot/ui/native_chat.rs.html#1886))

```rust,ignore
fn send_prompt_text(&self, text: &str)
```

- **What it does**: Serializes and transmits `send prompt text` on `NativeChatPane`; calls `NativeChatPane::set_branch_target`, `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2426), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-1859)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-1926"></a>

#### `NativeChatPane::regenerate_last` — `private` ([L1926–L1939](../../../../src/hyprpilot/ui/native_chat.rs.html#1926))

```rust,ignore
fn regenerate_last(&self)
```

- **What it does**: Executes `regenerate last` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-887)
- **Called by**: [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1166), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1942"></a>

#### `NativeChatPane::apply_conversation_view` — `private` ([L1942–L2005](../../../../src/hyprpilot/ui/native_chat.rs.html#1942))

```rust,ignore
fn apply_conversation_view(&self, cv: ConversationView)
```

- **What it does**: Replaces the visible thread with `cv` (daemon sync or local-DB fallback).
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2426), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-906), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-2192), [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-2242), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-2440), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-2494)
- **Called by**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1754), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007)

<a id="fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007"></a>

#### `NativeChatPane::handle_daemon_event` — `private` ([L2007–L2169](../../../../src/hyprpilot/ui/native_chat.rs.html#2007))

```rust,ignore
fn handle_daemon_event(&self, ev: DaemonEvent)
```

- **What it does**: Dispatches and processes `handle daemon event` on `NativeChatPane`; calls `NativeChatPane::apply_global_state`, `NativeChatPane::apply_conversation_view`, `NativeChatPane::emit_title`, `NativeChatPane::append_rendered_message`.
- **Calls**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1311), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1942), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-906), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-2192), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-2440), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1424), [`NativeChatPane::schedule_live_render`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-2226), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-2275), [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-2448)
- **Called by**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-738)

<a id="fn-src-ui-native_chat-rs-nativechatpane-assistant_header-2172"></a>

#### `NativeChatPane::assistant_header` — `private` ([L2172–L2190](../../../../src/hyprpilot/ui/native_chat.rs.html#2172))

```rust,ignore
fn assistant_header(model: Option<&str>) -> gtk4::Box
```

- **What it does**: Avatar + name + model chip row shown above every assistant reply.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-2192"></a>

#### `NativeChatPane::append_streaming_placeholder` — `private` ([L2192–L2223](../../../../src/hyprpilot/ui/native_chat.rs.html#2192))

```rust,ignore
fn append_streaming_placeholder(&self, _provider_name: &str, model: &str) -> gtk4::Label
```

- **What it does**: Appends rendered widget/element for `append streaming placeholder` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1942), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007)

<a id="fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-2226"></a>

#### `NativeChatPane::schedule_live_render` — `private` ([L2226–L2240](../../../../src/hyprpilot/ui/native_chat.rs.html#2226))

```rust,ignore
fn schedule_live_render(&self)
```

- **What it does**: Schedules a throttled live Markdown render of the streaming reply.
- **Calls**: [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-2242)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007)

<a id="fn-src-ui-native_chat-rs-nativechatpane-render_live_now-2242"></a>

#### `NativeChatPane::render_live_now` — `private` ([L2242–L2273](../../../../src/hyprpilot/ui/native_chat.rs.html#2242))

```rust,ignore
fn render_live_now(&self)
```

- **What it does**: Renders `render live now` on `NativeChatPane`; calls `NativeChatPane::scroll_to_bottom_if_following`, `render_markdown_widgets_with_preview`.
- **Calls**: [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-2448), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1942), [`NativeChatPane::schedule_live_render`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-2226)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-2275"></a>

#### `NativeChatPane::append_error_bubble` — `private` ([L2275–L2305](../../../../src/hyprpilot/ui/native_chat.rs.html#2275))

```rust,ignore
fn append_error_bubble(&self, msg: &str)
```

- **What it does**: Appends rendered widget/element for `append error bubble` on `NativeChatPane`; calls `NativeChatPane::regenerate_last_reply`.
- **Calls**: [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1166)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307"></a>

#### `NativeChatPane::append_rendered_message` — `private` ([L2307–L2399](../../../../src/hyprpilot/ui/native_chat.rs.html#2307))

```rust,ignore
fn append_rendered_message( &self, role: &str, content: &str, model_badge: Option<&str>, stats: Option<&ResponseStats>, is_latest_reply: bool, msg_index: Option<usize>, )
```

- **What it does**: Appends rendered widget/element for `append rendered message` on `NativeChatPane`; calls `NativeChatPane::append_error_bubble`, `NativeChatPane::set_branch_target`, `NativeChatPane::load_into_composer`, `NativeChatPane::demote_previous_latest_reply`.
- **Calls**: [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-2275), [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2426), [`NativeChatPane::load_into_composer`](#fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-2432), [`NativeChatPane::demote_previous_latest_reply`](#fn-src-ui-native_chat-rs-nativechatpane-demote_previous_latest_reply-2402), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-1926), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-499), [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-488), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1942), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-2460)

<a id="fn-src-ui-native_chat-rs-nativechatpane-demote_previous_latest_reply-2402"></a>

#### `NativeChatPane::demote_previous_latest_reply` — `private` ([L2402–L2422](../../../../src/hyprpilot/ui/native_chat.rs.html#2402))

```rust,ignore
fn demote_previous_latest_reply(&self)
```

- **What it does**: Only the newest reply keeps its Regenerate button and always-visible action bar.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2426"></a>

#### `NativeChatPane::set_branch_target` — `private` ([L2426–L2430](../../../../src/hyprpilot/ui/native_chat.rs.html#2426))

```rust,ignore
fn set_branch_target(&self, target: Option<(i64, usize)>)
```

- **What it does**: Puts an earlier prompt back into the composer so it can be edited and re-sent. Arms (or clears) "edit earlier message" mode and its banner above the composer.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-166), [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1170), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1886), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1942), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-2432"></a>

#### `NativeChatPane::load_into_composer` — `private` ([L2432–L2438](../../../../src/hyprpilot/ui/native_chat.rs.html#2432))

```rust,ignore
fn load_into_composer(&self, text: &str)
```

- **What it does**: Loads persisted data for `load into composer` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1170), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-2440"></a>

#### `NativeChatPane::scroll_to_bottom` — `pub` ([L2440–L2446](../../../../src/hyprpilot/ui/native_chat.rs.html#2440))

```rust,ignore
pub fn scroll_to_bottom(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1942), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-2448"></a>

#### `NativeChatPane::scroll_to_bottom_if_following` — `pub` ([L2448–L2458](../../../../src/hyprpilot/ui/native_chat.rs.html#2448))

```rust,ignore
pub fn scroll_to_bottom_if_following(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom if following` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2007), [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-2242)

<a id="fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-2460"></a>

#### `NativeChatPane::self_test_render_and_reset` — `pub` ([L2460–L2491](../../../../src/hyprpilot/ui/native_chat.rs.html#2460))

```rust,ignore
pub fn self_test_render_and_reset(&self)
```

- **What it does**: Executes `self test render and reset` on `NativeChatPane`; calls `NativeChatPane::append_rendered_message`, `NativeChatPane::sync_providers_from_config`, `NativeChatPane::new_chat`.
- **Calls**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1239), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1385)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682)

<a id="fn-src-ui-native_chat-rs-clear_box-2494"></a>

#### `clear_box` — `private` ([L2494–L2498](../../../../src/hyprpilot/ui/native_chat.rs.html#2494))

```rust,ignore
fn clear_box(container: &gtk4::Box)
```

- **What it does**: Executes `clear box`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1385), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1942)

### Unit / Integration Tests

<a id="fn-src-ui-native_chat-rs-rfc3339_local-2505"></a>
- **`rfc3339_local`** ([L2505–L2511](../../../../src/hyprpilot/ui/native_chat.rs.html#2505)) — Automated test verifying: rfc3339 local. Exercises: *self-contained*
<a id="fn-src-ui-native_chat-rs-recency_groups_follow_local_calendar_days-2514"></a>
- **`recency_groups_follow_local_calendar_days`** ([L2514–L2531](../../../../src/hyprpilot/ui/native_chat.rs.html#2514)) — Automated test verifying: recency groups follow local calendar days. Exercises: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49)
<a id="fn-src-ui-native_chat-rs-thread_column_scales_with_window_within_readable_bounds-2534"></a>
- **`thread_column_scales_with_window_within_readable_bounds`** ([L2534–L2540](../../../../src/hyprpilot/ui/native_chat.rs.html#2534)) — Automated test verifying: thread column scales with window within readable bounds. Exercises: [`thread_column_width`](#fn-src-ui-native_chat-rs-thread_column_width-89)
<a id="fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-2543"></a>
- **`missing_or_bad_timestamps_are_grouped_as_older`** ([L2543–L2548](../../../../src/hyprpilot/ui/native_chat.rs.html#2543)) — Automated test verifying: missing or bad timestamps are grouped as older. Exercises: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
<a id="fn-src-ui-native_chat-rs-short_timestamps_use_time_today_and_dates_later-2551"></a>
- **`short_timestamps_use_time_today_and_dates_later`** ([L2551–L2565](../../../../src/hyprpilot/ui/native_chat.rs.html#2551)) — Automated test verifying: short timestamps use time today and dates later. Exercises: [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)

<a id="file-src-ui-markdown_gtk-rs"></a>

## File: `src/ui/markdown_gtk.rs` (882 lines) — [View Full Source](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)

### Data Structures, Enums & Constants

- **`const INLINE_PREVIEW_HEIGHT`** (`private`, [L10–L10](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#10))
  - *Purpose*: Fixed height of a live inline artifact preview (HTML / SVG / Markdown) inside a message.
- **`type PreviewCallback`** (`pub`, [L12–L12](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#12))
- **`enum MdBlock`** (`pub`, [L15–L23](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#15))
  - *Variants*: `Heading`, `Paragraph`, `ListItem`, `Blockquote`, `Code`, `Table`, `Rule`
- **`enum ListState`** (`private`, [L25–L28](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#25))
  - *Variants*: `Unordered`, `Ordered`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-30"></a>

#### `parse_markdown_blocks` — `pub` ([L30–L376](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#30))

```rust,ignore
pub fn parse_markdown_blocks(input: &str) -> Vec<MdBlock>
```

- **What it does**: Parses input into structured types for `parse markdown blocks`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389), [`[test] parses_headings_lists_code_quotes_tables_and_escapes_xml`](#fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-871), [`[test] chat_history_regenerate_and_markdown_pipeline`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-225)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets-378"></a>

#### `render_markdown_widgets` — `pub` ([L378–L380](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#378))

```rust,ignore
pub fn render_markdown_widgets(container: &gtk4::Box, content: &str)
```

- **What it does**: Renders `render markdown widgets`; calls `render_markdown_widgets_with_preview`.
- **Calls**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)
- **Called by**: [`build_inline_preview`](#fn-src-ui-markdown_gtk-rs-build_inline_preview-714), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-643)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389"></a>

#### `render_markdown_widgets_with_preview` — `pub` ([L389–L476](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#389))

```rust,ignore
pub fn render_markdown_widgets_with_preview( container: &gtk4::Box, content: &str, on_expand: Option<PreviewCallback>, live_artifacts: bool, )
```

- **What it does**: Renders Markdown into GTK widgets. With `on_expand`, fenced `html`, `svg` and `markdown` blocks become inline **artifact cards** with Preview / Code tabs and an Expand button that opens the full preview viewer. `live_artifacts` makes those cards open on the Preview tab immediately (used for the newest reply); older replies start on the Code tab so long histories do not spawn a web view per artifact until the user asks for one.
- **Calls**: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-30), [`preview_kind_for_lang`](#fn-src-ui-markdown_gtk-rs-preview_kind_for_lang-478), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-603), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-536), [`build_table_card`](#fn-src-ui-markdown_gtk-rs-build_table_card-826)
- **Called by**: [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-2242), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-378)

<a id="fn-src-ui-markdown_gtk-rs-preview_kind_for_lang-478"></a>

#### `preview_kind_for_lang` — `private` ([L478–L485](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#478))

```rust,ignore
fn preview_kind_for_lang(lang: &str) -> Option<PreviewKind>
```

- **What it does**: Executes `preview kind for lang`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)

<a id="fn-src-ui-markdown_gtk-rs-icon_action_button-488"></a>

#### `icon_action_button` — `pub` ([L488–L496](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#488))

```rust,ignore
pub fn icon_action_button(icon: &str, tooltip: &str) -> gtk4::Button
```

- **What it does**: Small flat icon button with a tooltip, used in message and code-card toolbars.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-499), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-603)

<a id="fn-src-ui-markdown_gtk-rs-copy_button-499"></a>

#### `copy_button` — `pub` ([L499–L521](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#499))

```rust,ignore
pub fn copy_button(text: &str, tooltip: &str, with_label: bool) -> gtk4::Button
```

- **What it does**: Copy button that shows a check mark for a moment after copying `text`.
- **Calls**: [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-488), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-60)
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2307), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-536), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-603)

<a id="fn-src-ui-markdown_gtk-rs-code_scroller-523"></a>

#### `code_scroller` — `private` ([L523–L534](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#523))

```rust,ignore
fn code_scroller(code: &str) -> gtk4::ScrolledWindow
```

- **What it does**: Executes `code scroller`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-536), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-603)

<a id="fn-src-ui-markdown_gtk-rs-build_code_card-536"></a>

#### `build_code_card` — `private` ([L536–L552](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#536))

```rust,ignore
fn build_code_card(lang: &str, code: &str) -> gtk4::Box
```

- **What it does**: Constructs and wires `build code card`; calls `copy_button`, `code_scroller`.
- **Calls**: [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-499), [`code_scroller`](#fn-src-ui-markdown_gtk-rs-code_scroller-523)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)

<a id="fn-src-ui-markdown_gtk-rs-artifact_title-554"></a>

#### `artifact_title` — `private` ([L554–L563](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#554))

```rust,ignore
fn artifact_title(kind: PreviewKind) -> (&'static str, &'static str)
```

- **What it does**: Executes `artifact title`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_artifact_title`](#fn-src-ui-markdown_gtk-rs-extract_artifact_title-565), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-603)

<a id="fn-src-ui-markdown_gtk-rs-extract_artifact_title-565"></a>

#### `extract_artifact_title` — `private` ([L565–L599](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#565))

```rust,ignore
fn extract_artifact_title(kind: PreviewKind, code: &str) -> String
```

- **What it does**: Extracts structured items from `extract artifact title`; calls `artifact_title`.
- **Calls**: [`artifact_title`](#fn-src-ui-markdown_gtk-rs-artifact_title-554)
- **Called by**: [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-603)

<a id="fn-src-ui-markdown_gtk-rs-build_artifact_card-603"></a>

#### `build_artifact_card` — `private` ([L603–L711](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#603))

```rust,ignore
fn build_artifact_card( kind: PreviewKind, lang: &str, code: &str, on_expand: PreviewCallback, live: bool, ) -> gtk4::Box
```

- **What it does**: Claude-style inline artifact: a live preview of HTML / SVG / Markdown inside the message, with Preview / Code tabs, Copy, and Expand (opens the full in-window preview viewer).
- **Calls**: [`artifact_title`](#fn-src-ui-markdown_gtk-rs-artifact_title-554), [`extract_artifact_title`](#fn-src-ui-markdown_gtk-rs-extract_artifact_title-565), [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-488), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-499), [`code_scroller`](#fn-src-ui-markdown_gtk-rs-code_scroller-523), [`build_inline_preview`](#fn-src-ui-markdown_gtk-rs-build_inline_preview-714)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)

<a id="fn-src-ui-markdown_gtk-rs-build_inline_preview-714"></a>

#### `build_inline_preview` — `private` ([L714–L747](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#714))

```rust,ignore
fn build_inline_preview(kind: PreviewKind, code: &str) -> gtk4::Widget
```

- **What it does**: Builds the live preview body of an artifact card.
- **Calls**: [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-188), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-378)
- **Called by**: [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-603)

<a id="fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-755"></a>

#### `sandboxed_preview_webview` — `pub` ([L755–L801](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#755))

```rust,ignore
pub fn sandboxed_preview_webview() -> webkit6::WebView
```

- **What it does**: A WebView for untrusted (usually model-generated) pages. JavaScript stays on so interactive artifacts work, but the page is contained: - an ephemeral network session (no cookies/storage/cache shared with Web Portals); - no automatic popups and no cross-file reads from `file://` pages; - clicked links open in the user's browser instead of navigating the preview away.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-52)
- **Called by**: [`inline_web_preview`](#fn-src-ui-markdown_gtk-rs-inline_web_preview-815), [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-678)

<a id="fn-src-ui-markdown_gtk-rs-inline_web_preview-804"></a>

#### `inline_web_preview` — `private` ([L804–L812](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#804))

```rust,ignore
fn inline_web_preview(html: &str) -> gtk4::Widget
```

- **What it does**: Executes `inline web preview`; calls `sandboxed_preview_webview`.
- **Calls**: [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-755)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-markdown_gtk-rs-inline_web_preview-815"></a>

#### `inline_web_preview` — `private` ([L815–L824](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#815))

```rust,ignore
fn inline_web_preview(html: &str) -> gtk4::Widget
```

- **What it does**: Executes `inline web preview`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-markdown_gtk-rs-build_table_card-826"></a>

#### `build_table_card` — `private` ([L826–L864](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#826))

```rust,ignore
fn build_table_card(headers: &[String], rows: &[Vec<String>]) -> gtk4::Frame
```

- **What it does**: Constructs and wires `build table card`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)

### Unit / Integration Tests

<a id="fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-871"></a>
- **`parses_headings_lists_code_quotes_tables_and_escapes_xml`** ([L871–L881](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#871)) — Automated test verifying: parses headings lists code quotes tables and escapes xml. Exercises: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-30)

<a id="file-src-ui-preview-rs"></a>

## File: `src/ui/preview.rs` (755 lines) — [View Full Source](../../../../src/hyprpilot/ui/preview.rs.html)

### Data Structures, Enums & Constants

- **`struct PreviewPane`** (`pub`, [L17–L20](../../../../src/hyprpilot/ui/preview.rs.html#17))
  - *Fields*: `root: gtk4::Box`, `state: Rc<RefCell<PreviewState>>`
- **`struct PreviewState`** (`private`, [L22–L47](../../../../src/hyprpilot/ui/preview.rs.html#22))
  - *Fields*: `open_btn: gtk4::Button`, `path_entry: gtk4::Entry`, `mode_badge: gtk4::Label`, `stack: gtk4::Stack`, `pdf_bar: gtk4::Box`, `pdf_prev_btn: gtk4::Button`, `pdf_page_lbl: gtk4::Label`, `pdf_next_btn: gtk4::Button`, `pdf_text_btn: gtk4::ToggleButton`, `picture: gtk4::Picture`, `md_box: gtk4::Box`, `text_view: gtk4::TextView`, `status_lbl: gtk4::Label`, `web_container: gtk4::Box`, `webview: Option<webkit6::WebView>`, `current_pdf: Option<PathBuf>`, `pdf_page: u32`, `pdf_total: u32`, `pdf_dpi: u32`, `render_gen: u64`, `copy_text_btn: gtk4::Button`, `on_close: Option<Box<dyn Fn()>>`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-preview-rs-previewpane-new-50"></a>

#### `PreviewPane::new` — `pub` ([L50–L302](../../../../src/hyprpilot/ui/preview.rs.html#50))

```rust,ignore
pub fn new(parent_window: Option<gtk4::Window>) -> Self
```

- **What it does**: Constructs a new instance `new` on `PreviewPane`; calls `NativeChatPane::wire_signals`.
- **Calls**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-913)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682)

<a id="fn-src-ui-preview-rs-previewpane-set_on_close-304"></a>

#### `PreviewPane::set_on_close` — `pub` ([L304–L306](../../../../src/hyprpilot/ui/preview.rs.html#304))

```rust,ignore
pub fn set_on_close(&self, cb: impl Fn() + 'static)
```

- **What it does**: Executes `set on close` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-preview-rs-previewpane-prompt_open_file-309"></a>

#### `PreviewPane::prompt_open_file` — `pub` ([L309–L312](../../../../src/hyprpilot/ui/preview.rs.html#309))

```rust,ignore
pub fn prompt_open_file(&self)
```

- **What it does**: Opens the native file chooser dialog for loading a local file into the preview sheet.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-preview-rs-previewpane-wire_signals-315"></a>

#### `PreviewPane::wire_signals` — `private` ([L315–L408](../../../../src/hyprpilot/ui/preview.rs.html#315))

```rust,ignore
fn wire_signals( &self, parent_window: Option<gtk4::Window>, open_btn: gtk4::Button, path_entry: gtk4::Entry, go_btn: gtk4::Button, close_btn: gtk4::Button, pdf_prev_btn: gtk4::Button, pdf_next_btn: gtk4::Button, pdf_zoom_out: gtk4::Button, pdf_zoom_in: gtk4::Button, pdf_text_btn: gtk4::ToggleButton, copy_text_btn: gtk4::Button, )
```

- **What it does**: Executes `wire signals` on `PreviewPane`; calls `PreviewPane::open_file`, `PreviewPane::step_pdf_page`, `PreviewPane::adjust_pdf_dpi`, `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-417), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-556), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-568), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-576), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-60)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-preview-rs-previewpane-next_gen-410"></a>

#### `PreviewPane::next_gen` — `private` ([L410–L415](../../../../src/hyprpilot/ui/preview.rs.html#410))

```rust,ignore
fn next_gen(&self) -> u64
```

- **What it does**: Executes `next gen` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-417), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-530), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-576)

<a id="fn-src-ui-preview-rs-previewpane-open_file-417"></a>

#### `PreviewPane::open_file` — `pub` ([L417–L528](../../../../src/hyprpilot/ui/preview.rs.html#417))

```rust,ignore
pub fn open_file(&self, path: &Path)
```

- **What it does**: Opens modal/resource for `open file` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::show_error`, `PreviewPane::load_web_uri`, `PreviewPane::show_info`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-410), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-669), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-694), [`PreviewPane::show_info`](#fn-src-ui-preview-rs-previewpane-show_info-661), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-708), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-643), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-655), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-576), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-188), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1121), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-315)

<a id="fn-src-ui-preview-rs-previewpane-preview_inline-530"></a>

#### `PreviewPane::preview_inline` — `pub` ([L530–L554](../../../../src/hyprpilot/ui/preview.rs.html#530))

```rust,ignore
pub fn preview_inline(&self, kind: PreviewKind, title: &str, content: &str)
```

- **What it does**: Executes `preview inline` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::load_web_html`, `PreviewPane::render_markdown`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-410), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-708), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-643), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-655), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-188)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-722)

<a id="fn-src-ui-preview-rs-previewpane-step_pdf_page-556"></a>

#### `PreviewPane::step_pdf_page` — `private` ([L556–L566](../../../../src/hyprpilot/ui/preview.rs.html#556))

```rust,ignore
fn step_pdf_page(&self, delta: i32)
```

- **What it does**: Executes `step pdf page` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-576)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-315)

<a id="fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-568"></a>

#### `PreviewPane::adjust_pdf_dpi` — `private` ([L568–L574](../../../../src/hyprpilot/ui/preview.rs.html#568))

```rust,ignore
fn adjust_pdf_dpi(&self, delta: i32)
```

- **What it does**: Executes `adjust pdf dpi` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-576)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-315)

<a id="fn-src-ui-preview-rs-previewpane-refresh_current_pdf-576"></a>

#### `PreviewPane::refresh_current_pdf` — `private` ([L576–L641](../../../../src/hyprpilot/ui/preview.rs.html#576))

```rust,ignore
fn refresh_current_pdf(&self)
```

- **What it does**: Rebuilds/refreshes `refresh current pdf` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::show_info`, `PreviewPane::render_plain_text`, `PreviewPane::show_error`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-410), [`PreviewPane::show_info`](#fn-src-ui-preview-rs-previewpane-show_info-661), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-655), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-669), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-165), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-274), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-86)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-315), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-417), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-556), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-568)

<a id="fn-src-ui-preview-rs-previewpane-render_markdown-643"></a>

#### `PreviewPane::render_markdown` — `private` ([L643–L653](../../../../src/hyprpilot/ui/preview.rs.html#643))

```rust,ignore
fn render_markdown(&self, md: &str)
```

- **What it does**: Renders `render markdown` on `PreviewPane`; calls `render_markdown_widgets`.
- **Calls**: [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-378)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-417), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-530)

<a id="fn-src-ui-preview-rs-previewpane-render_plain_text-655"></a>

#### `PreviewPane::render_plain_text` — `private` ([L655–L659](../../../../src/hyprpilot/ui/preview.rs.html#655))

```rust,ignore
fn render_plain_text(&self, txt: &str)
```

- **What it does**: Renders `render plain text` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-417), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-530), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-576), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-708)

<a id="fn-src-ui-preview-rs-previewpane-show_info-661"></a>

#### `PreviewPane::show_info` — `private` ([L661–L667](../../../../src/hyprpilot/ui/preview.rs.html#661))

```rust,ignore
fn show_info(&self, msg: &str)
```

- **What it does**: Executes `show info` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-417), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-576)

<a id="fn-src-ui-preview-rs-previewpane-show_error-669"></a>

#### `PreviewPane::show_error` — `private` ([L669–L675](../../../../src/hyprpilot/ui/preview.rs.html#669))

```rust,ignore
fn show_error(&self, msg: &str)
```

- **What it does**: Executes `show error` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-417), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-576), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-694)

<a id="fn-src-ui-preview-rs-previewpane-ensure_webview-678"></a>

#### `PreviewPane::ensure_webview` — `private` ([L678–L692](../../../../src/hyprpilot/ui/preview.rs.html#678))

```rust,ignore
fn ensure_webview(&self) -> webkit6::WebView
```

- **What it does**: Executes `ensure webview` on `PreviewPane`; calls `sandboxed_preview_webview`.
- **Calls**: [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-755)
- **Called by**: [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-694), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-708)

<a id="fn-src-ui-preview-rs-previewpane-load_web_uri-694"></a>

#### `PreviewPane::load_web_uri` — `private` ([L694–L706](../../../../src/hyprpilot/ui/preview.rs.html#694))

```rust,ignore
fn load_web_uri(&self, uri: &str)
```

- **What it does**: Loads persisted data for `load web uri` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::show_error`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-678), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-669)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-417)

<a id="fn-src-ui-preview-rs-previewpane-load_web_html-708"></a>

#### `PreviewPane::load_web_html` — `private` ([L708–L720](../../../../src/hyprpilot/ui/preview.rs.html#708))

```rust,ignore
fn load_web_html(&self, html: &str)
```

- **What it does**: Loads persisted data for `load web html` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-678), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-655)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-417), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-530)

<a id="fn-src-ui-preview-rs-previewpane-self_test_preview-722"></a>

#### `PreviewPane::self_test_preview` — `pub` ([L722–L754](../../../../src/hyprpilot/ui/preview.rs.html#722))

```rust,ignore
pub fn self_test_preview(&self)
```

- **What it does**: Executes `self test preview` on `PreviewPane`; calls `PreviewPane::preview_inline`.
- **Calls**: [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-530)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682)

<a id="file-src-ui-web_portal-rs"></a>

## File: `src/ui/web_portal.rs` (476 lines) — [View Full Source](../../../../src/hyprpilot/ui/web_portal.rs.html)

### Data Structures, Enums & Constants

- **`struct WebPortalPane`** (`pub`, [L9–L16](../../../../src/hyprpilot/ui/web_portal.rs.html#9))
  - *Fields*: `root: gtk4::Box`, `config: Rc<RefCell<AppConfig>>`, `inner: Rc<RefCell<PortalState>>`, `on_portal_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`
- **`struct PortalState`** (`private`, [L19–L32](../../../../src/hyprpilot/ui/web_portal.rs.html#19))
  - *Fields*: `session: webkit6::NetworkSession`, `stack: gtk4::Stack`, `views: HashMap<String, webkit6::WebView>`, `urls: HashMap<String, String>`, `buttons: HashMap<String, gtk4::ToggleButton>`, `tab_bar: gtk4::Box`, `active_id: String`, `url_label: gtk4::Label`, `load_spinner: gtk4::Spinner`, `back_btn: gtk4::Button`, `fwd_btn: gtk4::Button`, `syncing: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-web_portal-rs-webportalpane-new-35"></a>

#### `WebPortalPane::new` — `pub` ([L35–L259](../../../../src/hyprpilot/ui/web_portal.rs.html#35))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>) -> Self
```

- **What it does**: Constructs a new instance `new` on `WebPortalPane`; calls `WebPortalPane::rebuild_tabs`, `data_dir`, `copy_to_clipboard`, `open_uri_external`.
- **Calls**: [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-280), [`data_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-data_dir-268), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-60), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-52)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682)

<a id="fn-src-ui-web_portal-rs-webportalpane-set_on_portal_change-261"></a>

#### `WebPortalPane::set_on_portal_change` — `pub` ([L261–L270](../../../../src/hyprpilot/ui/web_portal.rs.html#261))

```rust,ignore
pub fn set_on_portal_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on portal change` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-272"></a>

#### `WebPortalPane::ensure_active_loaded` — `pub` ([L272–L278](../../../../src/hyprpilot/ui/web_portal.rs.html#272))

```rust,ignore
pub fn ensure_active_loaded(&self)
```

- **What it does**: Executes `ensure active loaded` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-280"></a>

#### `WebPortalPane::rebuild_tabs` — `pub` ([L280–L348](../../../../src/hyprpilot/ui/web_portal.rs.html#280))

```rust,ignore
pub fn rebuild_tabs(&self)
```

- **What it does**: Executes `rebuild tabs` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-35)

<a id="fn-src-ui-web_portal-rs-webportalpane-activate_portal-351"></a>

#### `WebPortalPane::activate_portal` — `private` ([L351–L465](../../../../src/hyprpilot/ui/web_portal.rs.html#351))

```rust,ignore
fn activate_portal( inner: &Rc<RefCell<PortalState>>, config: &Rc<RefCell<AppConfig>>, on_portal_change: &Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>, id: &str, )
```

- **What it does**: Executes `activate portal` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-portalstate-current_view-470"></a>

#### `PortalState::current_view` — `private` ([L470–L472](../../../../src/hyprpilot/ui/web_portal.rs.html#470))

```rust,ignore
fn current_view(&self) -> Option<&webkit6::WebView>
```

- **What it does**: Executes `current view` on `PortalState`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-_keep_portal_entry_used-476"></a>

#### `_keep_portal_entry_used` — `private` ([L476–L476](../../../../src/hyprpilot/ui/web_portal.rs.html#476))

```rust,ignore
fn _keep_portal_entry_used(_: PortalEntry)
```

- **What it does**: Executes ` keep portal entry used`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="file-src-ui-settings-rs"></a>

## File: `src/ui/settings.rs` (1631 lines) — [View Full Source](../../../../src/hyprpilot/ui/settings.rs.html)

### Data Structures, Enums & Constants

- **`const HOTKEY_PRESETS`** (`private`, [L16–L16](../../../../src/hyprpilot/ui/settings.rs.html#16))
- **`enum RecordTarget`** (`private`, [L43–L47](../../../../src/hyprpilot/ui/settings.rs.html#43))
  - *Variants*: `None`, `Gui`, `Tui`
- **`type RecordedCb`** (`private`, [L167–L167](../../../../src/hyprpilot/ui/settings.rs.html#167))

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-settings-rs-settings_dialog_open-38"></a>

#### `settings_dialog_open` — `pub` ([L38–L40](../../../../src/hyprpilot/ui/settings.rs.html#38))

```rust,ignore
pub fn settings_dialog_open() -> bool
```

- **What it does**: Whether the Settings dialog is currently open on the GTK main thread. While it is open, the dialog's in-memory `AppConfig` holds edits that are only written to disk when the dialog closes. Callers that would otherwise reload `config.toml` into the shared config (e.g. on every daemon `GlobalSnapshot`) must skip that reload, or the unsaved edits are silently discarded.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1311)

<a id="fn-src-ui-settings-rs-sync_hyprland_in_background-51"></a>

#### `sync_hyprland_in_background` — `private` ([L51–L64](../../../../src/hyprpilot/ui/settings.rs.html#51))

```rust,ignore
fn sync_hyprland_in_background( snapshot: AppConfig, done: impl FnOnce(Result<std::path::PathBuf, String>) + 'static, )
```

- **What it does**: Writes the Hyprland snippets and runs `hyprctl reload` on a worker thread (a reload can take a noticeable moment), then reports back on the GTK main loop.
- **Calls**: [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-690)
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-169)

<a id="fn-src-ui-settings-rs-show_settings_dialog-66"></a>

#### `show_settings_dialog` — `pub` ([L66–L165](../../../../src/hyprpilot/ui/settings.rs.html#66))

```rust,ignore
pub fn show_settings_dialog<F>( parent: &adw::ApplicationWindow, config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: F, ) where F: Fn(&AppConfig) + 'static,
```

- **What it does**: Executes `show settings dialog`; calls `AppConfig::save`, `AppConfig::load`, `build_general_page`, `build_providers_page`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-475), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-424), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-169), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-739), [`build_portals_page`](#fn-src-ui-settings-rs-build_portals_page-1352), [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1547)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1682)

<a id="fn-src-ui-settings-rs-build_general_page-169"></a>

#### `build_general_page` — `private` ([L169–L737](../../../../src/hyprpilot/ui/settings.rs.html#169))

```rust,ignore
fn build_general_page( config: Rc<RefCell<AppConfig>>, recording: Rc<Cell<RecordTarget>>, app: Option<gtk4::Application>, ) -> (adw::PreferencesPage, RecordedCb)
```

- **What it does**: Constructs and wires `build general page`; calls `build_hotkey_selector_row`, `format_hyprland_hotkey`, `update_hotkey_row_widgets`, `sync_hyprland_in_background`.
- **Calls**: [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-1510), [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-585), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-1538), [`sync_hyprland_in_background`](#fn-src-ui-settings-rs-sync_hyprland_in_background-51), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-19)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-build_providers_page-739"></a>

#### `build_providers_page` — `private` ([L739–L1350](../../../../src/hyprpilot/ui/settings.rs.html#739))

```rust,ignore
fn build_providers_page( config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build providers page`; calls `AppConfig::save`, `AuthMode::requires_token`, `open_uri_external`, `auth_to_idx`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-475), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-52), [`auth_to_idx`](#fn-src-ui-settings-rs-auth_to_idx-1478), [`idx_to_auth`](#fn-src-ui-settings-rs-idx_to_auth-1487), [`parse_headers`](#fn-src-ui-settings-rs-parse_headers-1496), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-build_portals_page-1352"></a>

#### `build_portals_page` — `private` ([L1352–L1476](../../../../src/hyprpilot/ui/settings.rs.html#1352))

```rust,ignore
fn build_portals_page( config: Rc<RefCell<AppConfig>>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build portals page`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-475)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-auth_to_idx-1478"></a>

#### `auth_to_idx` — `private` ([L1478–L1485](../../../../src/hyprpilot/ui/settings.rs.html#1478))

```rust,ignore
fn auth_to_idx(mode: &AuthMode) -> u32
```

- **What it does**: Executes `auth to idx`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-739)

<a id="fn-src-ui-settings-rs-idx_to_auth-1487"></a>

#### `idx_to_auth` — `private` ([L1487–L1494](../../../../src/hyprpilot/ui/settings.rs.html#1487))

```rust,ignore
fn idx_to_auth(idx: u32) -> AuthMode
```

- **What it does**: Executes `idx to auth`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-739)

<a id="fn-src-ui-settings-rs-parse_headers-1496"></a>

#### `parse_headers` — `private` ([L1496–L1508](../../../../src/hyprpilot/ui/settings.rs.html#1496))

```rust,ignore
fn parse_headers(raw: &str) -> BTreeMap<String, String>
```

- **What it does**: Parses input into structured types for `parse headers`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-739)

<a id="fn-src-ui-settings-rs-build_hotkey_selector_row-1510"></a>

#### `build_hotkey_selector_row` — `private` ([L1510–L1536](../../../../src/hyprpilot/ui/settings.rs.html#1510))

```rust,ignore
fn build_hotkey_selector_row( title: &str, initial_hotkey: &str, ) -> (adw::ActionRow, gtk4::DropDown, gtk4::ToggleButton)
```

- **What it does**: Constructs and wires `build hotkey selector row`; calls `format_hyprland_hotkey`, `update_hotkey_row_widgets`.
- **Calls**: [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-585), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-1538)
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-169)

<a id="fn-src-ui-settings-rs-update_hotkey_row_widgets-1538"></a>

#### `update_hotkey_row_widgets` — `private` ([L1538–L1545](../../../../src/hyprpilot/ui/settings.rs.html#1538))

```rust,ignore
fn update_hotkey_row_widgets(row: &adw::ActionRow, dd: &gtk4::DropDown, norm_hotkey: &str)
```

- **What it does**: Executes `update hotkey row widgets`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-169), [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-1510)

<a id="fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1547"></a>

#### `gdk_event_to_hyprland_combo` — `private` ([L1547–L1606](../../../../src/hyprpilot/ui/settings.rs.html#1547))

```rust,ignore
fn gdk_event_to_hyprland_combo( key: gtk4::gdk::Key, mods: gtk4::gdk::ModifierType, ) -> Option<String>
```

- **What it does**: Executes `gdk event to hyprland combo`.
- **Calls**: *none (leaf)*
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66), [`[test] converts_gdk_combo_to_hyprland_format`](#fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1614)

### Unit / Integration Tests

<a id="fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1614"></a>
- **`converts_gdk_combo_to_hyprland_format`** ([L1614–L1630](../../../../src/hyprpilot/ui/settings.rs.html#1614)) — Automated test verifying: converts gdk combo to hyprland format. Exercises: [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1547)

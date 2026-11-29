# Code Reference: GTK4 / Libadwaita GUI & Web Portals

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/main.rs`](#file-src-main-rs) ([src](../../../../src/hyprpilot_bin/main.rs.html)) | 116 | 0 | 1 | 0 |
| [`src/ui/mod.rs`](#file-src-ui-mod-rs) ([src](../../../../src/hyprpilot/ui/mod.rs.html)) | 68 | 2 | 3 | 0 |
| [`src/ui/window.rs`](#file-src-ui-window-rs) ([src](../../../../src/hyprpilot/ui/window.rs.html)) | 627 | 0 | 8 | 0 |
| [`src/ui/native_chat.rs`](#file-src-ui-native_chat-rs) ([src](../../../../src/hyprpilot/ui/native_chat.rs.html)) | 1691 | 5 | 44 | 4 |
| [`src/ui/markdown_gtk.rs`](#file-src-ui-markdown_gtk-rs) ([src](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 571 | 3 | 6 | 1 |
| [`src/ui/preview.rs`](#file-src-ui-preview-rs) ([src](../../../../src/hyprpilot/ui/preview.rs.html)) | 741 | 2 | 17 | 0 |
| [`src/ui/web_portal.rs`](#file-src-ui-web_portal-rs) ([src](../../../../src/hyprpilot/ui/web_portal.rs.html)) | 415 | 2 | 7 | 0 |
| [`src/ui/settings.rs`](#file-src-ui-settings-rs) ([src](../../../../src/hyprpilot/ui/settings.rs.html)) | 1269 | 3 | 11 | 1 |

<a id="file-src-main-rs"></a>

## File: `src/main.rs` (116 lines) — [View Full Source](../../../../src/hyprpilot_bin/main.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-main-rs-main-19"></a>

#### `main` — `private` ([L19–L116](../../../../src/hyprpilot_bin/main.rs.html#19))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`, `load_css`, `run_gui_self_test`, `send_ipc_command`.
- **Calls**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-514), [`load_css`](#fn-src-ui-mod-rs-load_css-28), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-583), [`send_ipc_command`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-send_ipc_command-257), [`restore_geometry_when_mapped`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-291), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-361), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-624), [`toggle_or_launch`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_or_launch-348), [`hide_window`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-hide_window-283), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-25)
- **Called by**: *entry point / closure / external*

<a id="file-src-ui-mod-rs"></a>

## File: `src/ui/mod.rs` (68 lines) — [View Full Source](../../../../src/hyprpilot/ui/mod.rs.html)

> GTK4 / Libadwaita desktop GUI visual engine, Markdown widgets, Preview split pane, and WebKit portals.

### Data Structures, Enums & Constants

- **`const DARK_CSS`** (`private`, [L15–L15](../../../../src/hyprpilot/ui/mod.rs.html#15))
- **`const LIGHT_CSS`** (`private`, [L16–L16](../../../../src/hyprpilot/ui/mod.rs.html#16))

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-mod-rs-apply_theme_mode-18"></a>

#### `apply_theme_mode` — `pub` ([L18–L26](../../../../src/hyprpilot/ui/mod.rs.html#18))

```rust,ignore
pub fn apply_theme_mode(mode: &str)
```

- **What it does**: Executes `apply theme mode`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-141)

<a id="fn-src-ui-mod-rs-load_css-28"></a>

#### `load_css` — `pub` ([L28–L46](../../../../src/hyprpilot/ui/mod.rs.html#28))

```rust,ignore
pub fn load_css()
```

- **What it does**: Loads persisted data for `load css`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-19)

<a id="fn-src-ui-mod-rs-copy_to_clipboard-48"></a>

#### `copy_to_clipboard` — `pub` ([L48–L68](../../../../src/hyprpilot/ui/mod.rs.html#48))

```rust,ignore
pub fn copy_to_clipboard(text: &str)
```

- **What it does**: Executes `copy to clipboard`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1477), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-466), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-299), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-33)

<a id="file-src-ui-window-rs"></a>

## File: `src/ui/window.rs` (627 lines) — [View Full Source](../../../../src/hyprpilot/ui/window.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-window-rs-build_main_window-21"></a>

#### `build_main_window` — `pub` ([L21–L23](../../../../src/hyprpilot/ui/window.rs.html#21))

```rust,ignore
pub fn build_main_window(app: &adw::Application) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window`; calls `build_main_window_inner`.
- **Calls**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-window-rs-build_main_window_with_preview-25"></a>

#### `build_main_window_with_preview` — `pub` ([L25–L30](../../../../src/hyprpilot/ui/window.rs.html#25))

```rust,ignore
pub fn build_main_window_with_preview( app: &adw::Application, initial_preview: Option<&str>, ) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window with preview`; calls `build_main_window_inner`.
- **Calls**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-19)

<a id="fn-src-ui-window-rs-build_main_window_inner-32"></a>

#### `build_main_window_inner` — `private` ([L32–L491](../../../../src/hyprpilot/ui/window.rs.html#32))

```rust,ignore
fn build_main_window_inner( app: &adw::Application, enable_ipc: bool, initial_preview: Option<&str>, ) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window inner`; calls `PreviewPane::set_on_close`, `PreviewPane::open_file`, `WebPortalPane::ensure_active_loaded`, `NativeChatPane::set_on_preview`.
- **Calls**: [`PreviewPane::set_on_close`](#fn-src-ui-preview-rs-previewpane-set_on_close-294), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`WebPortalPane::ensure_active_loaded`](#fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-227), [`NativeChatPane::set_on_preview`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-571), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-514), [`NativeChatPane::set_on_title_change`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-567), [`NativeChatPane::set_on_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_conversation_opened-577), [`WebPortalPane::set_on_portal_change`](#fn-src-ui-web_portal-rs-webportalpane-set_on_portal_change-216), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-601), [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-588), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-753), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-761), [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-593), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-235), [`NativeChatPane::focus_search`](#fn-src-ui-native_chat-rs-nativechatpane-focus_search-757), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-899), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-402), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-18), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-133), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-33), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-49), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-514), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-493), [`toggle_fullscreen`](#fn-src-ui-window-rs-toggle_fullscreen-575), [`quit_app`](#fn-src-ui-window-rs-quit_app-509), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-49)
- **Called by**: [`build_main_window`](#fn-src-ui-window-rs-build_main_window-21), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-25), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-583)

<a id="fn-src-ui-window-rs-hide_to_background-493"></a>

#### `hide_to_background` — `private` ([L493–L507](../../../../src/hyprpilot/ui/window.rs.html#493))

```rust,ignore
fn hide_to_background(win: &adw::ApplicationWindow, app: &adw::Application)
```

- **What it does**: Executes `hide to background`; calls `snapshot_and_save_geometry`.
- **Calls**: [`snapshot_and_save_geometry`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-266)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-514)

<a id="fn-src-ui-window-rs-quit_app-509"></a>

#### `quit_app` — `private` ([L509–L512](../../../../src/hyprpilot/ui/window.rs.html#509))

```rust,ignore
fn quit_app(app: &adw::Application)
```

- **What it does**: Executes `quit app`; calls `socket_path`.
- **Calls**: [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-261)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-514)

<a id="fn-src-ui-window-rs-start_ipc_server-514"></a>

#### `start_ipc_server` — `private` ([L514–L573](../../../../src/hyprpilot/ui/window.rs.html#514))

```rust,ignore
fn start_ipc_server( win: adw::ApplicationWindow, app: adw::Application, preview_pane: Rc<PreviewPane>, set_preview_open: Rc<dyn Fn(bool)>, )
```

- **What it does**: Executes `start ipc server`; calls `PreviewPane::open_file`, `socket_path`, `expand_user_path`, `hide_to_background`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-261), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-493), [`quit_app`](#fn-src-ui-window-rs-quit_app-509)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-window-rs-toggle_fullscreen-575"></a>

#### `toggle_fullscreen` — `private` ([L575–L581](../../../../src/hyprpilot/ui/window.rs.html#575))

```rust,ignore
fn toggle_fullscreen(win: &adw::ApplicationWindow)
```

- **What it does**: Toggles state for `toggle fullscreen`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-window-rs-run_gui_self_test-583"></a>

#### `run_gui_self_test` — `pub` ([L583–L627](../../../../src/hyprpilot/ui/window.rs.html#583))

```rust,ignore
pub fn run_gui_self_test(app: &adw::Application)
```

- **What it does**: Executes `run gui self test`; calls `PreviewPane::self_test_preview`, `NativeChatPane::self_test_render_and_reset`, `NativeChatPane::sync_providers_from_config`, `WebPortalPane::rebuild_tabs`.
- **Calls**: [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-708), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1595), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-761), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-235), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-402), [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-49), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-133), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-33), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-49)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-19)

<a id="file-src-ui-native_chat-rs"></a>

## File: `src/ui/native_chat.rs` (1691 lines) — [View Full Source](../../../../src/hyprpilot/ui/native_chat.rs.html)

### Data Structures, Enums & Constants

- **`const RECENT_ROW_PREFIX`** (`private`, [L22–L22](../../../../src/hyprpilot/ui/native_chat.rs.html#22))
  - *Purpose*: Widget-name prefix identifying a Recents row; the conversation id follows it.
- **`enum RecencyGroup`** (`private`, [L26–L32](../../../../src/hyprpilot/ui/native_chat.rs.html#26))
  - *Purpose*: Recency groups shown as section headers in the Recents sidebar, newest first.
  - *Variants*: `Today`, `Yesterday`, `Previous7Days`, `Previous30Days`, `Older`
- **`const QUICK_SUGGESTIONS`** (`private`, [L75–L75](../../../../src/hyprpilot/ui/native_chat.rs.html#75))
- **`struct NativeChatPane`** (`pub`, [L83–L92](../../../../src/hyprpilot/ui/native_chat.rs.html#83))
  - *Fields*: `root: gtk4::Box`, `sidebar: gtk4::Box`, `state: Rc<RefCell<ChatState>>`, `config: Rc<RefCell<AppConfig>>`, `on_title_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`, `on_preview: Rc<RefCell<Option<PreviewCallback>>>`, `on_bg_activity: Rc<RefCell<Option<Rc<dyn Fn(usize)>>>>`, `on_conversation_opened: Rc<RefCell<Option<Rc<dyn Fn()>>>>`
- **`struct ChatState`** (`private`, [L94–L126](../../../../src/hyprpilot/ui/native_chat.rs.html#94))
  - *Fields*: `daemon: Option<DaemonHandle>`, `db_search: Option<HistoryDb>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `current_streaming: bool`, `pending_send: bool`, `live_text: String`, `live_label: Option<gtk4::Label>`, `syncing: bool`, `w_badge: gtk4::Label`, `history_list: gtk4::ListBox`, `row_titles: std::collections::HashMap<i64, String>`, `reconnecting: bool`, `search_entry: gtk4::SearchEntry`, `content_stack: gtk4::Stack`, `msg_box: gtk4::Box`, `scrolled: gtk4::ScrolledWindow`, `composer: gtk4::TextView`, `send_btn: gtk4::Button`, `stop_btn: gtk4::Button`, `fetch_models_btn: gtk4::Button`, `provider_dropdown: gtk4::DropDown`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-native_chat-rs-recencygroup-label-35"></a>

#### `RecencyGroup::label` — `private` ([L35–L43](../../../../src/hyprpilot/ui/native_chat.rs.html#35))

```rust,ignore
fn label(self) -> &'static str
```

- **What it does**: Executes `label` on `RecencyGroup`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938)

<a id="fn-src-ui-native_chat-rs-recency_group-48"></a>

#### `recency_group` — `private` ([L48–L60](../../../../src/hyprpilot/ui/native_chat.rs.html#48))

```rust,ignore
fn recency_group(updated_at: &str, today: chrono::NaiveDate) -> RecencyGroup
```

- **What it does**: Buckets an RFC 3339 timestamp by local calendar day relative to `today`. Unparseable or missing timestamps fall into `RecencyGroup::Older`.
- **Calls**: *none (leaf)*
- **Called by**: [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-63), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938), [`[test] recency_groups_follow_local_calendar_days`](#fn-src-ui-native_chat-rs-recency_groups_follow_local_calendar_days-1648), [`[test] missing_or_bad_timestamps_are_grouped_as_older`](#fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-1668)

<a id="fn-src-ui-native_chat-rs-short_timestamp-63"></a>

#### `short_timestamp` — `private` ([L63–L73](../../../../src/hyprpilot/ui/native_chat.rs.html#63))

```rust,ignore
fn short_timestamp(updated_at: &str, today: chrono::NaiveDate) -> Option<String>
```

- **What it does**: Short human label for a timestamp, used in row tooltips ("14:05", "Mon", "28 Nov").
- **Calls**: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-48)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938), [`[test] missing_or_bad_timestamps_are_grouped_as_older`](#fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-1668), [`[test] short_timestamps_use_time_today_and_dates_later`](#fn-src-ui-native_chat-rs-short_timestamps_use_time_today_and_dates_later-1676)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new-129"></a>

#### `NativeChatPane::new` — `pub` ([L129–L131](../../../../src/hyprpilot/ui/native_chat.rs.html#129))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>) -> Self
```

- **What it does**: Constructs a new instance `new` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-133"></a>

#### `NativeChatPane::new_with_sync` — `pub` ([L133–L482](../../../../src/hyprpilot/ui/native_chat.rs.html#133))

```rust,ignore
pub fn new_with_sync( config: Rc<RefCell<AppConfig>>, _runtime: Rc<Runtime>, enable_daemon: bool, ) -> Self
```

- **What it does**: Constructs a new instance `new with sync` on `NativeChatPane`; calls `NativeChatPane::load_conversation`, `NativeChatPane::sync_providers_from_config`, `NativeChatPane::refresh_history`, `NativeChatPane::wire_signals`.
- **Calls**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1087), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-761), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-631), [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-484), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-34), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1350)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-583)

<a id="fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-484"></a>

#### `NativeChatPane::attach_daemon_receiver` — `private` ([L484–L502](../../../../src/hyprpilot/ui/native_chat.rs.html#484))

```rust,ignore
fn attach_daemon_receiver( &self, mut rx: tokio::sync::mpsc::UnboundedReceiver<DaemonEvent>, )
```

- **What it does**: Executes `attach daemon receiver` on `NativeChatPane`; calls `NativeChatPane::handle_daemon_event`, `NativeChatPane::schedule_daemon_reconnect`.
- **Calls**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1273), [`NativeChatPane::schedule_daemon_reconnect`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_daemon_reconnect-504)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-133), [`NativeChatPane::schedule_daemon_reconnect`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_daemon_reconnect-504)

<a id="fn-src-ui-native_chat-rs-nativechatpane-schedule_daemon_reconnect-504"></a>

#### `NativeChatPane::schedule_daemon_reconnect` — `private` ([L504–L565](../../../../src/hyprpilot/ui/native_chat.rs.html#504))

```rust,ignore
fn schedule_daemon_reconnect(&self)
```

- **What it does**: Executes `schedule daemon reconnect` on `NativeChatPane`; calls `NativeChatPane::attach_daemon_receiver`, `connect_or_spawn_daemon`.
- **Calls**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-484), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1350)
- **Called by**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-484), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1087)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-567"></a>

#### `NativeChatPane::set_on_title_change` — `pub` ([L567–L569](../../../../src/hyprpilot/ui/native_chat.rs.html#567))

```rust,ignore
pub fn set_on_title_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on title change` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-571"></a>

#### `NativeChatPane::set_on_preview` — `pub` ([L571–L573](../../../../src/hyprpilot/ui/native_chat.rs.html#571))

```rust,ignore
pub fn set_on_preview<F: Fn(PreviewKind, String, String) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on preview` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_conversation_opened-577"></a>

#### `NativeChatPane::set_on_conversation_opened` — `pub` ([L577–L579](../../../../src/hyprpilot/ui/native_chat.rs.html#577))

```rust,ignore
pub fn set_on_conversation_opened<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Called whenever the user opens a chat (from Recents or New chat), so the window can bring the Chat view to the front and close an overlaid sidebar.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-581"></a>

#### `NativeChatPane::emit_conversation_opened` — `private` ([L581–L586](../../../../src/hyprpilot/ui/native_chat.rs.html#581))

```rust,ignore
fn emit_conversation_opened(&self)
```

- **What it does**: Executes `emit conversation opened` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-899), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1087)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-588"></a>

#### `NativeChatPane::set_on_bg_activity` — `pub` ([L588–L591](../../../../src/hyprpilot/ui/native_chat.rs.html#588))

```rust,ignore
pub fn set_on_bg_activity<F: Fn(usize) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on bg activity` on `NativeChatPane`; calls `NativeChatPane::emit_bg_activity`.
- **Calls**: [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-611)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-593"></a>

#### `NativeChatPane::notify_config_reloaded` — `pub` ([L593–L595](../../../../src/hyprpilot/ui/native_chat.rs.html#593))

```rust,ignore
pub fn notify_config_reloaded(&self)
```

- **What it does**: Executes `notify config reloaded` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-597"></a>

#### `NativeChatPane::send_daemon_cmd` — `pub` ([L597–L599](../../../../src/hyprpilot/ui/native_chat.rs.html#597))

```rust,ignore
pub fn send_daemon_cmd(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon cmd` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-601"></a>

#### `NativeChatPane::select_active_portal` — `pub` ([L601–L603](../../../../src/hyprpilot/ui/native_chat.rs.html#601))

```rust,ignore
pub fn select_active_portal(&self, id: &str)
```

- **What it does**: Executes `select active portal` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605"></a>

#### `NativeChatPane::send_daemon` — `private` ([L605–L609](../../../../src/hyprpilot/ui/native_chat.rs.html#605))

```rust,ignore
fn send_daemon(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-593), [`NativeChatPane::send_daemon_cmd`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-597), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-601), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-631), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-889), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-899), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-929), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1087), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-1135), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1184), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-1204)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-611"></a>

#### `NativeChatPane::emit_bg_activity` — `private` ([L611–L622](../../../../src/hyprpilot/ui/native_chat.rs.html#611))

```rust,ignore
fn emit_bg_activity(&self)
```

- **What it does**: Executes `emit bg activity` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-588), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_title-624"></a>

#### `NativeChatPane::emit_title` — `private` ([L624–L628](../../../../src/hyprpilot/ui/native_chat.rs.html#624))

```rust,ignore
fn emit_title(&self, title: &str)
```

- **What it does**: Executes `emit title` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-899), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1087), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1220), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1273)

<a id="fn-src-ui-native_chat-rs-nativechatpane-wire_signals-631"></a>

#### `NativeChatPane::wire_signals` — `private` ([L631–L751](../../../../src/hyprpilot/ui/native_chat.rs.html#631))

```rust,ignore
fn wire_signals( &self, new_chat_btn: gtk4::Button, search_entry: gtk4::SearchEntry, send_btn: gtk4::Button, stop_btn: gtk4::Button, composer: gtk4::TextView, placeholder_lbl: gtk4::Label, linux_btn: gtk4::ToggleButton, provider_dropdown: gtk4::DropDown, model_dropdown: gtk4::DropDown, fetch_models_btn: gtk4::Button, chip_buttons: Vec<(gtk4::Button, &'static str)>, )
```

- **What it does**: Executes `wire signals` on `NativeChatPane`; calls `NativeChatPane::new_chat`, `NativeChatPane::refresh_history`, `NativeChatPane::send_daemon`, `NativeChatPane::fetch_models_for_active`.
- **Calls**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-899), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-889), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-1157), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-929), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1184)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-133), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-49)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_input-753"></a>

#### `NativeChatPane::focus_input` — `pub` ([L753–L755](../../../../src/hyprpilot/ui/native_chat.rs.html#753))

```rust,ignore
pub fn focus_input(&self)
```

- **What it does**: Executes `focus input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-899), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1087)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_search-757"></a>

#### `NativeChatPane::focus_search` — `pub` ([L757–L759](../../../../src/hyprpilot/ui/native_chat.rs.html#757))

```rust,ignore
pub fn focus_search(&self)
```

- **What it does**: Executes `focus search` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-761"></a>

#### `NativeChatPane::sync_providers_from_config` — `pub` ([L761–L788](../../../../src/hyprpilot/ui/native_chat.rs.html#761))

```rust,ignore
pub fn sync_providers_from_config(&self)
```

- **What it does**: Synchronizes state for `sync providers from config` on `NativeChatPane`; calls `NativeChatPane::sync_models_from_active_provider`.
- **Calls**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-790)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-583), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-133), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1595)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-790"></a>

#### `NativeChatPane::sync_models_from_active_provider` — `private` ([L790–L806](../../../../src/hyprpilot/ui/native_chat.rs.html#790))

```rust,ignore
fn sync_models_from_active_provider(&self)
```

- **What it does**: Synchronizes state for `sync models from active provider` on `NativeChatPane`; calls `AppConfig::active_provider`, `NativeChatPane::apply_model_list`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-420), [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-808)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-761)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-808"></a>

#### `NativeChatPane::apply_model_list` — `private` ([L808–L830](../../../../src/hyprpilot/ui/native_chat.rs.html#808))

```rust,ignore
fn apply_model_list(&self, models: Vec<String>, active_model: &str)
```

- **What it does**: Executes `apply model list` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-790), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-832)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-832"></a>

#### `NativeChatPane::apply_global_state` — `private` ([L832–L887](../../../../src/hyprpilot/ui/native_chat.rs.html#832))

```rust,ignore
fn apply_global_state(&self, gs: GlobalState)
```

- **What it does**: Executes `apply global state` on `NativeChatPane`; calls `NativeChatPane::apply_model_list`, `NativeChatPane::refresh_history`, `settings_dialog_open`, `AppConfig::load`.
- **Calls**: [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-808), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938), [`settings_dialog_open`](#fn-src-ui-settings-rs-settings_dialog_open-38), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-361)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1273)

<a id="fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-889"></a>

#### `NativeChatPane::fetch_models_for_active` — `pub` ([L889–L897](../../../../src/hyprpilot/ui/native_chat.rs.html#889))

```rust,ignore
pub fn fetch_models_for_active(&self)
```

- **What it does**: Asynchronously fetches `fetch models for active` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-631)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_chat-899"></a>

#### `NativeChatPane::new_chat` — `pub` ([L899–L927](../../../../src/hyprpilot/ui/native_chat.rs.html#899))

```rust,ignore
pub fn new_chat(&self)
```

- **What it does**: Constructs a new instance `new chat` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::emit_conversation_opened`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-624), [`NativeChatPane::emit_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-581), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-753), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-1628)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-631), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1595)

<a id="fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-929"></a>

#### `NativeChatPane::stop_streaming` — `pub` ([L929–L936](../../../../src/hyprpilot/ui/native_chat.rs.html#929))

```rust,ignore
pub fn stop_streaming(&self)
```

- **What it does**: Executes `stop streaming` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-631)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938"></a>

#### `NativeChatPane::refresh_history` — `private` ([L938–L1085](../../../../src/hyprpilot/ui/native_chat.rs.html#938))

```rust,ignore
fn refresh_history(&self)
```

- **What it does**: Rebuilds/refreshes `refresh history` on `NativeChatPane`; calls `HistoryDb::list_conversations`, `NativeChatPane::emit_bg_activity`, `RecencyGroup::label`, `NativeChatPane::delete_conversation`.
- **Calls**: [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-189), [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-611), [`RecencyGroup::label`](#fn-src-ui-native_chat-rs-recencygroup-label-35), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-1135), [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-48), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-63)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-133), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-631), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-832), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-899), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1087), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1220), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1273)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1087"></a>

#### `NativeChatPane::load_conversation` — `private` ([L1087–L1112](../../../../src/hyprpilot/ui/native_chat.rs.html#1087))

```rust,ignore
fn load_conversation(&self, id: i64, title: &str)
```

- **What it does**: Loads persisted data for `load conversation` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::emit_conversation_opened`, `NativeChatPane::send_daemon`, `NativeChatPane::conversation_view_from_local_db`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-624), [`NativeChatPane::emit_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-581), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605), [`NativeChatPane::conversation_view_from_local_db`](#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-1115), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1220), [`NativeChatPane::schedule_daemon_reconnect`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_daemon_reconnect-504), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-753)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-133)

<a id="fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-1115"></a>

#### `NativeChatPane::conversation_view_from_local_db` — `private` ([L1115–L1133](../../../../src/hyprpilot/ui/native_chat.rs.html#1115))

```rust,ignore
fn conversation_view_from_local_db(&self, id: i64, title: &str) -> Option<ConversationView>
```

- **What it does**: Builds a read-only conversation view from the local history database.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-122), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-221), [`wire_messages_from_db`](../daemon/index.html#fn-src-daemon-rs-wire_messages_from_db-70)
- **Called by**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1087)

<a id="fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-1135"></a>

#### `NativeChatPane::delete_conversation` — `private` ([L1135–L1155](../../../../src/hyprpilot/ui/native_chat.rs.html#1135))

```rust,ignore
fn delete_conversation(&self, id: i64, title: &str)
```

- **What it does**: Deletes persisted record for `delete conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-1157"></a>

#### `NativeChatPane::send_current_prompt` — `private` ([L1157–L1182](../../../../src/hyprpilot/ui/native_chat.rs.html#1157))

```rust,ignore
fn send_current_prompt(&self)
```

- **What it does**: Serializes and transmits `send current prompt` on `NativeChatPane`; calls `NativeChatPane::send_prompt_text`.
- **Calls**: [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1184)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-631)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1184"></a>

#### `NativeChatPane::send_prompt_text` — `private` ([L1184–L1202](../../../../src/hyprpilot/ui/native_chat.rs.html#1184))

```rust,ignore
fn send_prompt_text(&self, text: &str)
```

- **What it does**: Serializes and transmits `send prompt text` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-631), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-1157)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-1204"></a>

#### `NativeChatPane::regenerate_last` — `private` ([L1204–L1217](../../../../src/hyprpilot/ui/native_chat.rs.html#1204))

```rust,ignore
fn regenerate_last(&self)
```

- **What it does**: Executes `regenerate last` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-605)
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1477)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1220"></a>

#### `NativeChatPane::apply_conversation_view` — `private` ([L1220–L1271](../../../../src/hyprpilot/ui/native_chat.rs.html#1220))

```rust,ignore
fn apply_conversation_view(&self, cv: ConversationView)
```

- **What it does**: Replaces the visible thread with `cv` (daemon sync or local-DB fallback).
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-624), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1477), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-1434), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-1575), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-1628)
- **Called by**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-1087), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1273)

<a id="fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1273"></a>

#### `NativeChatPane::handle_daemon_event` — `private` ([L1273–L1432](../../../../src/hyprpilot/ui/native_chat.rs.html#1273))

```rust,ignore
fn handle_daemon_event(&self, ev: DaemonEvent)
```

- **What it does**: Dispatches and processes `handle daemon event` on `NativeChatPane`; calls `NativeChatPane::apply_global_state`, `NativeChatPane::apply_conversation_view`, `NativeChatPane::emit_title`, `NativeChatPane::append_rendered_message`.
- **Calls**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-832), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1220), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-624), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1477), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-1434), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-1575), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-938), [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-1583), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-1466)
- **Called by**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-484)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-1434"></a>

#### `NativeChatPane::append_streaming_placeholder` — `private` ([L1434–L1464](../../../../src/hyprpilot/ui/native_chat.rs.html#1434))

```rust,ignore
fn append_streaming_placeholder(&self, provider_name: &str, model: &str) -> gtk4::Label
```

- **What it does**: Appends rendered widget/element for `append streaming placeholder` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1220), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1273)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-1466"></a>

#### `NativeChatPane::append_error_bubble` — `private` ([L1466–L1475](../../../../src/hyprpilot/ui/native_chat.rs.html#1466))

```rust,ignore
fn append_error_bubble(&self, msg: &str)
```

- **What it does**: Appends rendered widget/element for `append error bubble` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1273), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1477)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1477"></a>

#### `NativeChatPane::append_rendered_message` — `private` ([L1477–L1573](../../../../src/hyprpilot/ui/native_chat.rs.html#1477))

```rust,ignore
fn append_rendered_message( &self, role: &str, content: &str, model_badge: Option<&str>, stats: Option<&ResponseStats>, allow_regenerate: bool, )
```

- **What it does**: Appends rendered widget/element for `append rendered message` on `NativeChatPane`; calls `NativeChatPane::append_error_bubble`, `NativeChatPane::regenerate_last`, `ResponseStats::format_compact`, `copy_to_clipboard`.
- **Calls**: [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-1466), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-1204), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-86), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-48), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-379)
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1220), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1273), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1595)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-1575"></a>

#### `NativeChatPane::scroll_to_bottom` — `pub` ([L1575–L1581](../../../../src/hyprpilot/ui/native_chat.rs.html#1575))

```rust,ignore
pub fn scroll_to_bottom(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1220), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1273)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-1583"></a>

#### `NativeChatPane::scroll_to_bottom_if_following` — `pub` ([L1583–L1593](../../../../src/hyprpilot/ui/native_chat.rs.html#1583))

```rust,ignore
pub fn scroll_to_bottom_if_following(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom if following` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1273)

<a id="fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1595"></a>

#### `NativeChatPane::self_test_render_and_reset` — `pub` ([L1595–L1625](../../../../src/hyprpilot/ui/native_chat.rs.html#1595))

```rust,ignore
pub fn self_test_render_and_reset(&self)
```

- **What it does**: Executes `self test render and reset` on `NativeChatPane`; calls `NativeChatPane::append_rendered_message`, `NativeChatPane::sync_providers_from_config`, `NativeChatPane::new_chat`.
- **Calls**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1477), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-761), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-899)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-583)

<a id="fn-src-ui-native_chat-rs-clear_box-1628"></a>

#### `clear_box` — `private` ([L1628–L1632](../../../../src/hyprpilot/ui/native_chat.rs.html#1628))

```rust,ignore
fn clear_box(container: &gtk4::Box)
```

- **What it does**: Executes `clear box`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-899), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-1220)

### Unit / Integration Tests

<a id="fn-src-ui-native_chat-rs-rfc3339_local-1639"></a>
- **`rfc3339_local`** ([L1639–L1645](../../../../src/hyprpilot/ui/native_chat.rs.html#1639)) — Automated test verifying: rfc3339 local. Exercises: *self-contained*
<a id="fn-src-ui-native_chat-rs-recency_groups_follow_local_calendar_days-1648"></a>
- **`recency_groups_follow_local_calendar_days`** ([L1648–L1665](../../../../src/hyprpilot/ui/native_chat.rs.html#1648)) — Automated test verifying: recency groups follow local calendar days. Exercises: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-48)
<a id="fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-1668"></a>
- **`missing_or_bad_timestamps_are_grouped_as_older`** ([L1668–L1673](../../../../src/hyprpilot/ui/native_chat.rs.html#1668)) — Automated test verifying: missing or bad timestamps are grouped as older. Exercises: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-48), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-63)
<a id="fn-src-ui-native_chat-rs-short_timestamps_use_time_today_and_dates_later-1676"></a>
- **`short_timestamps_use_time_today_and_dates_later`** ([L1676–L1690](../../../../src/hyprpilot/ui/native_chat.rs.html#1676)) — Automated test verifying: short timestamps use time today and dates later. Exercises: [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-63)

<a id="file-src-ui-markdown_gtk-rs"></a>

## File: `src/ui/markdown_gtk.rs` (571 lines) — [View Full Source](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)

### Data Structures, Enums & Constants

- **`type PreviewCallback`** (`pub`, [L9–L9](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#9))
- **`enum MdBlock`** (`pub`, [L12–L20](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#12))
  - *Variants*: `Heading`, `Paragraph`, `ListItem`, `Blockquote`, `Code`, `Table`, `Rule`
- **`enum ListState`** (`private`, [L22–L25](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#22))
  - *Variants*: `Unordered`, `Ordered`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-27"></a>

#### `parse_markdown_blocks` — `pub` ([L27–L373](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#27))

```rust,ignore
pub fn parse_markdown_blocks(input: &str) -> Vec<MdBlock>
```

- **What it does**: Parses input into structured types for `parse markdown blocks`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-379), [`[test] parses_headings_lists_code_quotes_tables_and_escapes_xml`](#fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-560), [`[test] chat_history_regenerate_and_markdown_pipeline`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-221)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets-375"></a>

#### `render_markdown_widgets` — `pub` ([L375–L377](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#375))

```rust,ignore
pub fn render_markdown_widgets(container: &gtk4::Box, content: &str)
```

- **What it does**: Renders `render markdown widgets`; calls `render_markdown_widgets_with_preview`.
- **Calls**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-379)
- **Called by**: [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-627)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-379"></a>

#### `render_markdown_widgets_with_preview` — `pub` ([L379–L455](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#379))

```rust,ignore
pub fn render_markdown_widgets_with_preview( container: &gtk4::Box, content: &str, on_preview: Option<PreviewCallback>, )
```

- **What it does**: Renders `render markdown widgets with preview`; calls `parse_markdown_blocks`, `build_code_card`, `build_table_card`.
- **Calls**: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-27), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-466), [`build_table_card`](#fn-src-ui-markdown_gtk-rs-build_table_card-519)
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1477), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-375)

<a id="fn-src-ui-markdown_gtk-rs-preview_kind_for_lang-457"></a>

#### `preview_kind_for_lang` — `private` ([L457–L464](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#457))

```rust,ignore
fn preview_kind_for_lang(lang: &str) -> Option<PreviewKind>
```

- **What it does**: Executes `preview kind for lang`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-466)

<a id="fn-src-ui-markdown_gtk-rs-build_code_card-466"></a>

#### `build_code_card` — `private` ([L466–L517](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#466))

```rust,ignore
fn build_code_card(lang: &str, code: &str, on_preview: Option<PreviewCallback>) -> gtk4::Box
```

- **What it does**: Constructs and wires `build code card`; calls `preview_kind_for_lang`, `copy_to_clipboard`.
- **Calls**: [`preview_kind_for_lang`](#fn-src-ui-markdown_gtk-rs-preview_kind_for_lang-457), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-48)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-379)

<a id="fn-src-ui-markdown_gtk-rs-build_table_card-519"></a>

#### `build_table_card` — `private` ([L519–L553](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#519))

```rust,ignore
fn build_table_card(headers: &[String], rows: &[Vec<String>]) -> gtk4::Frame
```

- **What it does**: Constructs and wires `build table card`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-379)

### Unit / Integration Tests

<a id="fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-560"></a>
- **`parses_headings_lists_code_quotes_tables_and_escapes_xml`** ([L560–L570](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#560)) — Automated test verifying: parses headings lists code quotes tables and escapes xml. Exercises: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-27)

<a id="file-src-ui-preview-rs"></a>

## File: `src/ui/preview.rs` (741 lines) — [View Full Source](../../../../src/hyprpilot/ui/preview.rs.html)

### Data Structures, Enums & Constants

- **`struct PreviewPane`** (`pub`, [L17–L20](../../../../src/hyprpilot/ui/preview.rs.html#17))
  - *Fields*: `root: gtk4::Box`, `state: Rc<RefCell<PreviewState>>`
- **`struct PreviewState`** (`private`, [L22–L46](../../../../src/hyprpilot/ui/preview.rs.html#22))
  - *Fields*: `path_entry: gtk4::Entry`, `mode_badge: gtk4::Label`, `stack: gtk4::Stack`, `pdf_bar: gtk4::Box`, `pdf_prev_btn: gtk4::Button`, `pdf_page_lbl: gtk4::Label`, `pdf_next_btn: gtk4::Button`, `pdf_text_btn: gtk4::ToggleButton`, `picture: gtk4::Picture`, `md_box: gtk4::Box`, `text_view: gtk4::TextView`, `status_lbl: gtk4::Label`, `web_container: gtk4::Box`, `webview: Option<webkit6::WebView>`, `current_pdf: Option<PathBuf>`, `pdf_page: u32`, `pdf_total: u32`, `pdf_dpi: u32`, `render_gen: u64`, `copy_text_btn: gtk4::Button`, `on_close: Option<Box<dyn Fn()>>`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-preview-rs-previewpane-new-49"></a>

#### `PreviewPane::new` — `pub` ([L49–L292](../../../../src/hyprpilot/ui/preview.rs.html#49))

```rust,ignore
pub fn new(parent_window: Option<gtk4::Window>) -> Self
```

- **What it does**: Constructs a new instance `new` on `PreviewPane`; calls `NativeChatPane::wire_signals`.
- **Calls**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-631)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-583)

<a id="fn-src-ui-preview-rs-previewpane-set_on_close-294"></a>

#### `PreviewPane::set_on_close` — `pub` ([L294–L296](../../../../src/hyprpilot/ui/preview.rs.html#294))

```rust,ignore
pub fn set_on_close(&self, cb: impl Fn() + 'static)
```

- **What it does**: Executes `set on close` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-preview-rs-previewpane-wire_signals-299"></a>

#### `PreviewPane::wire_signals` — `private` ([L299–L392](../../../../src/hyprpilot/ui/preview.rs.html#299))

```rust,ignore
fn wire_signals( &self, parent_window: Option<gtk4::Window>, open_btn: gtk4::Button, path_entry: gtk4::Entry, go_btn: gtk4::Button, close_btn: gtk4::Button, pdf_prev_btn: gtk4::Button, pdf_next_btn: gtk4::Button, pdf_zoom_out: gtk4::Button, pdf_zoom_in: gtk4::Button, pdf_text_btn: gtk4::ToggleButton, copy_text_btn: gtk4::Button, )
```

- **What it does**: Executes `wire signals` on `PreviewPane`; calls `PreviewPane::open_file`, `PreviewPane::step_pdf_page`, `PreviewPane::adjust_pdf_dpi`, `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-540), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-552), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-48)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-preview-rs-previewpane-next_gen-394"></a>

#### `PreviewPane::next_gen` — `private` ([L394–L399](../../../../src/hyprpilot/ui/preview.rs.html#394))

```rust,ignore
fn next_gen(&self) -> u64
```

- **What it does**: Executes `next gen` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-514), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560)

<a id="fn-src-ui-preview-rs-previewpane-open_file-401"></a>

#### `PreviewPane::open_file` — `pub` ([L401–L512](../../../../src/hyprpilot/ui/preview.rs.html#401))

```rust,ignore
pub fn open_file(&self, path: &Path)
```

- **What it does**: Opens modal/resource for `open file` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::show_error`, `PreviewPane::load_web_uri`, `PreviewPane::show_info`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-394), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-653), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-680), [`PreviewPane::show_info`](#fn-src-ui-preview-rs-previewpane-show_info-645), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-694), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-627), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-639), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-173), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-514), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-299)

<a id="fn-src-ui-preview-rs-previewpane-preview_inline-514"></a>

#### `PreviewPane::preview_inline` — `pub` ([L514–L538](../../../../src/hyprpilot/ui/preview.rs.html#514))

```rust,ignore
pub fn preview_inline(&self, kind: PreviewKind, title: &str, content: &str)
```

- **What it does**: Executes `preview inline` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::load_web_html`, `PreviewPane::render_markdown`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-394), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-694), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-627), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-639), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-173)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-708)

<a id="fn-src-ui-preview-rs-previewpane-step_pdf_page-540"></a>

#### `PreviewPane::step_pdf_page` — `private` ([L540–L550](../../../../src/hyprpilot/ui/preview.rs.html#540))

```rust,ignore
fn step_pdf_page(&self, delta: i32)
```

- **What it does**: Executes `step pdf page` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-299)

<a id="fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-552"></a>

#### `PreviewPane::adjust_pdf_dpi` — `private` ([L552–L558](../../../../src/hyprpilot/ui/preview.rs.html#552))

```rust,ignore
fn adjust_pdf_dpi(&self, delta: i32)
```

- **What it does**: Executes `adjust pdf dpi` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-299)

<a id="fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560"></a>

#### `PreviewPane::refresh_current_pdf` — `private` ([L560–L625](../../../../src/hyprpilot/ui/preview.rs.html#560))

```rust,ignore
fn refresh_current_pdf(&self)
```

- **What it does**: Rebuilds/refreshes `refresh current pdf` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::show_info`, `PreviewPane::render_plain_text`, `PreviewPane::show_error`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-394), [`PreviewPane::show_info`](#fn-src-ui-preview-rs-previewpane-show_info-645), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-639), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-653), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-155), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-255), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-81)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-299), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-540), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-552)

<a id="fn-src-ui-preview-rs-previewpane-render_markdown-627"></a>

#### `PreviewPane::render_markdown` — `private` ([L627–L637](../../../../src/hyprpilot/ui/preview.rs.html#627))

```rust,ignore
fn render_markdown(&self, md: &str)
```

- **What it does**: Renders `render markdown` on `PreviewPane`; calls `render_markdown_widgets`.
- **Calls**: [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-375)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-514)

<a id="fn-src-ui-preview-rs-previewpane-render_plain_text-639"></a>

#### `PreviewPane::render_plain_text` — `private` ([L639–L643](../../../../src/hyprpilot/ui/preview.rs.html#639))

```rust,ignore
fn render_plain_text(&self, txt: &str)
```

- **What it does**: Renders `render plain text` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-514), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-694)

<a id="fn-src-ui-preview-rs-previewpane-show_info-645"></a>

#### `PreviewPane::show_info` — `private` ([L645–L651](../../../../src/hyprpilot/ui/preview.rs.html#645))

```rust,ignore
fn show_info(&self, msg: &str)
```

- **What it does**: Executes `show info` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560)

<a id="fn-src-ui-preview-rs-previewpane-show_error-653"></a>

#### `PreviewPane::show_error` — `private` ([L653–L659](../../../../src/hyprpilot/ui/preview.rs.html#653))

```rust,ignore
fn show_error(&self, msg: &str)
```

- **What it does**: Executes `show error` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-680)

<a id="fn-src-ui-preview-rs-previewpane-ensure_webview-662"></a>

#### `PreviewPane::ensure_webview` — `private` ([L662–L678](../../../../src/hyprpilot/ui/preview.rs.html#662))

```rust,ignore
fn ensure_webview(&self) -> webkit6::WebView
```

- **What it does**: Executes `ensure webview` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-680), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-694)

<a id="fn-src-ui-preview-rs-previewpane-load_web_uri-680"></a>

#### `PreviewPane::load_web_uri` — `private` ([L680–L692](../../../../src/hyprpilot/ui/preview.rs.html#680))

```rust,ignore
fn load_web_uri(&self, uri: &str)
```

- **What it does**: Loads persisted data for `load web uri` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::show_error`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-662), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-653)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401)

<a id="fn-src-ui-preview-rs-previewpane-load_web_html-694"></a>

#### `PreviewPane::load_web_html` — `private` ([L694–L706](../../../../src/hyprpilot/ui/preview.rs.html#694))

```rust,ignore
fn load_web_html(&self, html: &str)
```

- **What it does**: Loads persisted data for `load web html` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-662), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-639)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-514)

<a id="fn-src-ui-preview-rs-previewpane-self_test_preview-708"></a>

#### `PreviewPane::self_test_preview` — `pub` ([L708–L740](../../../../src/hyprpilot/ui/preview.rs.html#708))

```rust,ignore
pub fn self_test_preview(&self)
```

- **What it does**: Executes `self test preview` on `PreviewPane`; calls `PreviewPane::preview_inline`.
- **Calls**: [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-514)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-583)

<a id="file-src-ui-web_portal-rs"></a>

## File: `src/ui/web_portal.rs` (415 lines) — [View Full Source](../../../../src/hyprpilot/ui/web_portal.rs.html)

### Data Structures, Enums & Constants

- **`struct WebPortalPane`** (`pub`, [L9–L16](../../../../src/hyprpilot/ui/web_portal.rs.html#9))
  - *Fields*: `root: gtk4::Box`, `config: Rc<RefCell<AppConfig>>`, `inner: Rc<RefCell<PortalState>>`, `on_portal_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`
- **`struct PortalState`** (`private`, [L19–L30](../../../../src/hyprpilot/ui/web_portal.rs.html#19))
  - *Fields*: `session: webkit6::NetworkSession`, `stack: gtk4::Stack`, `views: HashMap<String, webkit6::WebView>`, `urls: HashMap<String, String>`, `buttons: HashMap<String, gtk4::ToggleButton>`, `tab_bar: gtk4::Box`, `active_id: String`, `url_label: gtk4::Label`, `load_spinner: gtk4::Spinner`, `syncing: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-web_portal-rs-webportalpane-new-33"></a>

#### `WebPortalPane::new` — `pub` ([L33–L214](../../../../src/hyprpilot/ui/web_portal.rs.html#33))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>) -> Self
```

- **What it does**: Constructs a new instance `new` on `WebPortalPane`; calls `WebPortalPane::rebuild_tabs`, `data_dir`, `copy_to_clipboard`.
- **Calls**: [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-235), [`data_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-data_dir-249), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-48)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-583)

<a id="fn-src-ui-web_portal-rs-webportalpane-set_on_portal_change-216"></a>

#### `WebPortalPane::set_on_portal_change` — `pub` ([L216–L225](../../../../src/hyprpilot/ui/web_portal.rs.html#216))

```rust,ignore
pub fn set_on_portal_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on portal change` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-227"></a>

#### `WebPortalPane::ensure_active_loaded` — `pub` ([L227–L233](../../../../src/hyprpilot/ui/web_portal.rs.html#227))

```rust,ignore
pub fn ensure_active_loaded(&self)
```

- **What it does**: Executes `ensure active loaded` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-235"></a>

#### `WebPortalPane::rebuild_tabs` — `pub` ([L235–L302](../../../../src/hyprpilot/ui/web_portal.rs.html#235))

```rust,ignore
pub fn rebuild_tabs(&self)
```

- **What it does**: Executes `rebuild tabs` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-583), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-33)

<a id="fn-src-ui-web_portal-rs-webportalpane-activate_portal-305"></a>

#### `WebPortalPane::activate_portal` — `private` ([L305–L404](../../../../src/hyprpilot/ui/web_portal.rs.html#305))

```rust,ignore
fn activate_portal( inner: &Rc<RefCell<PortalState>>, config: &Rc<RefCell<AppConfig>>, on_portal_change: &Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>, id: &str, )
```

- **What it does**: Executes `activate portal` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-portalstate-current_view-409"></a>

#### `PortalState::current_view` — `private` ([L409–L411](../../../../src/hyprpilot/ui/web_portal.rs.html#409))

```rust,ignore
fn current_view(&self) -> Option<&webkit6::WebView>
```

- **What it does**: Executes `current view` on `PortalState`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-_keep_portal_entry_used-415"></a>

#### `_keep_portal_entry_used` — `private` ([L415–L415](../../../../src/hyprpilot/ui/web_portal.rs.html#415))

```rust,ignore
fn _keep_portal_entry_used(_: PortalEntry)
```

- **What it does**: Executes ` keep portal entry used`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="file-src-ui-settings-rs"></a>

## File: `src/ui/settings.rs` (1269 lines) — [View Full Source](../../../../src/hyprpilot/ui/settings.rs.html)

### Data Structures, Enums & Constants

- **`const HOTKEY_PRESETS`** (`private`, [L16–L16](../../../../src/hyprpilot/ui/settings.rs.html#16))
- **`enum RecordTarget`** (`private`, [L43–L47](../../../../src/hyprpilot/ui/settings.rs.html#43))
  - *Variants*: `None`, `Gui`, `Tui`
- **`type RecordedCb`** (`private`, [L139–L139](../../../../src/hyprpilot/ui/settings.rs.html#139))

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-settings-rs-settings_dialog_open-38"></a>

#### `settings_dialog_open` — `pub` ([L38–L40](../../../../src/hyprpilot/ui/settings.rs.html#38))

```rust,ignore
pub fn settings_dialog_open() -> bool
```

- **What it does**: Whether the Settings dialog is currently open on the GTK main thread. While it is open, the dialog's in-memory `AppConfig` holds edits that are only written to disk when the dialog closes. Callers that would otherwise reload `config.toml` into the shared config (e.g. on every daemon `GlobalSnapshot`) must skip that reload, or the unsaved edits are silently discarded.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-832)

<a id="fn-src-ui-settings-rs-show_settings_dialog-49"></a>

#### `show_settings_dialog` — `pub` ([L49–L137](../../../../src/hyprpilot/ui/settings.rs.html#49))

```rust,ignore
pub fn show_settings_dialog<F>( parent: &adw::ApplicationWindow, config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: F, ) where F: Fn(&AppConfig) + 'static,
```

- **What it does**: Executes `show settings dialog`; calls `AppConfig::save`, `build_general_page`, `build_providers_page`, `build_portals_page`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-412), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-141), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-483), [`build_portals_page`](#fn-src-ui-settings-rs-build_portals_page-994), [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1185), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-361)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-583)

<a id="fn-src-ui-settings-rs-build_general_page-141"></a>

#### `build_general_page` — `private` ([L141–L481](../../../../src/hyprpilot/ui/settings.rs.html#141))

```rust,ignore
fn build_general_page( config: Rc<RefCell<AppConfig>>, recording: Rc<Cell<RecordTarget>>, ) -> (adw::PreferencesPage, RecordedCb)
```

- **What it does**: Constructs and wires `build general page`; calls `build_hotkey_selector_row`, `format_hyprland_hotkey`, `update_hotkey_row_widgets`, `sync_hyprland_config`.
- **Calls**: [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-1150), [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-524), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-1176), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-624), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-18)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-49)

<a id="fn-src-ui-settings-rs-build_providers_page-483"></a>

#### `build_providers_page` — `private` ([L483–L992](../../../../src/hyprpilot/ui/settings.rs.html#483))

```rust,ignore
fn build_providers_page( config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build providers page`; calls `AppConfig::save`, `auth_to_idx`, `idx_to_auth`, `parse_headers`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-412), [`auth_to_idx`](#fn-src-ui-settings-rs-auth_to_idx-1118), [`idx_to_auth`](#fn-src-ui-settings-rs-idx_to_auth-1127), [`parse_headers`](#fn-src-ui-settings-rs-parse_headers-1136), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-49)

<a id="fn-src-ui-settings-rs-build_portals_page-994"></a>

#### `build_portals_page` — `private` ([L994–L1116](../../../../src/hyprpilot/ui/settings.rs.html#994))

```rust,ignore
fn build_portals_page( config: Rc<RefCell<AppConfig>>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build portals page`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-412)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-49)

<a id="fn-src-ui-settings-rs-auth_to_idx-1118"></a>

#### `auth_to_idx` — `private` ([L1118–L1125](../../../../src/hyprpilot/ui/settings.rs.html#1118))

```rust,ignore
fn auth_to_idx(mode: &AuthMode) -> u32
```

- **What it does**: Executes `auth to idx`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-483)

<a id="fn-src-ui-settings-rs-idx_to_auth-1127"></a>

#### `idx_to_auth` — `private` ([L1127–L1134](../../../../src/hyprpilot/ui/settings.rs.html#1127))

```rust,ignore
fn idx_to_auth(idx: u32) -> AuthMode
```

- **What it does**: Executes `idx to auth`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-483)

<a id="fn-src-ui-settings-rs-parse_headers-1136"></a>

#### `parse_headers` — `private` ([L1136–L1148](../../../../src/hyprpilot/ui/settings.rs.html#1136))

```rust,ignore
fn parse_headers(raw: &str) -> BTreeMap<String, String>
```

- **What it does**: Parses input into structured types for `parse headers`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-483)

<a id="fn-src-ui-settings-rs-build_hotkey_selector_row-1150"></a>

#### `build_hotkey_selector_row` — `private` ([L1150–L1174](../../../../src/hyprpilot/ui/settings.rs.html#1150))

```rust,ignore
fn build_hotkey_selector_row( title: &str, initial_hotkey: &str, ) -> (adw::ActionRow, gtk4::DropDown, gtk4::ToggleButton)
```

- **What it does**: Constructs and wires `build hotkey selector row`; calls `format_hyprland_hotkey`, `update_hotkey_row_widgets`.
- **Calls**: [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-524), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-1176)
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-141)

<a id="fn-src-ui-settings-rs-update_hotkey_row_widgets-1176"></a>

#### `update_hotkey_row_widgets` — `private` ([L1176–L1183](../../../../src/hyprpilot/ui/settings.rs.html#1176))

```rust,ignore
fn update_hotkey_row_widgets(row: &adw::ActionRow, dd: &gtk4::DropDown, norm_hotkey: &str)
```

- **What it does**: Executes `update hotkey row widgets`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-141), [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-1150)

<a id="fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1185"></a>

#### `gdk_event_to_hyprland_combo` — `private` ([L1185–L1244](../../../../src/hyprpilot/ui/settings.rs.html#1185))

```rust,ignore
fn gdk_event_to_hyprland_combo( key: gtk4::gdk::Key, mods: gtk4::gdk::ModifierType, ) -> Option<String>
```

- **What it does**: Executes `gdk event to hyprland combo`.
- **Calls**: *none (leaf)*
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-49), [`[test] converts_gdk_combo_to_hyprland_format`](#fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1252)

### Unit / Integration Tests

<a id="fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1252"></a>
- **`converts_gdk_combo_to_hyprland_format`** ([L1252–L1268](../../../../src/hyprpilot/ui/settings.rs.html#1252)) — Automated test verifying: converts gdk combo to hyprland format. Exercises: [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1185)

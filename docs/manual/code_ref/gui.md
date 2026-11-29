# Code Reference: GTK4 / Libadwaita GUI & Web Portals

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/main.rs`](#file-src-main-rs) ([src](../../../../src/hyprpilot_bin/main.rs.html)) | 110 | 0 | 1 | 0 |
| [`src/ui/mod.rs`](#file-src-ui-mod-rs) ([src](../../../../src/hyprpilot/ui/mod.rs.html)) | 68 | 2 | 3 | 0 |
| [`src/ui/window.rs`](#file-src-ui-window-rs) ([src](../../../../src/hyprpilot/ui/window.rs.html)) | 609 | 0 | 8 | 0 |
| [`src/ui/native_chat.rs`](#file-src-ui-native_chat-rs) ([src](../../../../src/hyprpilot/ui/native_chat.rs.html)) | 1473 | 3 | 37 | 0 |
| [`src/ui/markdown_gtk.rs`](#file-src-ui-markdown_gtk-rs) ([src](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 571 | 3 | 6 | 1 |
| [`src/ui/preview.rs`](#file-src-ui-preview-rs) ([src](../../../../src/hyprpilot/ui/preview.rs.html)) | 741 | 2 | 17 | 0 |
| [`src/ui/web_portal.rs`](#file-src-ui-web_portal-rs) ([src](../../../../src/hyprpilot/ui/web_portal.rs.html)) | 415 | 2 | 7 | 0 |
| [`src/ui/settings.rs`](#file-src-ui-settings-rs) ([src](../../../../src/hyprpilot/ui/settings.rs.html)) | 1252 | 3 | 10 | 1 |

<a id="file-src-main-rs"></a>

## File: `src/main.rs` (110 lines) — [View Full Source](../../../../src/hyprpilot_bin/main.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-main-rs-main-18"></a>

#### `main` — `private` ([L18–L110](../../../../src/hyprpilot_bin/main.rs.html#18))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`, `load_css`, `run_gui_self_test`, `send_ipc_command`.
- **Calls**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-500), [`load_css`](#fn-src-ui-mod-rs-load_css-28), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-565), [`send_ipc_command`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-send_ipc_command-257), [`restore_geometry_when_mapped`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-291), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-348), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-624), [`toggle_or_launch`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_or_launch-348), [`hide_window`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-hide_window-283), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-25)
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
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-124)

<a id="fn-src-ui-mod-rs-load_css-28"></a>

#### `load_css` — `pub` ([L28–L46](../../../../src/hyprpilot/ui/mod.rs.html#28))

```rust,ignore
pub fn load_css()
```

- **What it does**: Loads persisted data for `load css`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-18)

<a id="fn-src-ui-mod-rs-copy_to_clipboard-48"></a>

#### `copy_to_clipboard` — `pub` ([L48–L68](../../../../src/hyprpilot/ui/mod.rs.html#48))

```rust,ignore
pub fn copy_to_clipboard(text: &str)
```

- **What it does**: Executes `copy to clipboard`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1318), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-466), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-299), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-33)

<a id="file-src-ui-window-rs"></a>

## File: `src/ui/window.rs` (609 lines) — [View Full Source](../../../../src/hyprpilot/ui/window.rs.html)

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
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-18)

<a id="fn-src-ui-window-rs-build_main_window_inner-32"></a>

#### `build_main_window_inner` — `private` ([L32–L473](../../../../src/hyprpilot/ui/window.rs.html#32))

```rust,ignore
fn build_main_window_inner( app: &adw::Application, enable_ipc: bool, initial_preview: Option<&str>, ) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window inner`; calls `PreviewPane::set_on_close`, `PreviewPane::open_file`, `WebPortalPane::ensure_active_loaded`, `NativeChatPane::set_on_preview`.
- **Calls**: [`PreviewPane::set_on_close`](#fn-src-ui-preview-rs-previewpane-set_on_close-294), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`WebPortalPane::ensure_active_loaded`](#fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-227), [`NativeChatPane::set_on_preview`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-477), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-514), [`NativeChatPane::set_on_title_change`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-473), [`WebPortalPane::set_on_portal_change`](#fn-src-ui-web_portal-rs-webportalpane-set_on_portal_change-216), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-494), [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-481), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-646), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-654), [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-486), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-235), [`NativeChatPane::focus_search`](#fn-src-ui-native_chat-rs-nativechatpane-focus_search-650), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-788), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-348), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-18), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-74), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-33), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-49), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-496), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-475), [`toggle_fullscreen`](#fn-src-ui-window-rs-toggle_fullscreen-557), [`quit_app`](#fn-src-ui-window-rs-quit_app-491), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)
- **Called by**: [`build_main_window`](#fn-src-ui-window-rs-build_main_window-21), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-25), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-565)

<a id="fn-src-ui-window-rs-hide_to_background-475"></a>

#### `hide_to_background` — `private` ([L475–L489](../../../../src/hyprpilot/ui/window.rs.html#475))

```rust,ignore
fn hide_to_background(win: &adw::ApplicationWindow, app: &adw::Application)
```

- **What it does**: Executes `hide to background`; calls `snapshot_and_save_geometry`.
- **Calls**: [`snapshot_and_save_geometry`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-266)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-496)

<a id="fn-src-ui-window-rs-quit_app-491"></a>

#### `quit_app` — `private` ([L491–L494](../../../../src/hyprpilot/ui/window.rs.html#491))

```rust,ignore
fn quit_app(app: &adw::Application)
```

- **What it does**: Executes `quit app`; calls `socket_path`.
- **Calls**: [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-261)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-496)

<a id="fn-src-ui-window-rs-start_ipc_server-496"></a>

#### `start_ipc_server` — `private` ([L496–L555](../../../../src/hyprpilot/ui/window.rs.html#496))

```rust,ignore
fn start_ipc_server( win: adw::ApplicationWindow, app: adw::Application, preview_pane: Rc<PreviewPane>, set_preview_open: Rc<dyn Fn(bool)>, )
```

- **What it does**: Executes `start ipc server`; calls `PreviewPane::open_file`, `socket_path`, `expand_user_path`, `hide_to_background`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-401), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-261), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-475), [`quit_app`](#fn-src-ui-window-rs-quit_app-491)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-window-rs-toggle_fullscreen-557"></a>

#### `toggle_fullscreen` — `private` ([L557–L563](../../../../src/hyprpilot/ui/window.rs.html#557))

```rust,ignore
fn toggle_fullscreen(win: &adw::ApplicationWindow)
```

- **What it does**: Toggles state for `toggle fullscreen`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-window-rs-run_gui_self_test-565"></a>

#### `run_gui_self_test` — `pub` ([L565–L609](../../../../src/hyprpilot/ui/window.rs.html#565))

```rust,ignore
pub fn run_gui_self_test(app: &adw::Application)
```

- **What it does**: Executes `run gui self test`; calls `PreviewPane::self_test_preview`, `NativeChatPane::self_test_render_and_reset`, `NativeChatPane::sync_providers_from_config`, `WebPortalPane::rebuild_tabs`.
- **Calls**: [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-708), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1436), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-654), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-235), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-348), [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-49), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-74), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-33), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-18)

<a id="file-src-ui-native_chat-rs"></a>

## File: `src/ui/native_chat.rs` (1473 lines) — [View Full Source](../../../../src/hyprpilot/ui/native_chat.rs.html)

### Data Structures, Enums & Constants

- **`const QUICK_SUGGESTIONS`** (`private`, [L21–L21](../../../../src/hyprpilot/ui/native_chat.rs.html#21))
- **`struct NativeChatPane`** (`pub`, [L29–L37](../../../../src/hyprpilot/ui/native_chat.rs.html#29))
  - *Fields*: `root: gtk4::Box`, `sidebar: gtk4::Box`, `state: Rc<RefCell<ChatState>>`, `config: Rc<RefCell<AppConfig>>`, `on_title_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`, `on_preview: Rc<RefCell<Option<PreviewCallback>>>`, `on_bg_activity: Rc<RefCell<Option<Rc<dyn Fn(usize)>>>>`
- **`struct ChatState`** (`private`, [L39–L67](../../../../src/hyprpilot/ui/native_chat.rs.html#39))
  - *Fields*: `daemon: Option<DaemonHandle>`, `db_search: Option<HistoryDb>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `current_streaming: bool`, `pending_send: bool`, `live_text: String`, `live_label: Option<gtk4::Label>`, `syncing: bool`, `w_badge: gtk4::Label`, `history_list: gtk4::ListBox`, `search_entry: gtk4::SearchEntry`, `content_stack: gtk4::Stack`, `msg_box: gtk4::Box`, `scrolled: gtk4::ScrolledWindow`, `composer: gtk4::TextView`, `send_btn: gtk4::Button`, `stop_btn: gtk4::Button`, `fetch_models_btn: gtk4::Button`, `provider_dropdown: gtk4::DropDown`, `provider_ids: Vec<String>`, `model_dropdown: gtk4::DropDown`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new-70"></a>

#### `NativeChatPane::new` — `pub` ([L70–L72](../../../../src/hyprpilot/ui/native_chat.rs.html#70))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>) -> Self
```

- **What it does**: Constructs a new instance `new` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-74"></a>

#### `NativeChatPane::new_with_sync` — `pub` ([L74–L388](../../../../src/hyprpilot/ui/native_chat.rs.html#74))

```rust,ignore
pub fn new_with_sync( config: Rc<RefCell<AppConfig>>, _runtime: Rc<Runtime>, enable_daemon: bool, ) -> Self
```

- **What it does**: Constructs a new instance `new with sync` on `NativeChatPane`; calls `NativeChatPane::sync_providers_from_config`, `NativeChatPane::refresh_history`, `NativeChatPane::wire_signals`, `NativeChatPane::attach_daemon_receiver`.
- **Calls**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-654), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-826), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-524), [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-390), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-34), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1336)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-565)

<a id="fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-390"></a>

#### `NativeChatPane::attach_daemon_receiver` — `private` ([L390–L412](../../../../src/hyprpilot/ui/native_chat.rs.html#390))

```rust,ignore
fn attach_daemon_receiver( &self, mut rx: tokio::sync::mpsc::UnboundedReceiver<DaemonEvent>, )
```

- **What it does**: Executes `attach daemon receiver` on `NativeChatPane`; calls `NativeChatPane::handle_daemon_event`, `NativeChatPane::schedule_daemon_reconnect`.
- **Calls**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1065), [`NativeChatPane::schedule_daemon_reconnect`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_daemon_reconnect-414)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-74), [`NativeChatPane::schedule_daemon_reconnect`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_daemon_reconnect-414)

<a id="fn-src-ui-native_chat-rs-nativechatpane-schedule_daemon_reconnect-414"></a>

#### `NativeChatPane::schedule_daemon_reconnect` — `private` ([L414–L471](../../../../src/hyprpilot/ui/native_chat.rs.html#414))

```rust,ignore
fn schedule_daemon_reconnect(&self)
```

- **What it does**: Executes `schedule daemon reconnect` on `NativeChatPane`; calls `NativeChatPane::attach_daemon_receiver`, `connect_or_spawn_daemon`.
- **Calls**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-390), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1336)
- **Called by**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-390)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-473"></a>

#### `NativeChatPane::set_on_title_change` — `pub` ([L473–L475](../../../../src/hyprpilot/ui/native_chat.rs.html#473))

```rust,ignore
pub fn set_on_title_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on title change` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-477"></a>

#### `NativeChatPane::set_on_preview` — `pub` ([L477–L479](../../../../src/hyprpilot/ui/native_chat.rs.html#477))

```rust,ignore
pub fn set_on_preview<F: Fn(PreviewKind, String, String) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on preview` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-481"></a>

#### `NativeChatPane::set_on_bg_activity` — `pub` ([L481–L484](../../../../src/hyprpilot/ui/native_chat.rs.html#481))

```rust,ignore
pub fn set_on_bg_activity<F: Fn(usize) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on bg activity` on `NativeChatPane`; calls `NativeChatPane::emit_bg_activity`.
- **Calls**: [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-504)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-486"></a>

#### `NativeChatPane::notify_config_reloaded` — `pub` ([L486–L488](../../../../src/hyprpilot/ui/native_chat.rs.html#486))

```rust,ignore
pub fn notify_config_reloaded(&self)
```

- **What it does**: Executes `notify config reloaded` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-490"></a>

#### `NativeChatPane::send_daemon_cmd` — `pub` ([L490–L492](../../../../src/hyprpilot/ui/native_chat.rs.html#490))

```rust,ignore
pub fn send_daemon_cmd(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon cmd` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-494"></a>

#### `NativeChatPane::select_active_portal` — `pub` ([L494–L496](../../../../src/hyprpilot/ui/native_chat.rs.html#494))

```rust,ignore
pub fn select_active_portal(&self, id: &str)
```

- **What it does**: Executes `select active portal` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498"></a>

#### `NativeChatPane::send_daemon` — `private` ([L498–L502](../../../../src/hyprpilot/ui/native_chat.rs.html#498))

```rust,ignore
fn send_daemon(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-486), [`NativeChatPane::send_daemon_cmd`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-490), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-494), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-524), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-778), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-788), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-817), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-968), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-981), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1030), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-1050)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-504"></a>

#### `NativeChatPane::emit_bg_activity` — `private` ([L504–L515](../../../../src/hyprpilot/ui/native_chat.rs.html#504))

```rust,ignore
fn emit_bg_activity(&self)
```

- **What it does**: Executes `emit bg activity` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-481), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-826)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_title-517"></a>

#### `NativeChatPane::emit_title` — `private` ([L517–L521](../../../../src/hyprpilot/ui/native_chat.rs.html#517))

```rust,ignore
fn emit_title(&self, title: &str)
```

- **What it does**: Executes `emit title` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-788), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-968), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1065)

<a id="fn-src-ui-native_chat-rs-nativechatpane-wire_signals-524"></a>

#### `NativeChatPane::wire_signals` — `private` ([L524–L644](../../../../src/hyprpilot/ui/native_chat.rs.html#524))

```rust,ignore
fn wire_signals( &self, new_chat_btn: gtk4::Button, search_entry: gtk4::SearchEntry, send_btn: gtk4::Button, stop_btn: gtk4::Button, composer: gtk4::TextView, placeholder_lbl: gtk4::Label, linux_btn: gtk4::ToggleButton, provider_dropdown: gtk4::DropDown, model_dropdown: gtk4::DropDown, fetch_models_btn: gtk4::Button, chip_buttons: Vec<(gtk4::Button, &'static str)>, )
```

- **What it does**: Executes `wire signals` on `NativeChatPane`; calls `NativeChatPane::new_chat`, `NativeChatPane::refresh_history`, `NativeChatPane::send_daemon`, `NativeChatPane::fetch_models_for_active`.
- **Calls**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-788), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-826), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-778), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-1003), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-817), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1030)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-74), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-49)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_input-646"></a>

#### `NativeChatPane::focus_input` — `pub` ([L646–L648](../../../../src/hyprpilot/ui/native_chat.rs.html#646))

```rust,ignore
pub fn focus_input(&self)
```

- **What it does**: Executes `focus input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-788), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-968)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_search-650"></a>

#### `NativeChatPane::focus_search` — `pub` ([L650–L652](../../../../src/hyprpilot/ui/native_chat.rs.html#650))

```rust,ignore
pub fn focus_search(&self)
```

- **What it does**: Executes `focus search` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-654"></a>

#### `NativeChatPane::sync_providers_from_config` — `pub` ([L654–L681](../../../../src/hyprpilot/ui/native_chat.rs.html#654))

```rust,ignore
pub fn sync_providers_from_config(&self)
```

- **What it does**: Synchronizes state for `sync providers from config` on `NativeChatPane`; calls `NativeChatPane::sync_models_from_active_provider`.
- **Calls**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-683)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-565), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-74), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1436)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-683"></a>

#### `NativeChatPane::sync_models_from_active_provider` — `private` ([L683–L699](../../../../src/hyprpilot/ui/native_chat.rs.html#683))

```rust,ignore
fn sync_models_from_active_provider(&self)
```

- **What it does**: Synchronizes state for `sync models from active provider` on `NativeChatPane`; calls `AppConfig::active_provider`, `NativeChatPane::apply_model_list`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-391), [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-701)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-654)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-701"></a>

#### `NativeChatPane::apply_model_list` — `private` ([L701–L723](../../../../src/hyprpilot/ui/native_chat.rs.html#701))

```rust,ignore
fn apply_model_list(&self, models: Vec<String>, active_model: &str)
```

- **What it does**: Executes `apply model list` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-683), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-725)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-725"></a>

#### `NativeChatPane::apply_global_state` — `private` ([L725–L776](../../../../src/hyprpilot/ui/native_chat.rs.html#725))

```rust,ignore
fn apply_global_state(&self, gs: GlobalState)
```

- **What it does**: Executes `apply global state` on `NativeChatPane`; calls `NativeChatPane::apply_model_list`, `NativeChatPane::refresh_history`, `AppConfig::load`.
- **Calls**: [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-701), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-826), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-348)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1065)

<a id="fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-778"></a>

#### `NativeChatPane::fetch_models_for_active` — `pub` ([L778–L786](../../../../src/hyprpilot/ui/native_chat.rs.html#778))

```rust,ignore
pub fn fetch_models_for_active(&self)
```

- **What it does**: Asynchronously fetches `fetch models for active` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-524)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_chat-788"></a>

#### `NativeChatPane::new_chat` — `pub` ([L788–L815](../../../../src/hyprpilot/ui/native_chat.rs.html#788))

```rust,ignore
pub fn new_chat(&self)
```

- **What it does**: Constructs a new instance `new chat` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`, `NativeChatPane::focus_input`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-517), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-826), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-646), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-1469)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-524), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1436)

<a id="fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-817"></a>

#### `NativeChatPane::stop_streaming` — `pub` ([L817–L824](../../../../src/hyprpilot/ui/native_chat.rs.html#817))

```rust,ignore
pub fn stop_streaming(&self)
```

- **What it does**: Executes `stop streaming` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-524)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_history-826"></a>

#### `NativeChatPane::refresh_history` — `private` ([L826–L966](../../../../src/hyprpilot/ui/native_chat.rs.html#826))

```rust,ignore
fn refresh_history(&self)
```

- **What it does**: Rebuilds/refreshes `refresh history` on `NativeChatPane`; calls `HistoryDb::list_conversations`, `NativeChatPane::emit_bg_activity`, `NativeChatPane::load_conversation`, `NativeChatPane::delete_conversation`.
- **Calls**: [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-189), [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-504), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-968), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-981)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-74), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-524), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-725), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-788), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-968), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1065)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_conversation-968"></a>

#### `NativeChatPane::load_conversation` — `private` ([L968–L979](../../../../src/hyprpilot/ui/native_chat.rs.html#968))

```rust,ignore
fn load_conversation(&self, id: i64, title: &str)
```

- **What it does**: Loads persisted data for `load conversation` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`, `NativeChatPane::focus_input`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-517), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-826), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-646)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-826)

<a id="fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-981"></a>

#### `NativeChatPane::delete_conversation` — `private` ([L981–L1001](../../../../src/hyprpilot/ui/native_chat.rs.html#981))

```rust,ignore
fn delete_conversation(&self, id: i64, title: &str)
```

- **What it does**: Deletes persisted record for `delete conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-826)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-1003"></a>

#### `NativeChatPane::send_current_prompt` — `private` ([L1003–L1028](../../../../src/hyprpilot/ui/native_chat.rs.html#1003))

```rust,ignore
fn send_current_prompt(&self)
```

- **What it does**: Serializes and transmits `send current prompt` on `NativeChatPane`; calls `NativeChatPane::send_prompt_text`.
- **Calls**: [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1030)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-524)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-1030"></a>

#### `NativeChatPane::send_prompt_text` — `private` ([L1030–L1048](../../../../src/hyprpilot/ui/native_chat.rs.html#1030))

```rust,ignore
fn send_prompt_text(&self, text: &str)
```

- **What it does**: Serializes and transmits `send prompt text` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-524), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-1003)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-1050"></a>

#### `NativeChatPane::regenerate_last` — `private` ([L1050–L1063](../../../../src/hyprpilot/ui/native_chat.rs.html#1050))

```rust,ignore
fn regenerate_last(&self)
```

- **What it does**: Executes `regenerate last` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-498)
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1318)

<a id="fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1065"></a>

#### `NativeChatPane::handle_daemon_event` — `private` ([L1065–L1273](../../../../src/hyprpilot/ui/native_chat.rs.html#1065))

```rust,ignore
fn handle_daemon_event(&self, ev: DaemonEvent)
```

- **What it does**: Dispatches and processes `handle daemon event` on `NativeChatPane`; calls `NativeChatPane::apply_global_state`, `NativeChatPane::emit_title`, `NativeChatPane::append_rendered_message`, `NativeChatPane::append_streaming_placeholder`.
- **Calls**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-725), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-517), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1318), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-1275), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-826), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-1416), [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-1424), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-1307), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-1469)
- **Called by**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-390)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-1275"></a>

#### `NativeChatPane::append_streaming_placeholder` — `private` ([L1275–L1305](../../../../src/hyprpilot/ui/native_chat.rs.html#1275))

```rust,ignore
fn append_streaming_placeholder(&self, provider_name: &str, model: &str) -> gtk4::Label
```

- **What it does**: Appends rendered widget/element for `append streaming placeholder` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1065)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-1307"></a>

#### `NativeChatPane::append_error_bubble` — `private` ([L1307–L1316](../../../../src/hyprpilot/ui/native_chat.rs.html#1307))

```rust,ignore
fn append_error_bubble(&self, msg: &str)
```

- **What it does**: Appends rendered widget/element for `append error bubble` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1065), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1318)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1318"></a>

#### `NativeChatPane::append_rendered_message` — `private` ([L1318–L1414](../../../../src/hyprpilot/ui/native_chat.rs.html#1318))

```rust,ignore
fn append_rendered_message( &self, role: &str, content: &str, model_badge: Option<&str>, stats: Option<&ResponseStats>, allow_regenerate: bool, )
```

- **What it does**: Appends rendered widget/element for `append rendered message` on `NativeChatPane`; calls `NativeChatPane::append_error_bubble`, `NativeChatPane::regenerate_last`, `ResponseStats::format_compact`, `copy_to_clipboard`.
- **Calls**: [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-1307), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-1050), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-86), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-48), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-379)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1065), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1436)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-1416"></a>

#### `NativeChatPane::scroll_to_bottom` — `pub` ([L1416–L1422](../../../../src/hyprpilot/ui/native_chat.rs.html#1416))

```rust,ignore
pub fn scroll_to_bottom(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1065)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-1424"></a>

#### `NativeChatPane::scroll_to_bottom_if_following` — `pub` ([L1424–L1434](../../../../src/hyprpilot/ui/native_chat.rs.html#1424))

```rust,ignore
pub fn scroll_to_bottom_if_following(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom if following` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1065)

<a id="fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1436"></a>

#### `NativeChatPane::self_test_render_and_reset` — `pub` ([L1436–L1466](../../../../src/hyprpilot/ui/native_chat.rs.html#1436))

```rust,ignore
pub fn self_test_render_and_reset(&self)
```

- **What it does**: Executes `self test render and reset` on `NativeChatPane`; calls `NativeChatPane::append_rendered_message`, `NativeChatPane::sync_providers_from_config`, `NativeChatPane::new_chat`.
- **Calls**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1318), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-654), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-788)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-565)

<a id="fn-src-ui-native_chat-rs-clear_box-1469"></a>

#### `clear_box` — `private` ([L1469–L1473](../../../../src/hyprpilot/ui/native_chat.rs.html#1469))

```rust,ignore
fn clear_box(container: &gtk4::Box)
```

- **What it does**: Executes `clear box`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-788), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-1065)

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
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1318), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-375)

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
- **Calls**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-524)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-565)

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
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-496), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-299)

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
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-565)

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
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-565)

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
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-565), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-33)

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

## File: `src/ui/settings.rs` (1252 lines) — [View Full Source](../../../../src/hyprpilot/ui/settings.rs.html)

### Data Structures, Enums & Constants

- **`const HOTKEY_PRESETS`** (`private`, [L16–L16](../../../../src/hyprpilot/ui/settings.rs.html#16))
- **`enum RecordTarget`** (`private`, [L29–L33](../../../../src/hyprpilot/ui/settings.rs.html#29))
  - *Variants*: `None`, `Gui`, `Tui`
- **`type RecordedCb`** (`private`, [L122–L122](../../../../src/hyprpilot/ui/settings.rs.html#122))

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-settings-rs-show_settings_dialog-35"></a>

#### `show_settings_dialog` — `pub` ([L35–L120](../../../../src/hyprpilot/ui/settings.rs.html#35))

```rust,ignore
pub fn show_settings_dialog<F>( parent: &adw::ApplicationWindow, config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: F, ) where F: Fn(&AppConfig) + 'static,
```

- **What it does**: Executes `show settings dialog`; calls `AppConfig::save`, `build_general_page`, `build_providers_page`, `build_portals_page`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-383), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-124), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-466), [`build_portals_page`](#fn-src-ui-settings-rs-build_portals_page-977), [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1168), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-348)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-565)

<a id="fn-src-ui-settings-rs-build_general_page-124"></a>

#### `build_general_page` — `private` ([L124–L464](../../../../src/hyprpilot/ui/settings.rs.html#124))

```rust,ignore
fn build_general_page( config: Rc<RefCell<AppConfig>>, recording: Rc<Cell<RecordTarget>>, ) -> (adw::PreferencesPage, RecordedCb)
```

- **What it does**: Constructs and wires `build general page`; calls `build_hotkey_selector_row`, `format_hyprland_hotkey`, `update_hotkey_row_widgets`, `sync_hyprland_config`.
- **Calls**: [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-1133), [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-459), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-1159), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-624), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-18)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)

<a id="fn-src-ui-settings-rs-build_providers_page-466"></a>

#### `build_providers_page` — `private` ([L466–L975](../../../../src/hyprpilot/ui/settings.rs.html#466))

```rust,ignore
fn build_providers_page( config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build providers page`; calls `AppConfig::save`, `auth_to_idx`, `idx_to_auth`, `parse_headers`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-383), [`auth_to_idx`](#fn-src-ui-settings-rs-auth_to_idx-1101), [`idx_to_auth`](#fn-src-ui-settings-rs-idx_to_auth-1110), [`parse_headers`](#fn-src-ui-settings-rs-parse_headers-1119), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)

<a id="fn-src-ui-settings-rs-build_portals_page-977"></a>

#### `build_portals_page` — `private` ([L977–L1099](../../../../src/hyprpilot/ui/settings.rs.html#977))

```rust,ignore
fn build_portals_page( config: Rc<RefCell<AppConfig>>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build portals page`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-383)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)

<a id="fn-src-ui-settings-rs-auth_to_idx-1101"></a>

#### `auth_to_idx` — `private` ([L1101–L1108](../../../../src/hyprpilot/ui/settings.rs.html#1101))

```rust,ignore
fn auth_to_idx(mode: &AuthMode) -> u32
```

- **What it does**: Executes `auth to idx`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-466)

<a id="fn-src-ui-settings-rs-idx_to_auth-1110"></a>

#### `idx_to_auth` — `private` ([L1110–L1117](../../../../src/hyprpilot/ui/settings.rs.html#1110))

```rust,ignore
fn idx_to_auth(idx: u32) -> AuthMode
```

- **What it does**: Executes `idx to auth`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-466)

<a id="fn-src-ui-settings-rs-parse_headers-1119"></a>

#### `parse_headers` — `private` ([L1119–L1131](../../../../src/hyprpilot/ui/settings.rs.html#1119))

```rust,ignore
fn parse_headers(raw: &str) -> BTreeMap<String, String>
```

- **What it does**: Parses input into structured types for `parse headers`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-466)

<a id="fn-src-ui-settings-rs-build_hotkey_selector_row-1133"></a>

#### `build_hotkey_selector_row` — `private` ([L1133–L1157](../../../../src/hyprpilot/ui/settings.rs.html#1133))

```rust,ignore
fn build_hotkey_selector_row( title: &str, initial_hotkey: &str, ) -> (adw::ActionRow, gtk4::DropDown, gtk4::ToggleButton)
```

- **What it does**: Constructs and wires `build hotkey selector row`; calls `format_hyprland_hotkey`, `update_hotkey_row_widgets`.
- **Calls**: [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-459), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-1159)
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-124)

<a id="fn-src-ui-settings-rs-update_hotkey_row_widgets-1159"></a>

#### `update_hotkey_row_widgets` — `private` ([L1159–L1166](../../../../src/hyprpilot/ui/settings.rs.html#1159))

```rust,ignore
fn update_hotkey_row_widgets(row: &adw::ActionRow, dd: &gtk4::DropDown, norm_hotkey: &str)
```

- **What it does**: Executes `update hotkey row widgets`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-124), [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-1133)

<a id="fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1168"></a>

#### `gdk_event_to_hyprland_combo` — `private` ([L1168–L1227](../../../../src/hyprpilot/ui/settings.rs.html#1168))

```rust,ignore
fn gdk_event_to_hyprland_combo( key: gtk4::gdk::Key, mods: gtk4::gdk::ModifierType, ) -> Option<String>
```

- **What it does**: Executes `gdk event to hyprland combo`.
- **Calls**: *none (leaf)*
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35), [`[test] converts_gdk_combo_to_hyprland_format`](#fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1235)

### Unit / Integration Tests

<a id="fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1235"></a>
- **`converts_gdk_combo_to_hyprland_format`** ([L1235–L1251](../../../../src/hyprpilot/ui/settings.rs.html#1235)) — Automated test verifying: converts gdk combo to hyprland format. Exercises: [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1168)

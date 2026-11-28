# Code Reference: GTK4 / Libadwaita GUI & Web Portals

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/main.rs`](#file-src-main-rs) ([src](../../../../src/hyprpilot_bin/main.rs.html)) | 111 | 0 | 1 | 0 |
| [`src/ui/mod.rs`](#file-src-ui-mod-rs) ([src](../../../../src/hyprpilot/ui/mod.rs.html)) | 64 | 2 | 3 | 0 |
| [`src/ui/window.rs`](#file-src-ui-window-rs) ([src](../../../../src/hyprpilot/ui/window.rs.html)) | 590 | 0 | 8 | 0 |
| [`src/ui/native_chat.rs`](#file-src-ui-native_chat-rs) ([src](../../../../src/hyprpilot/ui/native_chat.rs.html)) | 1197 | 3 | 33 | 0 |
| [`src/ui/markdown_gtk.rs`](#file-src-ui-markdown_gtk-rs) ([src](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 554 | 3 | 6 | 1 |
| [`src/ui/preview.rs`](#file-src-ui-preview-rs) ([src](../../../../src/hyprpilot/ui/preview.rs.html)) | 581 | 2 | 15 | 0 |
| [`src/ui/web_portal.rs`](#file-src-ui-web_portal-rs) ([src](../../../../src/hyprpilot/ui/web_portal.rs.html)) | 319 | 2 | 6 | 0 |
| [`src/ui/settings.rs`](#file-src-ui-settings-rs) ([src](../../../../src/hyprpilot/ui/settings.rs.html)) | 1051 | 3 | 10 | 1 |

<a id="file-src-main-rs"></a>

## File: `src/main.rs` (111 lines) — [View Full Source](../../../../src/hyprpilot_bin/main.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-main-rs-main-18"></a>

#### `main` — `private` ([L18–L111](../../../../src/hyprpilot_bin/main.rs.html#18))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`, `load_css`, `run_gui_self_test`, `send_ipc_command`.
- **Calls**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-377), [`load_css`](#fn-src-ui-mod-rs-load_css-28), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-546), [`send_ipc_command`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-send_ipc_command-257), [`restore_geometry_when_mapped`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-291), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-624), [`toggle_or_launch`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_or_launch-348), [`hide_window`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-hide_window-283), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-261), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-25)
- **Called by**: *entry point / closure / external*

<a id="file-src-ui-mod-rs"></a>

## File: `src/ui/mod.rs` (64 lines) — [View Full Source](../../../../src/hyprpilot/ui/mod.rs.html)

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
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-118)

<a id="fn-src-ui-mod-rs-load_css-28"></a>

#### `load_css` — `pub` ([L28–L46](../../../../src/hyprpilot/ui/mod.rs.html#28))

```rust,ignore
pub fn load_css()
```

- **What it does**: Loads persisted data for `load css`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-18)

<a id="fn-src-ui-mod-rs-copy_to_clipboard-48"></a>

#### `copy_to_clipboard` — `pub` ([L48–L64](../../../../src/hyprpilot/ui/mod.rs.html#48))

```rust,ignore
pub fn copy_to_clipboard(text: &str)
```

- **What it does**: Executes `copy to clipboard`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1070), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-453), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-253)

<a id="file-src-ui-window-rs"></a>

## File: `src/ui/window.rs` (590 lines) — [View Full Source](../../../../src/hyprpilot/ui/window.rs.html)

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

#### `build_main_window_inner` — `private` ([L32–L456](../../../../src/hyprpilot/ui/window.rs.html#32))

```rust,ignore
fn build_main_window_inner( app: &adw::Application, enable_ipc: bool, initial_preview: Option<&str>, ) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window inner`; calls `PreviewPane::set_on_close`, `PreviewPane::open_file`, `WebPortalPane::ensure_active_loaded`, `NativeChatPane::set_on_preview`.
- **Calls**: [`PreviewPane::set_on_close`](#fn-src-ui-preview-rs-previewpane-set_on_close-248), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-343), [`WebPortalPane::ensure_active_loaded`](#fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-170), [`NativeChatPane::set_on_preview`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-365), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-402), [`NativeChatPane::set_on_title_change`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-361), [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-369), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-512), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-520), [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-374), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-178), [`NativeChatPane::focus_search`](#fn-src-ui-native_chat-rs-nativechatpane-focus_search-516), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-627), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-18), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-30), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-46), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-477), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-458), [`toggle_fullscreen`](#fn-src-ui-window-rs-toggle_fullscreen-538), [`quit_app`](#fn-src-ui-window-rs-quit_app-472), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)
- **Called by**: [`build_main_window`](#fn-src-ui-window-rs-build_main_window-21), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-25), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-546)

<a id="fn-src-ui-window-rs-hide_to_background-458"></a>

#### `hide_to_background` — `private` ([L458–L470](../../../../src/hyprpilot/ui/window.rs.html#458))

```rust,ignore
fn hide_to_background(win: &adw::ApplicationWindow, app: &adw::Application)
```

- **What it does**: Executes `hide to background`; calls `snapshot_and_save_geometry`.
- **Calls**: [`snapshot_and_save_geometry`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-266)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-477)

<a id="fn-src-ui-window-rs-quit_app-472"></a>

#### `quit_app` — `private` ([L472–L475](../../../../src/hyprpilot/ui/window.rs.html#472))

```rust,ignore
fn quit_app(app: &adw::Application)
```

- **What it does**: Executes `quit app`; calls `socket_path`.
- **Calls**: [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-261)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-477)

<a id="fn-src-ui-window-rs-start_ipc_server-477"></a>

#### `start_ipc_server` — `private` ([L477–L536](../../../../src/hyprpilot/ui/window.rs.html#477))

```rust,ignore
fn start_ipc_server( win: adw::ApplicationWindow, app: adw::Application, preview_pane: Rc<PreviewPane>, set_preview_open: Rc<dyn Fn(bool)>, )
```

- **What it does**: Executes `start ipc server`; calls `PreviewPane::open_file`, `socket_path`, `expand_user_path`, `hide_to_background`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-343), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-261), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-458), [`quit_app`](#fn-src-ui-window-rs-quit_app-472)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-window-rs-toggle_fullscreen-538"></a>

#### `toggle_fullscreen` — `private` ([L538–L544](../../../../src/hyprpilot/ui/window.rs.html#538))

```rust,ignore
fn toggle_fullscreen(win: &adw::ApplicationWindow)
```

- **What it does**: Toggles state for `toggle fullscreen`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-window-rs-run_gui_self_test-546"></a>

#### `run_gui_self_test` — `pub` ([L546–L590](../../../../src/hyprpilot/ui/window.rs.html#546))

```rust,ignore
pub fn run_gui_self_test(app: &adw::Application)
```

- **What it does**: Executes `run gui self test`; calls `PreviewPane::self_test_preview`, `NativeChatPane::self_test_render_and_reset`, `NativeChatPane::sync_providers_from_config`, `WebPortalPane::rebuild_tabs`.
- **Calls**: [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-548), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1161), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-520), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-178), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349), [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-46), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-30), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-18)

<a id="file-src-ui-native_chat-rs"></a>

## File: `src/ui/native_chat.rs` (1197 lines) — [View Full Source](../../../../src/hyprpilot/ui/native_chat.rs.html)

### Data Structures, Enums & Constants

- **`const QUICK_SUGGESTIONS`** (`private`, [L18–L18](../../../../src/hyprpilot/ui/native_chat.rs.html#18))
- **`struct NativeChatPane`** (`pub`, [L26–L34](../../../../src/hyprpilot/ui/native_chat.rs.html#26))
  - *Fields*: `root: gtk4::Box`, `sidebar: gtk4::Box`, `state: Rc<RefCell<ChatState>>`, `config: Rc<RefCell<AppConfig>>`, `on_title_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`, `on_preview: Rc<RefCell<Option<PreviewCallback>>>`, `on_bg_activity: Rc<RefCell<Option<Rc<dyn Fn(usize)>>>>`
- **`struct ChatState`** (`private`, [L36–L61](../../../../src/hyprpilot/ui/native_chat.rs.html#36))
  - *Fields*: `daemon: Option<DaemonHandle>`, `db_search: Option<HistoryDb>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `current_streaming: bool`, `live_text: String`, `live_label: Option<gtk4::Label>`, `syncing: bool`, `history_list: gtk4::ListBox`, `search_entry: gtk4::SearchEntry`, `content_stack: gtk4::Stack`, `msg_box: gtk4::Box`, `scrolled: gtk4::ScrolledWindow`, `composer: gtk4::TextView`, `send_btn: gtk4::Button`, `stop_btn: gtk4::Button`, `provider_dropdown: gtk4::DropDown`, `provider_ids: Vec<String>`, `model_dropdown: gtk4::DropDown`, `model_ids: Vec<String>`, `linux_btn: gtk4::ToggleButton`, `status_lbl: gtk4::Label`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new-64"></a>

#### `NativeChatPane::new` — `pub` ([L64–L66](../../../../src/hyprpilot/ui/native_chat.rs.html#64))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>) -> Self
```

- **What it does**: Constructs a new instance `new` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68"></a>

#### `NativeChatPane::new_with_sync` — `pub` ([L68–L359](../../../../src/hyprpilot/ui/native_chat.rs.html#68))

```rust,ignore
pub fn new_with_sync( config: Rc<RefCell<AppConfig>>, _runtime: Rc<Runtime>, enable_daemon: bool, ) -> Self
```

- **What it does**: Constructs a new instance `new with sync` on `NativeChatPane`; calls `NativeChatPane::sync_providers_from_config`, `NativeChatPane::refresh_history`, `NativeChatPane::wire_signals`, `NativeChatPane::handle_daemon_event`.
- **Calls**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-520), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-659), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-404), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-842), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-32), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1099)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-546)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-361"></a>

#### `NativeChatPane::set_on_title_change` — `pub` ([L361–L363](../../../../src/hyprpilot/ui/native_chat.rs.html#361))

```rust,ignore
pub fn set_on_title_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on title change` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-365"></a>

#### `NativeChatPane::set_on_preview` — `pub` ([L365–L367](../../../../src/hyprpilot/ui/native_chat.rs.html#365))

```rust,ignore
pub fn set_on_preview<F: Fn(PreviewKind, String, String) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on preview` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-369"></a>

#### `NativeChatPane::set_on_bg_activity` — `pub` ([L369–L372](../../../../src/hyprpilot/ui/native_chat.rs.html#369))

```rust,ignore
pub fn set_on_bg_activity<F: Fn(usize) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on bg activity` on `NativeChatPane`; calls `NativeChatPane::emit_bg_activity`.
- **Calls**: [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-384)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-374"></a>

#### `NativeChatPane::notify_config_reloaded` — `pub` ([L374–L376](../../../../src/hyprpilot/ui/native_chat.rs.html#374))

```rust,ignore
pub fn notify_config_reloaded(&self)
```

- **What it does**: Executes `notify config reloaded` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-378)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon-378"></a>

#### `NativeChatPane::send_daemon` — `private` ([L378–L382](../../../../src/hyprpilot/ui/native_chat.rs.html#378))

```rust,ignore
fn send_daemon(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-374), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-404), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-623), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-627), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-650), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-769), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-782), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-809), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-827)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-384"></a>

#### `NativeChatPane::emit_bg_activity` — `private` ([L384–L395](../../../../src/hyprpilot/ui/native_chat.rs.html#384))

```rust,ignore
fn emit_bg_activity(&self)
```

- **What it does**: Executes `emit bg activity` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-369), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-659)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_title-397"></a>

#### `NativeChatPane::emit_title` — `private` ([L397–L401](../../../../src/hyprpilot/ui/native_chat.rs.html#397))

```rust,ignore
fn emit_title(&self, title: &str)
```

- **What it does**: Executes `emit title` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-627), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-769), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-842)

<a id="fn-src-ui-native_chat-rs-nativechatpane-wire_signals-404"></a>

#### `NativeChatPane::wire_signals` — `private` ([L404–L510](../../../../src/hyprpilot/ui/native_chat.rs.html#404))

```rust,ignore
fn wire_signals( &self, new_chat_btn: gtk4::Button, search_entry: gtk4::SearchEntry, send_btn: gtk4::Button, stop_btn: gtk4::Button, composer: gtk4::TextView, linux_btn: gtk4::ToggleButton, provider_dropdown: gtk4::DropDown, model_dropdown: gtk4::DropDown, fetch_models_btn: gtk4::Button, chip_buttons: Vec<(gtk4::Button, &'static str)>, )
```

- **What it does**: Executes `wire signals` on `NativeChatPane`; calls `NativeChatPane::new_chat`, `NativeChatPane::refresh_history`, `NativeChatPane::send_daemon`, `NativeChatPane::fetch_models_for_active`.
- **Calls**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-627), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-659), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-378), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-623), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-788), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-650), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-809)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-46)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_input-512"></a>

#### `NativeChatPane::focus_input` — `pub` ([L512–L514](../../../../src/hyprpilot/ui/native_chat.rs.html#512))

```rust,ignore
pub fn focus_input(&self)
```

- **What it does**: Executes `focus input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-627), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-769)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_search-516"></a>

#### `NativeChatPane::focus_search` — `pub` ([L516–L518](../../../../src/hyprpilot/ui/native_chat.rs.html#516))

```rust,ignore
pub fn focus_search(&self)
```

- **What it does**: Executes `focus search` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-520"></a>

#### `NativeChatPane::sync_providers_from_config` — `pub` ([L520–L547](../../../../src/hyprpilot/ui/native_chat.rs.html#520))

```rust,ignore
pub fn sync_providers_from_config(&self)
```

- **What it does**: Synchronizes state for `sync providers from config` on `NativeChatPane`; calls `NativeChatPane::sync_models_from_active_provider`.
- **Calls**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-549)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-546), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1161)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-549"></a>

#### `NativeChatPane::sync_models_from_active_provider` — `private` ([L549–L565](../../../../src/hyprpilot/ui/native_chat.rs.html#549))

```rust,ignore
fn sync_models_from_active_provider(&self)
```

- **What it does**: Synchronizes state for `sync models from active provider` on `NativeChatPane`; calls `AppConfig::active_provider`, `NativeChatPane::apply_model_list`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-398), [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-567)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-520)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-567"></a>

#### `NativeChatPane::apply_model_list` — `private` ([L567–L589](../../../../src/hyprpilot/ui/native_chat.rs.html#567))

```rust,ignore
fn apply_model_list(&self, models: Vec<String>, active_model: &str)
```

- **What it does**: Executes `apply model list` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-549), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-591)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-591"></a>

#### `NativeChatPane::apply_global_state` — `private` ([L591–L621](../../../../src/hyprpilot/ui/native_chat.rs.html#591))

```rust,ignore
fn apply_global_state(&self, gs: GlobalState)
```

- **What it does**: Executes `apply global state` on `NativeChatPane`; calls `NativeChatPane::apply_model_list`, `NativeChatPane::refresh_history`, `AppConfig::load`.
- **Calls**: [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-567), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-659), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-842)

<a id="fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-623"></a>

#### `NativeChatPane::fetch_models_for_active` — `pub` ([L623–L625](../../../../src/hyprpilot/ui/native_chat.rs.html#623))

```rust,ignore
pub fn fetch_models_for_active(&self)
```

- **What it does**: Asynchronously fetches `fetch models for active` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-378)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-404)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_chat-627"></a>

#### `NativeChatPane::new_chat` — `pub` ([L627–L648](../../../../src/hyprpilot/ui/native_chat.rs.html#627))

```rust,ignore
pub fn new_chat(&self)
```

- **What it does**: Constructs a new instance `new chat` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`, `NativeChatPane::focus_input`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-397), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-378), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-659), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-512), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-1193)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-404), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1161)

<a id="fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-650"></a>

#### `NativeChatPane::stop_streaming` — `pub` ([L650–L657](../../../../src/hyprpilot/ui/native_chat.rs.html#650))

```rust,ignore
pub fn stop_streaming(&self)
```

- **What it does**: Executes `stop streaming` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-378)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-404)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_history-659"></a>

#### `NativeChatPane::refresh_history` — `private` ([L659–L767](../../../../src/hyprpilot/ui/native_chat.rs.html#659))

```rust,ignore
fn refresh_history(&self)
```

- **What it does**: Rebuilds/refreshes `refresh history` on `NativeChatPane`; calls `HistoryDb::list_conversations`, `NativeChatPane::load_conversation`, `NativeChatPane::delete_conversation`, `NativeChatPane::emit_bg_activity`.
- **Calls**: [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-130), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-769), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-782), [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-384)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-404), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-591), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-627), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-769), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-842)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_conversation-769"></a>

#### `NativeChatPane::load_conversation` — `private` ([L769–L780](../../../../src/hyprpilot/ui/native_chat.rs.html#769))

```rust,ignore
fn load_conversation(&self, id: i64, title: &str)
```

- **What it does**: Loads persisted data for `load conversation` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`, `NativeChatPane::focus_input`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-397), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-378), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-659), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-512)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-659)

<a id="fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-782"></a>

#### `NativeChatPane::delete_conversation` — `private` ([L782–L786](../../../../src/hyprpilot/ui/native_chat.rs.html#782))

```rust,ignore
fn delete_conversation(&self, id: i64)
```

- **What it does**: Deletes persisted record for `delete conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-378)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-659)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-788"></a>

#### `NativeChatPane::send_current_prompt` — `private` ([L788–L807](../../../../src/hyprpilot/ui/native_chat.rs.html#788))

```rust,ignore
fn send_current_prompt(&self)
```

- **What it does**: Serializes and transmits `send current prompt` on `NativeChatPane`; calls `NativeChatPane::send_prompt_text`.
- **Calls**: [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-809)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-404)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-809"></a>

#### `NativeChatPane::send_prompt_text` — `private` ([L809–L825](../../../../src/hyprpilot/ui/native_chat.rs.html#809))

```rust,ignore
fn send_prompt_text(&self, text: &str)
```

- **What it does**: Serializes and transmits `send prompt text` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-378)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-404), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-788)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-827"></a>

#### `NativeChatPane::regenerate_last` — `private` ([L827–L840](../../../../src/hyprpilot/ui/native_chat.rs.html#827))

```rust,ignore
fn regenerate_last(&self)
```

- **What it does**: Executes `regenerate last` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-378)
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1070)

<a id="fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-842"></a>

#### `NativeChatPane::handle_daemon_event` — `private` ([L842–L1030](../../../../src/hyprpilot/ui/native_chat.rs.html#842))

```rust,ignore
fn handle_daemon_event(&self, ev: DaemonEvent)
```

- **What it does**: Dispatches and processes `handle daemon event` on `NativeChatPane`; calls `NativeChatPane::apply_global_state`, `NativeChatPane::emit_title`, `NativeChatPane::append_rendered_message`, `NativeChatPane::append_streaming_placeholder`.
- **Calls**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-591), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-397), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1070), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-1032), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-659), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-1141), [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-1149), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-1059), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-1193)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-1032"></a>

#### `NativeChatPane::append_streaming_placeholder` — `private` ([L1032–L1057](../../../../src/hyprpilot/ui/native_chat.rs.html#1032))

```rust,ignore
fn append_streaming_placeholder(&self, provider_name: &str, model: &str) -> gtk4::Label
```

- **What it does**: Appends rendered widget/element for `append streaming placeholder` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-842)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-1059"></a>

#### `NativeChatPane::append_error_bubble` — `private` ([L1059–L1068](../../../../src/hyprpilot/ui/native_chat.rs.html#1059))

```rust,ignore
fn append_error_bubble(&self, msg: &str)
```

- **What it does**: Appends rendered widget/element for `append error bubble` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-842)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1070"></a>

#### `NativeChatPane::append_rendered_message` — `private` ([L1070–L1139](../../../../src/hyprpilot/ui/native_chat.rs.html#1070))

```rust,ignore
fn append_rendered_message( &self, role: &str, content: &str, model_badge: Option<&str>, allow_regenerate: bool, )
```

- **What it does**: Appends rendered widget/element for `append rendered message` on `NativeChatPane`; calls `NativeChatPane::regenerate_last`, `copy_to_clipboard`, `render_markdown_widgets_with_preview`.
- **Calls**: [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-827), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-48), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-366)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-842), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1161)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-1141"></a>

#### `NativeChatPane::scroll_to_bottom` — `pub` ([L1141–L1147](../../../../src/hyprpilot/ui/native_chat.rs.html#1141))

```rust,ignore
pub fn scroll_to_bottom(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-842)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-1149"></a>

#### `NativeChatPane::scroll_to_bottom_if_following` — `pub` ([L1149–L1159](../../../../src/hyprpilot/ui/native_chat.rs.html#1149))

```rust,ignore
pub fn scroll_to_bottom_if_following(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom if following` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-842)

<a id="fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1161"></a>

#### `NativeChatPane::self_test_render_and_reset` — `pub` ([L1161–L1190](../../../../src/hyprpilot/ui/native_chat.rs.html#1161))

```rust,ignore
pub fn self_test_render_and_reset(&self)
```

- **What it does**: Executes `self test render and reset` on `NativeChatPane`; calls `NativeChatPane::append_rendered_message`, `NativeChatPane::sync_providers_from_config`, `NativeChatPane::new_chat`.
- **Calls**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1070), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-520), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-627)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-546)

<a id="fn-src-ui-native_chat-rs-clear_box-1193"></a>

#### `clear_box` — `private` ([L1193–L1197](../../../../src/hyprpilot/ui/native_chat.rs.html#1193))

```rust,ignore
fn clear_box(container: &gtk4::Box)
```

- **What it does**: Executes `clear box`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-627), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-842)

<a id="file-src-ui-markdown_gtk-rs"></a>

## File: `src/ui/markdown_gtk.rs` (554 lines) — [View Full Source](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)

### Data Structures, Enums & Constants

- **`type PreviewCallback`** (`pub`, [L9–L9](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#9))
- **`enum MdBlock`** (`pub`, [L12–L20](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#12))
  - *Variants*: `Heading`, `Paragraph`, `ListItem`, `Blockquote`, `Code`, `Table`, `Rule`
- **`enum ListState`** (`private`, [L22–L25](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#22))
  - *Variants*: `Unordered`, `Ordered`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-27"></a>

#### `parse_markdown_blocks` — `pub` ([L27–L360](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#27))

```rust,ignore
pub fn parse_markdown_blocks(input: &str) -> Vec<MdBlock>
```

- **What it does**: Parses input into structured types for `parse markdown blocks`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-366), [`[test] parses_headings_lists_code_quotes_tables_and_escapes_xml`](#fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-543), [`[test] chat_history_regenerate_and_markdown_pipeline`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-221)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets-362"></a>

#### `render_markdown_widgets` — `pub` ([L362–L364](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#362))

```rust,ignore
pub fn render_markdown_widgets(container: &gtk4::Box, content: &str)
```

- **What it does**: Renders `render markdown widgets`; calls `render_markdown_widgets_with_preview`.
- **Calls**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-366)
- **Called by**: [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-477)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-366"></a>

#### `render_markdown_widgets_with_preview` — `pub` ([L366–L442](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#366))

```rust,ignore
pub fn render_markdown_widgets_with_preview( container: &gtk4::Box, content: &str, on_preview: Option<PreviewCallback>, )
```

- **What it does**: Renders `render markdown widgets with preview`; calls `parse_markdown_blocks`, `build_code_card`, `build_table_card`.
- **Calls**: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-27), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-453), [`build_table_card`](#fn-src-ui-markdown_gtk-rs-build_table_card-502)
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1070), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-362)

<a id="fn-src-ui-markdown_gtk-rs-preview_kind_for_lang-444"></a>

#### `preview_kind_for_lang` — `private` ([L444–L451](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#444))

```rust,ignore
fn preview_kind_for_lang(lang: &str) -> Option<PreviewKind>
```

- **What it does**: Executes `preview kind for lang`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-453)

<a id="fn-src-ui-markdown_gtk-rs-build_code_card-453"></a>

#### `build_code_card` — `private` ([L453–L500](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#453))

```rust,ignore
fn build_code_card(lang: &str, code: &str, on_preview: Option<PreviewCallback>) -> gtk4::Box
```

- **What it does**: Constructs and wires `build code card`; calls `preview_kind_for_lang`, `copy_to_clipboard`.
- **Calls**: [`preview_kind_for_lang`](#fn-src-ui-markdown_gtk-rs-preview_kind_for_lang-444), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-48)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-366)

<a id="fn-src-ui-markdown_gtk-rs-build_table_card-502"></a>

#### `build_table_card` — `private` ([L502–L536](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#502))

```rust,ignore
fn build_table_card(headers: &[String], rows: &[Vec<String>]) -> gtk4::Frame
```

- **What it does**: Constructs and wires `build table card`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-366)

### Unit / Integration Tests

<a id="fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-543"></a>
- **`parses_headings_lists_code_quotes_tables_and_escapes_xml`** ([L543–L553](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#543)) — Automated test verifying: parses headings lists code quotes tables and escapes xml. Exercises: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-27)

<a id="file-src-ui-preview-rs"></a>

## File: `src/ui/preview.rs` (581 lines) — [View Full Source](../../../../src/hyprpilot/ui/preview.rs.html)

### Data Structures, Enums & Constants

- **`struct PreviewPane`** (`pub`, [L17–L20](../../../../src/hyprpilot/ui/preview.rs.html#17))
  - *Fields*: `root: gtk4::Box`, `state: Rc<RefCell<PreviewState>>`
- **`struct PreviewState`** (`private`, [L22–L43](../../../../src/hyprpilot/ui/preview.rs.html#22))
  - *Fields*: `path_entry: gtk4::Entry`, `stack: gtk4::Stack`, `pdf_bar: gtk4::Box`, `pdf_prev_btn: gtk4::Button`, `pdf_page_lbl: gtk4::Label`, `pdf_next_btn: gtk4::Button`, `pdf_text_btn: gtk4::ToggleButton`, `picture: gtk4::Picture`, `md_box: gtk4::Box`, `text_view: gtk4::TextView`, `status_lbl: gtk4::Label`, `web_container: gtk4::Box`, `webview: Option<webkit6::WebView>`, `current_pdf: Option<PathBuf>`, `pdf_page: u32`, `pdf_total: u32`, `pdf_dpi: u32`, `on_close: Option<Box<dyn Fn()>>`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-preview-rs-previewpane-new-46"></a>

#### `PreviewPane::new` — `pub` ([L46–L246](../../../../src/hyprpilot/ui/preview.rs.html#46))

```rust,ignore
pub fn new(parent_window: Option<gtk4::Window>) -> Self
```

- **What it does**: Constructs a new instance `new` on `PreviewPane`; calls `NativeChatPane::wire_signals`.
- **Calls**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-404)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-546)

<a id="fn-src-ui-preview-rs-previewpane-set_on_close-248"></a>

#### `PreviewPane::set_on_close` — `pub` ([L248–L250](../../../../src/hyprpilot/ui/preview.rs.html#248))

```rust,ignore
pub fn set_on_close(&self, cb: impl Fn() + 'static)
```

- **What it does**: Executes `set on close` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-preview-rs-previewpane-wire_signals-253"></a>

#### `PreviewPane::wire_signals` — `private` ([L253–L341](../../../../src/hyprpilot/ui/preview.rs.html#253))

```rust,ignore
fn wire_signals( &self, parent_window: Option<gtk4::Window>, open_btn: gtk4::Button, path_entry: gtk4::Entry, go_btn: gtk4::Button, close_btn: gtk4::Button, pdf_prev_btn: gtk4::Button, pdf_next_btn: gtk4::Button, pdf_zoom_out: gtk4::Button, pdf_zoom_in: gtk4::Button, pdf_text_btn: gtk4::ToggleButton, copy_text_btn: gtk4::Button, )
```

- **What it does**: Executes `wire signals` on `PreviewPane`; calls `PreviewPane::open_file`, `PreviewPane::step_pdf_page`, `PreviewPane::adjust_pdf_dpi`, `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-343), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-418), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-430), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-438), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-48)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-preview-rs-previewpane-open_file-343"></a>

#### `PreviewPane::open_file` — `pub` ([L343–L400](../../../../src/hyprpilot/ui/preview.rs.html#343))

```rust,ignore
pub fn open_file(&self, path: &Path)
```

- **What it does**: Opens modal/resource for `open file` on `PreviewPane`; calls `PreviewPane::show_error`, `PreviewPane::load_web_uri`, `PreviewPane::load_web_html`, `PreviewPane::render_markdown`.
- **Calls**: [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-495), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-520), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-534), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-477), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-438), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-489), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-136), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-477), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-253)

<a id="fn-src-ui-preview-rs-previewpane-preview_inline-402"></a>

#### `PreviewPane::preview_inline` — `pub` ([L402–L416](../../../../src/hyprpilot/ui/preview.rs.html#402))

```rust,ignore
pub fn preview_inline(&self, kind: PreviewKind, title: &str, content: &str)
```

- **What it does**: Executes `preview inline` on `PreviewPane`; calls `PreviewPane::load_web_html`, `PreviewPane::render_markdown`, `PreviewPane::render_plain_text`, `wrap_svg_as_html`.
- **Calls**: [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-534), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-477), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-489), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-136)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-548)

<a id="fn-src-ui-preview-rs-previewpane-step_pdf_page-418"></a>

#### `PreviewPane::step_pdf_page` — `private` ([L418–L428](../../../../src/hyprpilot/ui/preview.rs.html#418))

```rust,ignore
fn step_pdf_page(&self, delta: i32)
```

- **What it does**: Executes `step pdf page` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-438)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-253)

<a id="fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-430"></a>

#### `PreviewPane::adjust_pdf_dpi` — `private` ([L430–L436](../../../../src/hyprpilot/ui/preview.rs.html#430))

```rust,ignore
fn adjust_pdf_dpi(&self, delta: i32)
```

- **What it does**: Executes `adjust pdf dpi` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-438)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-253)

<a id="fn-src-ui-preview-rs-previewpane-refresh_current_pdf-438"></a>

#### `PreviewPane::refresh_current_pdf` — `private` ([L438–L475](../../../../src/hyprpilot/ui/preview.rs.html#438))

```rust,ignore
fn refresh_current_pdf(&self)
```

- **What it does**: Rebuilds/refreshes `refresh current pdf` on `PreviewPane`; calls `PreviewPane::render_plain_text`, `PreviewPane::show_error`, `extract_pdf_text`, `state_dir`.
- **Calls**: [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-489), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-495), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-118), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-255), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-81)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-253), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-343), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-418), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-430)

<a id="fn-src-ui-preview-rs-previewpane-render_markdown-477"></a>

#### `PreviewPane::render_markdown` — `private` ([L477–L487](../../../../src/hyprpilot/ui/preview.rs.html#477))

```rust,ignore
fn render_markdown(&self, md: &str)
```

- **What it does**: Renders `render markdown` on `PreviewPane`; calls `render_markdown_widgets`.
- **Calls**: [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-362)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-343), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-402)

<a id="fn-src-ui-preview-rs-previewpane-render_plain_text-489"></a>

#### `PreviewPane::render_plain_text` — `private` ([L489–L493](../../../../src/hyprpilot/ui/preview.rs.html#489))

```rust,ignore
fn render_plain_text(&self, txt: &str)
```

- **What it does**: Renders `render plain text` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-343), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-402), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-438), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-534)

<a id="fn-src-ui-preview-rs-previewpane-show_error-495"></a>

#### `PreviewPane::show_error` — `private` ([L495–L499](../../../../src/hyprpilot/ui/preview.rs.html#495))

```rust,ignore
fn show_error(&self, msg: &str)
```

- **What it does**: Executes `show error` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-343), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-438), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-520)

<a id="fn-src-ui-preview-rs-previewpane-ensure_webview-502"></a>

#### `PreviewPane::ensure_webview` — `private` ([L502–L518](../../../../src/hyprpilot/ui/preview.rs.html#502))

```rust,ignore
fn ensure_webview(&self) -> webkit6::WebView
```

- **What it does**: Executes `ensure webview` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-520), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-534)

<a id="fn-src-ui-preview-rs-previewpane-load_web_uri-520"></a>

#### `PreviewPane::load_web_uri` — `private` ([L520–L532](../../../../src/hyprpilot/ui/preview.rs.html#520))

```rust,ignore
fn load_web_uri(&self, uri: &str)
```

- **What it does**: Loads persisted data for `load web uri` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::show_error`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-502), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-495)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-343)

<a id="fn-src-ui-preview-rs-previewpane-load_web_html-534"></a>

#### `PreviewPane::load_web_html` — `private` ([L534–L546](../../../../src/hyprpilot/ui/preview.rs.html#534))

```rust,ignore
fn load_web_html(&self, html: &str)
```

- **What it does**: Loads persisted data for `load web html` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-502), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-489)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-343), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-402)

<a id="fn-src-ui-preview-rs-previewpane-self_test_preview-548"></a>

#### `PreviewPane::self_test_preview` — `pub` ([L548–L580](../../../../src/hyprpilot/ui/preview.rs.html#548))

```rust,ignore
pub fn self_test_preview(&self)
```

- **What it does**: Executes `self test preview` on `PreviewPane`; calls `PreviewPane::preview_inline`.
- **Calls**: [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-402)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-546)

<a id="file-src-ui-web_portal-rs"></a>

## File: `src/ui/web_portal.rs` (319 lines) — [View Full Source](../../../../src/hyprpilot/ui/web_portal.rs.html)

### Data Structures, Enums & Constants

- **`struct WebPortalPane`** (`pub`, [L9–L14](../../../../src/hyprpilot/ui/web_portal.rs.html#9))
  - *Fields*: `root: gtk4::Box`, `config: Rc<RefCell<AppConfig>>`, `inner: Rc<RefCell<PortalState>>`
- **`struct PortalState`** (`private`, [L17–L27](../../../../src/hyprpilot/ui/web_portal.rs.html#17))
  - *Fields*: `session: webkit6::NetworkSession`, `stack: gtk4::Stack`, `views: HashMap<String, webkit6::WebView>`, `urls: HashMap<String, String>`, `buttons: HashMap<String, gtk4::ToggleButton>`, `tab_bar: gtk4::Box`, `active_id: String`, `url_label: gtk4::Label`, `syncing: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-web_portal-rs-webportalpane-new-30"></a>

#### `WebPortalPane::new` — `pub` ([L30–L168](../../../../src/hyprpilot/ui/web_portal.rs.html#30))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>) -> Self
```

- **What it does**: Constructs a new instance `new` on `WebPortalPane`; calls `WebPortalPane::rebuild_tabs`, `data_dir`.
- **Calls**: [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-178), [`data_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-data_dir-249)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-546)

<a id="fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-170"></a>

#### `WebPortalPane::ensure_active_loaded` — `pub` ([L170–L176](../../../../src/hyprpilot/ui/web_portal.rs.html#170))

```rust,ignore
pub fn ensure_active_loaded(&self)
```

- **What it does**: Executes `ensure active loaded` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-178"></a>

#### `WebPortalPane::rebuild_tabs` — `pub` ([L178–L232](../../../../src/hyprpilot/ui/web_portal.rs.html#178))

```rust,ignore
pub fn rebuild_tabs(&self)
```

- **What it does**: Executes `rebuild tabs` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-546), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-30)

<a id="fn-src-ui-web_portal-rs-webportalpane-activate_portal-235"></a>

#### `WebPortalPane::activate_portal` — `private` ([L235–L308](../../../../src/hyprpilot/ui/web_portal.rs.html#235))

```rust,ignore
fn activate_portal( inner: &Rc<RefCell<PortalState>>, config: &Rc<RefCell<AppConfig>>, id: &str, )
```

- **What it does**: Executes `activate portal` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-portalstate-current_view-313"></a>

#### `PortalState::current_view` — `private` ([L313–L315](../../../../src/hyprpilot/ui/web_portal.rs.html#313))

```rust,ignore
fn current_view(&self) -> Option<&webkit6::WebView>
```

- **What it does**: Executes `current view` on `PortalState`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-_keep_portal_entry_used-319"></a>

#### `_keep_portal_entry_used` — `private` ([L319–L319](../../../../src/hyprpilot/ui/web_portal.rs.html#319))

```rust,ignore
fn _keep_portal_entry_used(_: PortalEntry)
```

- **What it does**: Executes ` keep portal entry used`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="file-src-ui-settings-rs"></a>

## File: `src/ui/settings.rs` (1051 lines) — [View Full Source](../../../../src/hyprpilot/ui/settings.rs.html)

### Data Structures, Enums & Constants

- **`const HOTKEY_PRESETS`** (`private`, [L16–L16](../../../../src/hyprpilot/ui/settings.rs.html#16))
- **`enum RecordTarget`** (`private`, [L29–L33](../../../../src/hyprpilot/ui/settings.rs.html#29))
  - *Variants*: `None`, `Gui`, `Tui`
- **`type RecordedCb`** (`private`, [L116–L116](../../../../src/hyprpilot/ui/settings.rs.html#116))

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-settings-rs-show_settings_dialog-35"></a>

#### `show_settings_dialog` — `pub` ([L35–L114](../../../../src/hyprpilot/ui/settings.rs.html#35))

```rust,ignore
pub fn show_settings_dialog<F>( parent: &adw::ApplicationWindow, config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: F, ) where F: Fn(&AppConfig) + 'static,
```

- **What it does**: Executes `show settings dialog`; calls `AppConfig::save`, `build_general_page`, `build_providers_page`, `build_portals_page`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-390), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-118), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-454), [`build_portals_page`](#fn-src-ui-settings-rs-build_portals_page-813), [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-971)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-546)

<a id="fn-src-ui-settings-rs-build_general_page-118"></a>

#### `build_general_page` — `private` ([L118–L452](../../../../src/hyprpilot/ui/settings.rs.html#118))

```rust,ignore
fn build_general_page( config: Rc<RefCell<AppConfig>>, recording: Rc<Cell<RecordTarget>>, ) -> (adw::PreferencesPage, RecordedCb)
```

- **What it does**: Constructs and wires `build general page`; calls `build_hotkey_selector_row`, `format_hyprland_hotkey`, `update_hotkey_row_widgets`, `sync_hyprland_config`.
- **Calls**: [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-936), [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-431), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-962), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-624), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-18)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)

<a id="fn-src-ui-settings-rs-build_providers_page-454"></a>

#### `build_providers_page` — `private` ([L454–L811](../../../../src/hyprpilot/ui/settings.rs.html#454))

```rust,ignore
fn build_providers_page(config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build providers page`; calls `AppConfig::save`, `auth_to_idx`, `idx_to_auth`, `parse_headers`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-390), [`auth_to_idx`](#fn-src-ui-settings-rs-auth_to_idx-904), [`idx_to_auth`](#fn-src-ui-settings-rs-idx_to_auth-913), [`parse_headers`](#fn-src-ui-settings-rs-parse_headers-922), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)

<a id="fn-src-ui-settings-rs-build_portals_page-813"></a>

#### `build_portals_page` — `private` ([L813–L902](../../../../src/hyprpilot/ui/settings.rs.html#813))

```rust,ignore
fn build_portals_page(config: Rc<RefCell<AppConfig>>) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build portals page`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-390)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)

<a id="fn-src-ui-settings-rs-auth_to_idx-904"></a>

#### `auth_to_idx` — `private` ([L904–L911](../../../../src/hyprpilot/ui/settings.rs.html#904))

```rust,ignore
fn auth_to_idx(mode: &AuthMode) -> u32
```

- **What it does**: Executes `auth to idx`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-454)

<a id="fn-src-ui-settings-rs-idx_to_auth-913"></a>

#### `idx_to_auth` — `private` ([L913–L920](../../../../src/hyprpilot/ui/settings.rs.html#913))

```rust,ignore
fn idx_to_auth(idx: u32) -> AuthMode
```

- **What it does**: Executes `idx to auth`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-454)

<a id="fn-src-ui-settings-rs-parse_headers-922"></a>

#### `parse_headers` — `private` ([L922–L934](../../../../src/hyprpilot/ui/settings.rs.html#922))

```rust,ignore
fn parse_headers(raw: &str) -> BTreeMap<String, String>
```

- **What it does**: Parses input into structured types for `parse headers`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-454)

<a id="fn-src-ui-settings-rs-build_hotkey_selector_row-936"></a>

#### `build_hotkey_selector_row` — `private` ([L936–L960](../../../../src/hyprpilot/ui/settings.rs.html#936))

```rust,ignore
fn build_hotkey_selector_row( title: &str, initial_hotkey: &str, ) -> (adw::ActionRow, gtk4::DropDown, gtk4::ToggleButton)
```

- **What it does**: Constructs and wires `build hotkey selector row`; calls `format_hyprland_hotkey`, `update_hotkey_row_widgets`.
- **Calls**: [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-431), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-962)
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-118)

<a id="fn-src-ui-settings-rs-update_hotkey_row_widgets-962"></a>

#### `update_hotkey_row_widgets` — `private` ([L962–L969](../../../../src/hyprpilot/ui/settings.rs.html#962))

```rust,ignore
fn update_hotkey_row_widgets(row: &adw::ActionRow, dd: &gtk4::DropDown, norm_hotkey: &str)
```

- **What it does**: Executes `update hotkey row widgets`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-118), [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-936)

<a id="fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-971"></a>

#### `gdk_event_to_hyprland_combo` — `private` ([L971–L1026](../../../../src/hyprpilot/ui/settings.rs.html#971))

```rust,ignore
fn gdk_event_to_hyprland_combo( key: gtk4::gdk::Key, mods: gtk4::gdk::ModifierType, ) -> Option<String>
```

- **What it does**: Executes `gdk event to hyprland combo`.
- **Calls**: *none (leaf)*
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35), [`[test] converts_gdk_combo_to_hyprland_format`](#fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1034)

### Unit / Integration Tests

<a id="fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1034"></a>
- **`converts_gdk_combo_to_hyprland_format`** ([L1034–L1050](../../../../src/hyprpilot/ui/settings.rs.html#1034)) — Automated test verifying: converts gdk combo to hyprland format. Exercises: [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-971)

# Code Reference: GTK4 / Libadwaita GUI & Web Portals

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/main.rs`](#file-src-main-rs) ([src](../../../../src/hyprpilot_bin/main.rs.html)) | 111 | 0 | 1 | 0 |
| [`src/ui/mod.rs`](#file-src-ui-mod-rs) ([src](../../../../src/hyprpilot/ui/mod.rs.html)) | 64 | 2 | 3 | 0 |
| [`src/ui/window.rs`](#file-src-ui-window-rs) ([src](../../../../src/hyprpilot/ui/window.rs.html)) | 622 | 0 | 8 | 0 |
| [`src/ui/native_chat.rs`](#file-src-ui-native_chat-rs) ([src](../../../../src/hyprpilot/ui/native_chat.rs.html)) | 1229 | 3 | 33 | 0 |
| [`src/ui/markdown_gtk.rs`](#file-src-ui-markdown_gtk-rs) ([src](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 554 | 3 | 6 | 1 |
| [`src/ui/preview.rs`](#file-src-ui-preview-rs) ([src](../../../../src/hyprpilot/ui/preview.rs.html)) | 638 | 2 | 15 | 0 |
| [`src/ui/web_portal.rs`](#file-src-ui-web_portal-rs) ([src](../../../../src/hyprpilot/ui/web_portal.rs.html)) | 324 | 2 | 6 | 0 |
| [`src/ui/settings.rs`](#file-src-ui-settings-rs) ([src](../../../../src/hyprpilot/ui/settings.rs.html)) | 1076 | 3 | 10 | 1 |

<a id="file-src-main-rs"></a>

## File: `src/main.rs` (111 lines) — [View Full Source](../../../../src/hyprpilot_bin/main.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-main-rs-main-18"></a>

#### `main` — `private` ([L18–L111](../../../../src/hyprpilot_bin/main.rs.html#18))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`, `load_css`, `run_gui_self_test`, `send_ipc_command`.
- **Calls**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-377), [`load_css`](#fn-src-ui-mod-rs-load_css-28), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-578), [`send_ipc_command`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-send_ipc_command-257), [`restore_geometry_when_mapped`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-291), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-624), [`toggle_or_launch`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_or_launch-348), [`hide_window`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-hide_window-283), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-261), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-25)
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
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-120)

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
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1097), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-453), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-290)

<a id="file-src-ui-window-rs"></a>

## File: `src/ui/window.rs` (622 lines) — [View Full Source](../../../../src/hyprpilot/ui/window.rs.html)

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

#### `build_main_window_inner` — `private` ([L32–L488](../../../../src/hyprpilot/ui/window.rs.html#32))

```rust,ignore
fn build_main_window_inner( app: &adw::Application, enable_ipc: bool, initial_preview: Option<&str>, ) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window inner`; calls `PreviewPane::set_on_close`, `PreviewPane::open_file`, `WebPortalPane::ensure_active_loaded`, `NativeChatPane::set_on_preview`.
- **Calls**: [`PreviewPane::set_on_close`](#fn-src-ui-preview-rs-previewpane-set_on_close-285), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-381), [`WebPortalPane::ensure_active_loaded`](#fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-174), [`NativeChatPane::set_on_preview`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-376), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-450), [`NativeChatPane::set_on_title_change`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-372), [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-380), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-523), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-531), [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-385), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-182), [`NativeChatPane::focus_search`](#fn-src-ui-native_chat-rs-nativechatpane-focus_search-527), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-638), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-18), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-30), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-47), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-509), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-490), [`toggle_fullscreen`](#fn-src-ui-window-rs-toggle_fullscreen-570), [`quit_app`](#fn-src-ui-window-rs-quit_app-504), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)
- **Called by**: [`build_main_window`](#fn-src-ui-window-rs-build_main_window-21), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-25), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-578)

<a id="fn-src-ui-window-rs-hide_to_background-490"></a>

#### `hide_to_background` — `private` ([L490–L502](../../../../src/hyprpilot/ui/window.rs.html#490))

```rust,ignore
fn hide_to_background(win: &adw::ApplicationWindow, app: &adw::Application)
```

- **What it does**: Executes `hide to background`; calls `snapshot_and_save_geometry`.
- **Calls**: [`snapshot_and_save_geometry`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-266)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-509)

<a id="fn-src-ui-window-rs-quit_app-504"></a>

#### `quit_app` — `private` ([L504–L507](../../../../src/hyprpilot/ui/window.rs.html#504))

```rust,ignore
fn quit_app(app: &adw::Application)
```

- **What it does**: Executes `quit app`; calls `socket_path`.
- **Calls**: [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-261)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-509)

<a id="fn-src-ui-window-rs-start_ipc_server-509"></a>

#### `start_ipc_server` — `private` ([L509–L568](../../../../src/hyprpilot/ui/window.rs.html#509))

```rust,ignore
fn start_ipc_server( win: adw::ApplicationWindow, app: adw::Application, preview_pane: Rc<PreviewPane>, set_preview_open: Rc<dyn Fn(bool)>, )
```

- **What it does**: Executes `start ipc server`; calls `PreviewPane::open_file`, `socket_path`, `expand_user_path`, `hide_to_background`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-381), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-261), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-490), [`quit_app`](#fn-src-ui-window-rs-quit_app-504)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-window-rs-toggle_fullscreen-570"></a>

#### `toggle_fullscreen` — `private` ([L570–L576](../../../../src/hyprpilot/ui/window.rs.html#570))

```rust,ignore
fn toggle_fullscreen(win: &adw::ApplicationWindow)
```

- **What it does**: Toggles state for `toggle fullscreen`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-window-rs-run_gui_self_test-578"></a>

#### `run_gui_self_test` — `pub` ([L578–L622](../../../../src/hyprpilot/ui/window.rs.html#578))

```rust,ignore
pub fn run_gui_self_test(app: &adw::Application)
```

- **What it does**: Executes `run gui self test`; calls `PreviewPane::self_test_preview`, `NativeChatPane::self_test_render_and_reset`, `NativeChatPane::sync_providers_from_config`, `WebPortalPane::rebuild_tabs`.
- **Calls**: [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-605), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1193), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-531), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-182), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349), [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-47), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-30), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-18)

<a id="file-src-ui-native_chat-rs"></a>

## File: `src/ui/native_chat.rs` (1229 lines) — [View Full Source](../../../../src/hyprpilot/ui/native_chat.rs.html)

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

#### `NativeChatPane::new_with_sync` — `pub` ([L68–L370](../../../../src/hyprpilot/ui/native_chat.rs.html#68))

```rust,ignore
pub fn new_with_sync( config: Rc<RefCell<AppConfig>>, _runtime: Rc<Runtime>, enable_daemon: bool, ) -> Self
```

- **What it does**: Constructs a new instance `new with sync` on `NativeChatPane`; calls `NativeChatPane::sync_providers_from_config`, `NativeChatPane::refresh_history`, `NativeChatPane::wire_signals`, `NativeChatPane::handle_daemon_event`.
- **Calls**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-531), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-670), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-415), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-32), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1099)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-578)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-372"></a>

#### `NativeChatPane::set_on_title_change` — `pub` ([L372–L374](../../../../src/hyprpilot/ui/native_chat.rs.html#372))

```rust,ignore
pub fn set_on_title_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on title change` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-376"></a>

#### `NativeChatPane::set_on_preview` — `pub` ([L376–L378](../../../../src/hyprpilot/ui/native_chat.rs.html#376))

```rust,ignore
pub fn set_on_preview<F: Fn(PreviewKind, String, String) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on preview` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-380"></a>

#### `NativeChatPane::set_on_bg_activity` — `pub` ([L380–L383](../../../../src/hyprpilot/ui/native_chat.rs.html#380))

```rust,ignore
pub fn set_on_bg_activity<F: Fn(usize) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on bg activity` on `NativeChatPane`; calls `NativeChatPane::emit_bg_activity`.
- **Calls**: [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-395)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-385"></a>

#### `NativeChatPane::notify_config_reloaded` — `pub` ([L385–L387](../../../../src/hyprpilot/ui/native_chat.rs.html#385))

```rust,ignore
pub fn notify_config_reloaded(&self)
```

- **What it does**: Executes `notify config reloaded` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-389)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon-389"></a>

#### `NativeChatPane::send_daemon` — `private` ([L389–L393](../../../../src/hyprpilot/ui/native_chat.rs.html#389))

```rust,ignore
fn send_daemon(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-385), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-415), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-634), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-638), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-661), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-791), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-804), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-831), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-849)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-395"></a>

#### `NativeChatPane::emit_bg_activity` — `private` ([L395–L406](../../../../src/hyprpilot/ui/native_chat.rs.html#395))

```rust,ignore
fn emit_bg_activity(&self)
```

- **What it does**: Executes `emit bg activity` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-380), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-670)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_title-408"></a>

#### `NativeChatPane::emit_title` — `private` ([L408–L412](../../../../src/hyprpilot/ui/native_chat.rs.html#408))

```rust,ignore
fn emit_title(&self, title: &str)
```

- **What it does**: Executes `emit title` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-638), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-791), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864)

<a id="fn-src-ui-native_chat-rs-nativechatpane-wire_signals-415"></a>

#### `NativeChatPane::wire_signals` — `private` ([L415–L521](../../../../src/hyprpilot/ui/native_chat.rs.html#415))

```rust,ignore
fn wire_signals( &self, new_chat_btn: gtk4::Button, search_entry: gtk4::SearchEntry, send_btn: gtk4::Button, stop_btn: gtk4::Button, composer: gtk4::TextView, linux_btn: gtk4::ToggleButton, provider_dropdown: gtk4::DropDown, model_dropdown: gtk4::DropDown, fetch_models_btn: gtk4::Button, chip_buttons: Vec<(gtk4::Button, &'static str)>, )
```

- **What it does**: Executes `wire signals` on `NativeChatPane`; calls `NativeChatPane::new_chat`, `NativeChatPane::refresh_history`, `NativeChatPane::send_daemon`, `NativeChatPane::fetch_models_for_active`.
- **Calls**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-638), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-670), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-389), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-634), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-810), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-661), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-831)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-47)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_input-523"></a>

#### `NativeChatPane::focus_input` — `pub` ([L523–L525](../../../../src/hyprpilot/ui/native_chat.rs.html#523))

```rust,ignore
pub fn focus_input(&self)
```

- **What it does**: Executes `focus input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-638), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-791)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_search-527"></a>

#### `NativeChatPane::focus_search` — `pub` ([L527–L529](../../../../src/hyprpilot/ui/native_chat.rs.html#527))

```rust,ignore
pub fn focus_search(&self)
```

- **What it does**: Executes `focus search` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-531"></a>

#### `NativeChatPane::sync_providers_from_config` — `pub` ([L531–L558](../../../../src/hyprpilot/ui/native_chat.rs.html#531))

```rust,ignore
pub fn sync_providers_from_config(&self)
```

- **What it does**: Synchronizes state for `sync providers from config` on `NativeChatPane`; calls `NativeChatPane::sync_models_from_active_provider`.
- **Calls**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-560)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-578), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1193)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-560"></a>

#### `NativeChatPane::sync_models_from_active_provider` — `private` ([L560–L576](../../../../src/hyprpilot/ui/native_chat.rs.html#560))

```rust,ignore
fn sync_models_from_active_provider(&self)
```

- **What it does**: Synchronizes state for `sync models from active provider` on `NativeChatPane`; calls `AppConfig::active_provider`, `NativeChatPane::apply_model_list`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-398), [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-578)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-531)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-578"></a>

#### `NativeChatPane::apply_model_list` — `private` ([L578–L600](../../../../src/hyprpilot/ui/native_chat.rs.html#578))

```rust,ignore
fn apply_model_list(&self, models: Vec<String>, active_model: &str)
```

- **What it does**: Executes `apply model list` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-560), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-602)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-602"></a>

#### `NativeChatPane::apply_global_state` — `private` ([L602–L632](../../../../src/hyprpilot/ui/native_chat.rs.html#602))

```rust,ignore
fn apply_global_state(&self, gs: GlobalState)
```

- **What it does**: Executes `apply global state` on `NativeChatPane`; calls `NativeChatPane::apply_model_list`, `NativeChatPane::refresh_history`, `AppConfig::load`.
- **Calls**: [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-578), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-670), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864)

<a id="fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-634"></a>

#### `NativeChatPane::fetch_models_for_active` — `pub` ([L634–L636](../../../../src/hyprpilot/ui/native_chat.rs.html#634))

```rust,ignore
pub fn fetch_models_for_active(&self)
```

- **What it does**: Asynchronously fetches `fetch models for active` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-389)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-415)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_chat-638"></a>

#### `NativeChatPane::new_chat` — `pub` ([L638–L659](../../../../src/hyprpilot/ui/native_chat.rs.html#638))

```rust,ignore
pub fn new_chat(&self)
```

- **What it does**: Constructs a new instance `new chat` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`, `NativeChatPane::focus_input`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-408), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-389), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-670), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-523), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-1225)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-415), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1193)

<a id="fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-661"></a>

#### `NativeChatPane::stop_streaming` — `pub` ([L661–L668](../../../../src/hyprpilot/ui/native_chat.rs.html#661))

```rust,ignore
pub fn stop_streaming(&self)
```

- **What it does**: Executes `stop streaming` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-389)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-415)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_history-670"></a>

#### `NativeChatPane::refresh_history` — `private` ([L670–L789](../../../../src/hyprpilot/ui/native_chat.rs.html#670))

```rust,ignore
fn refresh_history(&self)
```

- **What it does**: Rebuilds/refreshes `refresh history` on `NativeChatPane`; calls `HistoryDb::list_conversations`, `NativeChatPane::load_conversation`, `NativeChatPane::delete_conversation`, `NativeChatPane::emit_bg_activity`.
- **Calls**: [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-130), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-791), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-804), [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-395)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-415), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-602), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-638), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-791), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_conversation-791"></a>

#### `NativeChatPane::load_conversation` — `private` ([L791–L802](../../../../src/hyprpilot/ui/native_chat.rs.html#791))

```rust,ignore
fn load_conversation(&self, id: i64, title: &str)
```

- **What it does**: Loads persisted data for `load conversation` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`, `NativeChatPane::focus_input`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-408), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-389), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-670), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-523)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-670)

<a id="fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-804"></a>

#### `NativeChatPane::delete_conversation` — `private` ([L804–L808](../../../../src/hyprpilot/ui/native_chat.rs.html#804))

```rust,ignore
fn delete_conversation(&self, id: i64)
```

- **What it does**: Deletes persisted record for `delete conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-389)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-670)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-810"></a>

#### `NativeChatPane::send_current_prompt` — `private` ([L810–L829](../../../../src/hyprpilot/ui/native_chat.rs.html#810))

```rust,ignore
fn send_current_prompt(&self)
```

- **What it does**: Serializes and transmits `send current prompt` on `NativeChatPane`; calls `NativeChatPane::send_prompt_text`.
- **Calls**: [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-831)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-415)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-831"></a>

#### `NativeChatPane::send_prompt_text` — `private` ([L831–L847](../../../../src/hyprpilot/ui/native_chat.rs.html#831))

```rust,ignore
fn send_prompt_text(&self, text: &str)
```

- **What it does**: Serializes and transmits `send prompt text` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-389)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-415), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-810)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-849"></a>

#### `NativeChatPane::regenerate_last` — `private` ([L849–L862](../../../../src/hyprpilot/ui/native_chat.rs.html#849))

```rust,ignore
fn regenerate_last(&self)
```

- **What it does**: Executes `regenerate last` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-389)
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1097)

<a id="fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864"></a>

#### `NativeChatPane::handle_daemon_event` — `private` ([L864–L1052](../../../../src/hyprpilot/ui/native_chat.rs.html#864))

```rust,ignore
fn handle_daemon_event(&self, ev: DaemonEvent)
```

- **What it does**: Dispatches and processes `handle daemon event` on `NativeChatPane`; calls `NativeChatPane::apply_global_state`, `NativeChatPane::emit_title`, `NativeChatPane::append_rendered_message`, `NativeChatPane::append_streaming_placeholder`.
- **Calls**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-602), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-408), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1097), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-1054), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-670), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-1173), [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-1181), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-1086), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-1225)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-1054"></a>

#### `NativeChatPane::append_streaming_placeholder` — `private` ([L1054–L1084](../../../../src/hyprpilot/ui/native_chat.rs.html#1054))

```rust,ignore
fn append_streaming_placeholder(&self, provider_name: &str, model: &str) -> gtk4::Label
```

- **What it does**: Appends rendered widget/element for `append streaming placeholder` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-1086"></a>

#### `NativeChatPane::append_error_bubble` — `private` ([L1086–L1095](../../../../src/hyprpilot/ui/native_chat.rs.html#1086))

```rust,ignore
fn append_error_bubble(&self, msg: &str)
```

- **What it does**: Appends rendered widget/element for `append error bubble` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1097"></a>

#### `NativeChatPane::append_rendered_message` — `private` ([L1097–L1171](../../../../src/hyprpilot/ui/native_chat.rs.html#1097))

```rust,ignore
fn append_rendered_message( &self, role: &str, content: &str, model_badge: Option<&str>, allow_regenerate: bool, )
```

- **What it does**: Appends rendered widget/element for `append rendered message` on `NativeChatPane`; calls `NativeChatPane::regenerate_last`, `copy_to_clipboard`, `render_markdown_widgets_with_preview`.
- **Calls**: [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-849), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-48), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-366)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1193)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-1173"></a>

#### `NativeChatPane::scroll_to_bottom` — `pub` ([L1173–L1179](../../../../src/hyprpilot/ui/native_chat.rs.html#1173))

```rust,ignore
pub fn scroll_to_bottom(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-1181"></a>

#### `NativeChatPane::scroll_to_bottom_if_following` — `pub` ([L1181–L1191](../../../../src/hyprpilot/ui/native_chat.rs.html#1181))

```rust,ignore
pub fn scroll_to_bottom_if_following(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom if following` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864)

<a id="fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-1193"></a>

#### `NativeChatPane::self_test_render_and_reset` — `pub` ([L1193–L1222](../../../../src/hyprpilot/ui/native_chat.rs.html#1193))

```rust,ignore
pub fn self_test_render_and_reset(&self)
```

- **What it does**: Executes `self test render and reset` on `NativeChatPane`; calls `NativeChatPane::append_rendered_message`, `NativeChatPane::sync_providers_from_config`, `NativeChatPane::new_chat`.
- **Calls**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1097), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-531), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-638)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-578)

<a id="fn-src-ui-native_chat-rs-clear_box-1225"></a>

#### `clear_box` — `private` ([L1225–L1229](../../../../src/hyprpilot/ui/native_chat.rs.html#1225))

```rust,ignore
fn clear_box(container: &gtk4::Box)
```

- **What it does**: Executes `clear box`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-638), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-864)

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
- **Called by**: [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-534)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-366"></a>

#### `render_markdown_widgets_with_preview` — `pub` ([L366–L442](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#366))

```rust,ignore
pub fn render_markdown_widgets_with_preview( container: &gtk4::Box, content: &str, on_preview: Option<PreviewCallback>, )
```

- **What it does**: Renders `render markdown widgets with preview`; calls `parse_markdown_blocks`, `build_code_card`, `build_table_card`.
- **Calls**: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-27), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-453), [`build_table_card`](#fn-src-ui-markdown_gtk-rs-build_table_card-502)
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1097), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-362)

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

## File: `src/ui/preview.rs` (638 lines) — [View Full Source](../../../../src/hyprpilot/ui/preview.rs.html)

### Data Structures, Enums & Constants

- **`struct PreviewPane`** (`pub`, [L17–L20](../../../../src/hyprpilot/ui/preview.rs.html#17))
  - *Fields*: `root: gtk4::Box`, `state: Rc<RefCell<PreviewState>>`
- **`struct PreviewState`** (`private`, [L22–L44](../../../../src/hyprpilot/ui/preview.rs.html#22))
  - *Fields*: `path_entry: gtk4::Entry`, `mode_badge: gtk4::Label`, `stack: gtk4::Stack`, `pdf_bar: gtk4::Box`, `pdf_prev_btn: gtk4::Button`, `pdf_page_lbl: gtk4::Label`, `pdf_next_btn: gtk4::Button`, `pdf_text_btn: gtk4::ToggleButton`, `picture: gtk4::Picture`, `md_box: gtk4::Box`, `text_view: gtk4::TextView`, `status_lbl: gtk4::Label`, `web_container: gtk4::Box`, `webview: Option<webkit6::WebView>`, `current_pdf: Option<PathBuf>`, `pdf_page: u32`, `pdf_total: u32`, `pdf_dpi: u32`, `on_close: Option<Box<dyn Fn()>>`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-preview-rs-previewpane-new-47"></a>

#### `PreviewPane::new` — `pub` ([L47–L283](../../../../src/hyprpilot/ui/preview.rs.html#47))

```rust,ignore
pub fn new(parent_window: Option<gtk4::Window>) -> Self
```

- **What it does**: Constructs a new instance `new` on `PreviewPane`; calls `NativeChatPane::wire_signals`.
- **Calls**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-415)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-578)

<a id="fn-src-ui-preview-rs-previewpane-set_on_close-285"></a>

#### `PreviewPane::set_on_close` — `pub` ([L285–L287](../../../../src/hyprpilot/ui/preview.rs.html#285))

```rust,ignore
pub fn set_on_close(&self, cb: impl Fn() + 'static)
```

- **What it does**: Executes `set on close` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-preview-rs-previewpane-wire_signals-290"></a>

#### `PreviewPane::wire_signals` — `private` ([L290–L379](../../../../src/hyprpilot/ui/preview.rs.html#290))

```rust,ignore
fn wire_signals( &self, parent_window: Option<gtk4::Window>, open_btn: gtk4::Button, path_entry: gtk4::Entry, go_btn: gtk4::Button, close_btn: gtk4::Button, pdf_prev_btn: gtk4::Button, pdf_next_btn: gtk4::Button, pdf_zoom_out: gtk4::Button, pdf_zoom_in: gtk4::Button, pdf_text_btn: gtk4::ToggleButton, copy_text_btn: gtk4::Button, )
```

- **What it does**: Executes `wire signals` on `PreviewPane`; calls `PreviewPane::open_file`, `PreviewPane::step_pdf_page`, `PreviewPane::adjust_pdf_dpi`, `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-381), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-475), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-487), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-495), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-48)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-preview-rs-previewpane-open_file-381"></a>

#### `PreviewPane::open_file` — `pub` ([L381–L448](../../../../src/hyprpilot/ui/preview.rs.html#381))

```rust,ignore
pub fn open_file(&self, path: &Path)
```

- **What it does**: Opens modal/resource for `open file` on `PreviewPane`; calls `PreviewPane::show_error`, `PreviewPane::load_web_uri`, `PreviewPane::load_web_html`, `PreviewPane::render_markdown`.
- **Calls**: [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-552), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-577), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-591), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-534), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-495), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-546), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-136), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-509), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-290)

<a id="fn-src-ui-preview-rs-previewpane-preview_inline-450"></a>

#### `PreviewPane::preview_inline` — `pub` ([L450–L473](../../../../src/hyprpilot/ui/preview.rs.html#450))

```rust,ignore
pub fn preview_inline(&self, kind: PreviewKind, title: &str, content: &str)
```

- **What it does**: Executes `preview inline` on `PreviewPane`; calls `PreviewPane::load_web_html`, `PreviewPane::render_markdown`, `PreviewPane::render_plain_text`, `wrap_svg_as_html`.
- **Calls**: [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-591), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-534), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-546), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-136)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-605)

<a id="fn-src-ui-preview-rs-previewpane-step_pdf_page-475"></a>

#### `PreviewPane::step_pdf_page` — `private` ([L475–L485](../../../../src/hyprpilot/ui/preview.rs.html#475))

```rust,ignore
fn step_pdf_page(&self, delta: i32)
```

- **What it does**: Executes `step pdf page` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-495)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-290)

<a id="fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-487"></a>

#### `PreviewPane::adjust_pdf_dpi` — `private` ([L487–L493](../../../../src/hyprpilot/ui/preview.rs.html#487))

```rust,ignore
fn adjust_pdf_dpi(&self, delta: i32)
```

- **What it does**: Executes `adjust pdf dpi` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-495)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-290)

<a id="fn-src-ui-preview-rs-previewpane-refresh_current_pdf-495"></a>

#### `PreviewPane::refresh_current_pdf` — `private` ([L495–L532](../../../../src/hyprpilot/ui/preview.rs.html#495))

```rust,ignore
fn refresh_current_pdf(&self)
```

- **What it does**: Rebuilds/refreshes `refresh current pdf` on `PreviewPane`; calls `PreviewPane::render_plain_text`, `PreviewPane::show_error`, `extract_pdf_text`, `state_dir`.
- **Calls**: [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-546), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-552), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-118), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-255), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-81)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-290), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-381), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-475), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-487)

<a id="fn-src-ui-preview-rs-previewpane-render_markdown-534"></a>

#### `PreviewPane::render_markdown` — `private` ([L534–L544](../../../../src/hyprpilot/ui/preview.rs.html#534))

```rust,ignore
fn render_markdown(&self, md: &str)
```

- **What it does**: Renders `render markdown` on `PreviewPane`; calls `render_markdown_widgets`.
- **Calls**: [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-362)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-381), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-450)

<a id="fn-src-ui-preview-rs-previewpane-render_plain_text-546"></a>

#### `PreviewPane::render_plain_text` — `private` ([L546–L550](../../../../src/hyprpilot/ui/preview.rs.html#546))

```rust,ignore
fn render_plain_text(&self, txt: &str)
```

- **What it does**: Renders `render plain text` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-381), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-450), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-495), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-591)

<a id="fn-src-ui-preview-rs-previewpane-show_error-552"></a>

#### `PreviewPane::show_error` — `private` ([L552–L556](../../../../src/hyprpilot/ui/preview.rs.html#552))

```rust,ignore
fn show_error(&self, msg: &str)
```

- **What it does**: Executes `show error` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-381), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-495), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-577)

<a id="fn-src-ui-preview-rs-previewpane-ensure_webview-559"></a>

#### `PreviewPane::ensure_webview` — `private` ([L559–L575](../../../../src/hyprpilot/ui/preview.rs.html#559))

```rust,ignore
fn ensure_webview(&self) -> webkit6::WebView
```

- **What it does**: Executes `ensure webview` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-577), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-591)

<a id="fn-src-ui-preview-rs-previewpane-load_web_uri-577"></a>

#### `PreviewPane::load_web_uri` — `private` ([L577–L589](../../../../src/hyprpilot/ui/preview.rs.html#577))

```rust,ignore
fn load_web_uri(&self, uri: &str)
```

- **What it does**: Loads persisted data for `load web uri` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::show_error`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-559), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-552)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-381)

<a id="fn-src-ui-preview-rs-previewpane-load_web_html-591"></a>

#### `PreviewPane::load_web_html` — `private` ([L591–L603](../../../../src/hyprpilot/ui/preview.rs.html#591))

```rust,ignore
fn load_web_html(&self, html: &str)
```

- **What it does**: Loads persisted data for `load web html` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-559), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-546)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-381), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-450)

<a id="fn-src-ui-preview-rs-previewpane-self_test_preview-605"></a>

#### `PreviewPane::self_test_preview` — `pub` ([L605–L637](../../../../src/hyprpilot/ui/preview.rs.html#605))

```rust,ignore
pub fn self_test_preview(&self)
```

- **What it does**: Executes `self test preview` on `PreviewPane`; calls `PreviewPane::preview_inline`.
- **Calls**: [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-450)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-578)

<a id="file-src-ui-web_portal-rs"></a>

## File: `src/ui/web_portal.rs` (324 lines) — [View Full Source](../../../../src/hyprpilot/ui/web_portal.rs.html)

### Data Structures, Enums & Constants

- **`struct WebPortalPane`** (`pub`, [L9–L14](../../../../src/hyprpilot/ui/web_portal.rs.html#9))
  - *Fields*: `root: gtk4::Box`, `config: Rc<RefCell<AppConfig>>`, `inner: Rc<RefCell<PortalState>>`
- **`struct PortalState`** (`private`, [L17–L27](../../../../src/hyprpilot/ui/web_portal.rs.html#17))
  - *Fields*: `session: webkit6::NetworkSession`, `stack: gtk4::Stack`, `views: HashMap<String, webkit6::WebView>`, `urls: HashMap<String, String>`, `buttons: HashMap<String, gtk4::ToggleButton>`, `tab_bar: gtk4::Box`, `active_id: String`, `url_label: gtk4::Label`, `syncing: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-web_portal-rs-webportalpane-new-30"></a>

#### `WebPortalPane::new` — `pub` ([L30–L172](../../../../src/hyprpilot/ui/web_portal.rs.html#30))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>) -> Self
```

- **What it does**: Constructs a new instance `new` on `WebPortalPane`; calls `WebPortalPane::rebuild_tabs`, `data_dir`.
- **Calls**: [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-182), [`data_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-data_dir-249)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-578)

<a id="fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-174"></a>

#### `WebPortalPane::ensure_active_loaded` — `pub` ([L174–L180](../../../../src/hyprpilot/ui/web_portal.rs.html#174))

```rust,ignore
pub fn ensure_active_loaded(&self)
```

- **What it does**: Executes `ensure active loaded` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32)

<a id="fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-182"></a>

#### `WebPortalPane::rebuild_tabs` — `pub` ([L182–L237](../../../../src/hyprpilot/ui/web_portal.rs.html#182))

```rust,ignore
pub fn rebuild_tabs(&self)
```

- **What it does**: Executes `rebuild tabs` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-578), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-30)

<a id="fn-src-ui-web_portal-rs-webportalpane-activate_portal-240"></a>

#### `WebPortalPane::activate_portal` — `private` ([L240–L313](../../../../src/hyprpilot/ui/web_portal.rs.html#240))

```rust,ignore
fn activate_portal( inner: &Rc<RefCell<PortalState>>, config: &Rc<RefCell<AppConfig>>, id: &str, )
```

- **What it does**: Executes `activate portal` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-portalstate-current_view-318"></a>

#### `PortalState::current_view` — `private` ([L318–L320](../../../../src/hyprpilot/ui/web_portal.rs.html#318))

```rust,ignore
fn current_view(&self) -> Option<&webkit6::WebView>
```

- **What it does**: Executes `current view` on `PortalState`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-_keep_portal_entry_used-324"></a>

#### `_keep_portal_entry_used` — `private` ([L324–L324](../../../../src/hyprpilot/ui/web_portal.rs.html#324))

```rust,ignore
fn _keep_portal_entry_used(_: PortalEntry)
```

- **What it does**: Executes ` keep portal entry used`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="file-src-ui-settings-rs"></a>

## File: `src/ui/settings.rs` (1076 lines) — [View Full Source](../../../../src/hyprpilot/ui/settings.rs.html)

### Data Structures, Enums & Constants

- **`const HOTKEY_PRESETS`** (`private`, [L16–L16](../../../../src/hyprpilot/ui/settings.rs.html#16))
- **`enum RecordTarget`** (`private`, [L29–L33](../../../../src/hyprpilot/ui/settings.rs.html#29))
  - *Variants*: `None`, `Gui`, `Tui`
- **`type RecordedCb`** (`private`, [L118–L118](../../../../src/hyprpilot/ui/settings.rs.html#118))

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-settings-rs-show_settings_dialog-35"></a>

#### `show_settings_dialog` — `pub` ([L35–L116](../../../../src/hyprpilot/ui/settings.rs.html#35))

```rust,ignore
pub fn show_settings_dialog<F>( parent: &adw::ApplicationWindow, config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: F, ) where F: Fn(&AppConfig) + 'static,
```

- **What it does**: Executes `show settings dialog`; calls `AppConfig::save`, `build_general_page`, `build_providers_page`, `build_portals_page`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-390), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-120), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-456), [`build_portals_page`](#fn-src-ui-settings-rs-build_portals_page-838), [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-996)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-578)

<a id="fn-src-ui-settings-rs-build_general_page-120"></a>

#### `build_general_page` — `private` ([L120–L454](../../../../src/hyprpilot/ui/settings.rs.html#120))

```rust,ignore
fn build_general_page( config: Rc<RefCell<AppConfig>>, recording: Rc<Cell<RecordTarget>>, ) -> (adw::PreferencesPage, RecordedCb)
```

- **What it does**: Constructs and wires `build general page`; calls `build_hotkey_selector_row`, `format_hyprland_hotkey`, `update_hotkey_row_widgets`, `sync_hyprland_config`.
- **Calls**: [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-961), [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-431), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-987), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-624), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-18)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)

<a id="fn-src-ui-settings-rs-build_providers_page-456"></a>

#### `build_providers_page` — `private` ([L456–L836](../../../../src/hyprpilot/ui/settings.rs.html#456))

```rust,ignore
fn build_providers_page(config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build providers page`; calls `AppConfig::save`, `auth_to_idx`, `idx_to_auth`, `parse_headers`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-390), [`auth_to_idx`](#fn-src-ui-settings-rs-auth_to_idx-929), [`idx_to_auth`](#fn-src-ui-settings-rs-idx_to_auth-938), [`parse_headers`](#fn-src-ui-settings-rs-parse_headers-947), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)

<a id="fn-src-ui-settings-rs-build_portals_page-838"></a>

#### `build_portals_page` — `private` ([L838–L927](../../../../src/hyprpilot/ui/settings.rs.html#838))

```rust,ignore
fn build_portals_page(config: Rc<RefCell<AppConfig>>) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build portals page`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-390)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35)

<a id="fn-src-ui-settings-rs-auth_to_idx-929"></a>

#### `auth_to_idx` — `private` ([L929–L936](../../../../src/hyprpilot/ui/settings.rs.html#929))

```rust,ignore
fn auth_to_idx(mode: &AuthMode) -> u32
```

- **What it does**: Executes `auth to idx`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-456)

<a id="fn-src-ui-settings-rs-idx_to_auth-938"></a>

#### `idx_to_auth` — `private` ([L938–L945](../../../../src/hyprpilot/ui/settings.rs.html#938))

```rust,ignore
fn idx_to_auth(idx: u32) -> AuthMode
```

- **What it does**: Executes `idx to auth`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-456)

<a id="fn-src-ui-settings-rs-parse_headers-947"></a>

#### `parse_headers` — `private` ([L947–L959](../../../../src/hyprpilot/ui/settings.rs.html#947))

```rust,ignore
fn parse_headers(raw: &str) -> BTreeMap<String, String>
```

- **What it does**: Parses input into structured types for `parse headers`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-456)

<a id="fn-src-ui-settings-rs-build_hotkey_selector_row-961"></a>

#### `build_hotkey_selector_row` — `private` ([L961–L985](../../../../src/hyprpilot/ui/settings.rs.html#961))

```rust,ignore
fn build_hotkey_selector_row( title: &str, initial_hotkey: &str, ) -> (adw::ActionRow, gtk4::DropDown, gtk4::ToggleButton)
```

- **What it does**: Constructs and wires `build hotkey selector row`; calls `format_hyprland_hotkey`, `update_hotkey_row_widgets`.
- **Calls**: [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-431), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-987)
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-120)

<a id="fn-src-ui-settings-rs-update_hotkey_row_widgets-987"></a>

#### `update_hotkey_row_widgets` — `private` ([L987–L994](../../../../src/hyprpilot/ui/settings.rs.html#987))

```rust,ignore
fn update_hotkey_row_widgets(row: &adw::ActionRow, dd: &gtk4::DropDown, norm_hotkey: &str)
```

- **What it does**: Executes `update hotkey row widgets`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-120), [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-961)

<a id="fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-996"></a>

#### `gdk_event_to_hyprland_combo` — `private` ([L996–L1051](../../../../src/hyprpilot/ui/settings.rs.html#996))

```rust,ignore
fn gdk_event_to_hyprland_combo( key: gtk4::gdk::Key, mods: gtk4::gdk::ModifierType, ) -> Option<String>
```

- **What it does**: Executes `gdk event to hyprland combo`.
- **Calls**: *none (leaf)*
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-35), [`[test] converts_gdk_combo_to_hyprland_format`](#fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1059)

### Unit / Integration Tests

<a id="fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1059"></a>
- **`converts_gdk_combo_to_hyprland_format`** ([L1059–L1075](../../../../src/hyprpilot/ui/settings.rs.html#1059)) — Automated test verifying: converts gdk combo to hyprland format. Exercises: [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-996)

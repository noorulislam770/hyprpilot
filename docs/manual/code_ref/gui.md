# Code Reference: GTK4 / Libadwaita GUI & Web Portals

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/main.rs`](#file-src-main-rs) ([src](../../../../src/hyprpilot_bin/main.rs.html)) | 214 | 0 | 2 | 0 |
| [`src/ui/mod.rs`](#file-src-ui-mod-rs) ([src](../../../../src/hyprpilot/ui/mod.rs.html)) | 95 | 2 | 5 | 0 |
| [`src/ui/window.rs`](#file-src-ui-window-rs) ([src](../../../../src/hyprpilot/ui/window.rs.html)) | 1798 | 0 | 11 | 0 |
| [`src/ui/native_chat.rs`](#file-src-ui-native_chat-rs) ([src](../../../../src/hyprpilot/ui/native_chat.rs.html)) | 2982 | 5 | 74 | 5 |
| [`src/ui/markdown_gtk.rs`](#file-src-ui-markdown_gtk-rs) ([src](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 922 | 4 | 16 | 1 |
| [`src/ui/preview.rs`](#file-src-ui-preview-rs) ([src](../../../../src/hyprpilot/ui/preview.rs.html)) | 800 | 2 | 19 | 0 |
| [`src/ui/web_portal.rs`](#file-src-ui-web_portal-rs) ([src](../../../../src/hyprpilot/ui/web_portal.rs.html)) | 762 | 3 | 8 | 0 |
| [`src/ui/settings.rs`](#file-src-ui-settings-rs) ([src](../../../../src/hyprpilot/ui/settings.rs.html)) | 1633 | 3 | 12 | 1 |

<a id="file-src-main-rs"></a>

## File: `src/main.rs` (214 lines) — [View Full Source](../../../../src/hyprpilot_bin/main.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-main-rs-main-19"></a>

#### `main` — `private` ([L19–L121](../../../../src/hyprpilot_bin/main.rs.html#19))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `configure_windows_gtk_runtime`, `run_daemon`, `load_css`, `run_gui_self_test`.
- **Calls**: [`configure_windows_gtk_runtime`](#fn-src-main-rs-configure_windows_gtk_runtime-130), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-655), [`load_css`](#fn-src-ui-mod-rs-load_css-31), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750), [`send_ipc_command`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-send_ipc_command-258), [`restore_geometry_when_mapped`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-294), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-449), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-690), [`toggle_or_launch`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_or_launch-354), [`hide_window`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-hide_window-284), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-26)
- **Called by**: *entry point / closure / external*

<a id="fn-src-main-rs-configure_windows_gtk_runtime-130"></a>

#### `configure_windows_gtk_runtime` — `private` ([L130–L214](../../../../src/hyprpilot_bin/main.rs.html#130))

```rust,ignore
fn configure_windows_gtk_runtime()
```

- **What it does**: Configures bundled GTK4/GLib/GDK-Pixbuf environment paths on Windows before GTK initializes. Portable Windows builds ship `share/glib-2.0/schemas`, `lib/gdk-pixbuf-2.0`, and DLLs next to `hyprpilot.exe`. Without setting these variables explicitly, launching `hyprpilot.exe` from another working directory (or via PATH/Start Menu) causes GLib/GTK4 to abort looking for MSYS2 build-machine paths, or crash on incompatible WGL/Vulkan drivers.
- **Calls**: [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-299)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-19)

<a id="file-src-ui-mod-rs"></a>

## File: `src/ui/mod.rs` (95 lines) — [View Full Source](../../../../src/hyprpilot/ui/mod.rs.html)

> GTK4 / Libadwaita desktop GUI visual engine: chat surface, Markdown widgets with inline artifacts, the in-chat preview viewer, bundled icons, and WebKit portals.

### Data Structures, Enums & Constants

- **`const DARK_CSS`** (`private`, [L18–L18](../../../../src/hyprpilot/ui/mod.rs.html#18))
- **`const LIGHT_CSS`** (`private`, [L19–L19](../../../../src/hyprpilot/ui/mod.rs.html#19))

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-mod-rs-apply_theme_mode-21"></a>

#### `apply_theme_mode` — `pub` ([L21–L29](../../../../src/hyprpilot/ui/mod.rs.html#21))

```rust,ignore
pub fn apply_theme_mode(mode: &str)
```

- **What it does**: Executes `apply theme mode`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-171)

<a id="fn-src-ui-mod-rs-load_css-31"></a>

#### `load_css` — `pub` ([L31–L50](../../../../src/hyprpilot/ui/mod.rs.html#31))

```rust,ignore
pub fn load_css()
```

- **What it does**: Loads persisted data for `load css`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-19)

<a id="fn-src-ui-mod-rs-open_uri_external-54"></a>

#### `open_uri_external` — `pub` ([L54–L60](../../../../src/hyprpilot/ui/mod.rs.html#54))

```rust,ignore
pub fn open_uri_external(uri: &str)
```

- **What it does**: Opens `uri` in the user's default handler through GTK (portal-aware, no child process left to reap, works outside Hyprland/xdg-utils setups).
- **Calls**: *none (leaf)*
- **Called by**: [`open_html_in_browser`](#fn-src-ui-mod-rs-open_html_in_browser-63), [`show_onboarding_dialog`](#fn-src-ui-window-rs-show_onboarding_dialog-1368), [`show_bug_report_dialog`](#fn-src-ui-window-rs-show_bug_report_dialog-1466), [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-757), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-720), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-50), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-741)

<a id="fn-src-ui-mod-rs-open_html_in_browser-63"></a>

#### `open_html_in_browser` — `pub` ([L63–L84](../../../../src/hyprpilot/ui/mod.rs.html#63))

```rust,ignore
pub fn open_html_in_browser(html: &str, stem: &str)
```

- **What it does**: Writes an HTML document to a temporary `.html` file and opens it in the user's default browser.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`inline_web_preview`](#fn-src-ui-markdown_gtk-rs-inline_web_preview-817)

<a id="fn-src-ui-mod-rs-copy_to_clipboard-86"></a>

#### `copy_to_clipboard` — `pub` ([L86–L95](../../../../src/hyprpilot/ui/mod.rs.html#86))

```rust,ignore
pub fn copy_to_clipboard(text: &str)
```

- **What it does**: Executes `copy to clipboard`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1407), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-499), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-319), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-50)

<a id="file-src-ui-window-rs"></a>

## File: `src/ui/window.rs` (1798 lines) — [View Full Source](../../../../src/hyprpilot/ui/window.rs.html)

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

#### `build_main_window_inner` — `private` ([L33–L1165](../../../../src/hyprpilot/ui/window.rs.html#33))

```rust,ignore
fn build_main_window_inner( app: &adw::Application, enable_ipc: bool, initial_preview: Option<&str>, ) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window inner`; calls `NativeChatPane::active_conversation_id`, `NativeChatPane::show_status_banner`, `NativeChatPane::select_conversation_by_id`, `PreviewPane::set_on_close`.
- **Calls**: [`NativeChatPane::active_conversation_id`](#fn-src-ui-native_chat-rs-nativechatpane-active_conversation_id-1502), [`NativeChatPane::show_status_banner`](#fn-src-ui-native_chat-rs-nativechatpane-show_status_banner-1513), [`NativeChatPane::select_conversation_by_id`](#fn-src-ui-native_chat-rs-nativechatpane-select_conversation_by_id-1506), [`PreviewPane::set_on_close`](#fn-src-ui-preview-rs-previewpane-set_on_close-308), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-421), [`WebPortalPane::ensure_active_loaded`](#fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-430), [`NativeChatPane::set_on_preview`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-1126), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-543), [`NativeChatPane::set_on_title_change`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-1122), [`NativeChatPane::set_on_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_conversation_opened-1132), [`WebPortalPane::set_on_portal_change`](#fn-src-ui-web_portal-rs-webportalpane-set_on_portal_change-419), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-1156), [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-1143), [`NativeChatPane::set_sidebar_open`](#fn-src-ui-native_chat-rs-nativechatpane-set_sidebar_open-1361), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1348), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1534), [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-1148), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-443), [`NativeChatPane::set_on_open_settings`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_open_settings-1519), [`NativeChatPane::set_on_open_guide`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_open_guide-1523), [`NativeChatPane::open_provider_picker`](#fn-src-ui-native_chat-rs-nativechatpane-open_provider_picker-1370), [`NativeChatPane::open_model_picker`](#fn-src-ui-native_chat-rs-nativechatpane-open_model_picker-1376), [`NativeChatPane::focus_search`](#fn-src-ui-native_chat-rs-nativechatpane-focus_search-1352), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-1720), [`NativeChatPane::toggle_agent_mode`](#fn-src-ui-native_chat-rs-nativechatpane-toggle_agent_mode-1387), [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1444), [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1448), [`PreviewPane::prompt_open_file`](#fn-src-ui-preview-rs-previewpane-prompt_open_file-313), [`NativeChatPane::toggle_linux_quick`](#fn-src-ui-native_chat-rs-nativechatpane-toggle_linux_quick-1382), [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1407), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1396), [`NativeChatPane::is_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1392), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-1759), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1729), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-490), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-21), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-50), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-52), [`quit_app`](#fn-src-ui-window-rs-quit_app-1183), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`show_bug_report_dialog`](#fn-src-ui-window-rs-show_bug_report_dialog-1466), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1188), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-1167), [`toggle_fullscreen`](#fn-src-ui-window-rs-toggle_fullscreen-1258), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66), [`show_onboarding_dialog`](#fn-src-ui-window-rs-show_onboarding_dialog-1368), [`show_shortcuts_dialog`](#fn-src-ui-window-rs-show_shortcuts_dialog-1266)
- **Called by**: [`build_main_window`](#fn-src-ui-window-rs-build_main_window-22), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-26), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750)

<a id="fn-src-ui-window-rs-hide_to_background-1167"></a>

#### `hide_to_background` — `private` ([L1167–L1181](../../../../src/hyprpilot/ui/window.rs.html#1167))

```rust,ignore
fn hide_to_background(win: &adw::ApplicationWindow, app: &adw::Application)
```

- **What it does**: Executes `hide to background`; calls `snapshot_and_save_geometry`.
- **Calls**: [`snapshot_and_save_geometry`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-267)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1188)

<a id="fn-src-ui-window-rs-quit_app-1183"></a>

#### `quit_app` — `private` ([L1183–L1186](../../../../src/hyprpilot/ui/window.rs.html#1183))

```rust,ignore
fn quit_app(app: &adw::Application)
```

- **What it does**: Executes `quit app`; calls `socket_path`.
- **Calls**: [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-305)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1188)

<a id="fn-src-ui-window-rs-start_ipc_server-1188"></a>

#### `start_ipc_server` — `private` ([L1188–L1256](../../../../src/hyprpilot/ui/window.rs.html#1188))

```rust,ignore
fn start_ipc_server( win: adw::ApplicationWindow, app: adw::Application, preview_pane: Rc<PreviewPane>, set_preview_open: Rc<dyn Fn(bool)>, )
```

- **What it does**: Executes `start ipc server`; calls `PreviewPane::open_file`, `socket_path`, `expand_user_path`, `hide_to_background`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-421), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-305), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-1167), [`quit_app`](#fn-src-ui-window-rs-quit_app-1183)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-window-rs-toggle_fullscreen-1258"></a>

#### `toggle_fullscreen` — `private` ([L1258–L1264](../../../../src/hyprpilot/ui/window.rs.html#1258))

```rust,ignore
fn toggle_fullscreen(win: &adw::ApplicationWindow)
```

- **What it does**: Toggles state for `toggle fullscreen`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-window-rs-show_shortcuts_dialog-1266"></a>

#### `show_shortcuts_dialog` — `private` ([L1266–L1366](../../../../src/hyprpilot/ui/window.rs.html#1266))

```rust,ignore
fn show_shortcuts_dialog(parent: &adw::ApplicationWindow)
```

- **What it does**: Executes `show shortcuts dialog`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750)

<a id="fn-src-ui-window-rs-show_onboarding_dialog-1368"></a>

#### `show_onboarding_dialog` — `private` ([L1368–L1464](../../../../src/hyprpilot/ui/window.rs.html#1368))

```rust,ignore
fn show_onboarding_dialog<F: Fn() + 'static>(parent: &adw::ApplicationWindow, open_settings: F)
```

- **What it does**: Executes `show onboarding dialog`; calls `open_uri_external`, `config_path`.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-323)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-window-rs-show_bug_report_dialog-1466"></a>

#### `show_bug_report_dialog` — `private` ([L1466–L1748](../../../../src/hyprpilot/ui/window.rs.html#1466))

```rust,ignore
fn show_bug_report_dialog(parent: &adw::ApplicationWindow)
```

- **What it does**: Executes `show bug report dialog`; calls `open_uri_external`.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-window-rs-run_gui_self_test-1750"></a>

#### `run_gui_self_test` — `pub` ([L1750–L1798](../../../../src/hyprpilot/ui/window.rs.html#1750))

```rust,ignore
pub fn run_gui_self_test(app: &adw::Application)
```

- **What it does**: Executes `run gui self test`; calls `PreviewPane::self_test_preview`, `NativeChatPane::self_test_render_and_reset`, `NativeChatPane::toggle_linux_quick`, `NativeChatPane::clear_input`.
- **Calls**: [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-767), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-2876), [`NativeChatPane::toggle_linux_quick`](#fn-src-ui-native_chat-rs-nativechatpane-toggle_linux_quick-1382), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1396), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1534), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-443), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-490), [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-52), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176), [`show_shortcuts_dialog`](#fn-src-ui-window-rs-show_shortcuts_dialog-1266), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-50), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-19)

<a id="file-src-ui-native_chat-rs"></a>

## File: `src/ui/native_chat.rs` (2982 lines) — [View Full Source](../../../../src/hyprpilot/ui/native_chat.rs.html)

### Data Structures, Enums & Constants

- **`const RECENT_ROW_PREFIX`** (`private`, [L23–L23](../../../../src/hyprpilot/ui/native_chat.rs.html#23))
  - *Purpose*: Widget-name prefix identifying a Recents row; the conversation id follows it.
- **`enum RecencyGroup`** (`private`, [L27–L33](../../../../src/hyprpilot/ui/native_chat.rs.html#27))
  - *Purpose*: Recency groups shown as section headers in the Recents sidebar, newest first.
  - *Variants*: `Today`, `Yesterday`, `Previous7Days`, `Previous30Days`, `Older`
- **`const QUICK_SUGGESTIONS`** (`private`, [L95–L95](../../../../src/hyprpilot/ui/native_chat.rs.html#95))
- **`struct NativeChatPane`** (`pub`, [L103–L112](../../../../src/hyprpilot/ui/native_chat.rs.html#103))
  - *Fields*: `root: gtk4::Box`, `sidebar: gtk4::Box`, `state: Rc<RefCell<ChatState>>`, `config: Rc<RefCell<AppConfig>>`, `on_title_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`, `on_preview: Rc<RefCell<Option<PreviewCallback>>>`, `on_bg_activity: Rc<RefCell<Option<Rc<dyn Fn(usize)>>>>`, `on_conversation_opened: Rc<RefCell<Option<Rc<dyn Fn()>>>>`
- **`struct ChatState`** (`private`, [L114–L169](../../../../src/hyprpilot/ui/native_chat.rs.html#114))
  - *Fields*: `daemon: Option<DaemonHandle>`, `db_search: Option<HistoryDb>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `current_streaming: bool`, `pending_send: bool`, `pending_attachments: Vec<crate::attachments::Attachment>`, `attach_chips_box: gtk4::FlowBox`, `live_text: String`, `live_label: Option<gtk4::Label>`, `live_render_pending: bool`, `syncing: bool`, `w_badge: gtk4::Label`, `onboarding_card: gtk4::Box`, `on_open_settings: Option<Rc<dyn Fn()>>`, `on_open_guide: Option<Rc<dyn Fn()>>`, `sidebar_open: bool`, `welcome_recent_box: gtk4::Box`, `welcome_recent_flow: gtk4::FlowBox`, `history_list: gtk4::ListBox`, `row_titles: std::collections::HashMap<i64, String>`, `reconnecting: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-native_chat-rs-recencygroup-label-36"></a>

#### `RecencyGroup::label` — `private` ([L36–L44](../../../../src/hyprpilot/ui/native_chat.rs.html#36))

```rust,ignore
fn label(self) -> &'static str
```

- **What it does**: Executes `label` on `RecencyGroup`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176)

<a id="fn-src-ui-native_chat-rs-recency_group-49"></a>

#### `recency_group` — `private` ([L49–L61](../../../../src/hyprpilot/ui/native_chat.rs.html#49))

```rust,ignore
fn recency_group(updated_at: &str, today: chrono::NaiveDate) -> RecencyGroup
```

- **What it does**: Buckets an RFC 3339 timestamp by local calendar day relative to `today`. Unparseable or missing timestamps fall into `RecencyGroup::Older`.
- **Calls**: *none (leaf)*
- **Called by**: [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768), [`[test] recency_groups_follow_local_calendar_days`](#fn-src-ui-native_chat-rs-recency_groups_follow_local_calendar_days-2930), [`[test] missing_or_bad_timestamps_are_grouped_as_older`](#fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-2959)

<a id="fn-src-ui-native_chat-rs-short_timestamp-64"></a>

#### `short_timestamp` — `private` ([L64–L74](../../../../src/hyprpilot/ui/native_chat.rs.html#64))

```rust,ignore
fn short_timestamp(updated_at: &str, today: chrono::NaiveDate) -> Option<String>
```

- **What it does**: Short human label for a timestamp, used in row tooltips ("14:05", "Mon", "28 Nov").
- **Calls**: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768), [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2018), [`[test] missing_or_bad_timestamps_are_grouped_as_older`](#fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-2959), [`[test] short_timestamps_use_time_today_and_dates_later`](#fn-src-ui-native_chat-rs-short_timestamps_use_time_today_and_dates_later-2967)

<a id="fn-src-ui-native_chat-rs-greeting_for_hour-77"></a>

#### `greeting_for_hour` — `private` ([L77–L84](../../../../src/hyprpilot/ui/native_chat.rs.html#77))

```rust,ignore
fn greeting_for_hour(hour: u32) -> &'static str
```

- **What it does**: Time-of-day greeting shown on the new-chat page.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176)

<a id="fn-src-ui-native_chat-rs-thread_column_width-89"></a>

#### `thread_column_width` — `private` ([L89–L93](../../../../src/hyprpilot/ui/native_chat.rs.html#89))

```rust,ignore
fn thread_column_width(available: i32) -> i32
```

- **What it does**: Width of the conversation column for a chat viewport of `available` px: about 84% of the space, never narrower than a comfortable reading width and capped so lines stay readable on ultra-wide windows.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176), [`[test] thread_column_scales_with_window_within_readable_bounds`](#fn-src-ui-native_chat-rs-thread_column_scales_with_window_within_readable_bounds-2950)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new-172"></a>

#### `NativeChatPane::new` — `pub` ([L172–L174](../../../../src/hyprpilot/ui/native_chat.rs.html#172))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>) -> Self
```

- **What it does**: Constructs a new instance `new` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176"></a>

#### `NativeChatPane::new_with_sync` — `pub` ([L176–L1009](../../../../src/hyprpilot/ui/native_chat.rs.html#176))

```rust,ignore
pub fn new_with_sync( config: Rc<RefCell<AppConfig>>, _runtime: Rc<Runtime>, enable_daemon: bool, ) -> Self
```

- **What it does**: Constructs a new instance `new with sync` on `NativeChatPane`; calls `AuthMode::requires_token`, `ProviderProfile::is_configured`, `RecencyGroup::label`, `HistoryDb::list_conversations`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`RecencyGroup::label`](#fn-src-ui-native_chat-rs-recencygroup-label-36), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-237), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2098), [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2842), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160), [`NativeChatPane::update_config_offline`](#fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-1113), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1534), [`NativeChatPane::attach_file_path`](#fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2203), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1034), [`greeting_for_hour`](#fn-src-ui-native_chat-rs-greeting_for_hour-77), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`thread_column_width`](#fn-src-ui-native_chat-rs-thread_column_width-89), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750)

<a id="fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1011"></a>

#### `NativeChatPane::attach_daemon_receiver` — `private` ([L1011–L1029](../../../../src/hyprpilot/ui/native_chat.rs.html#1011))

```rust,ignore
fn attach_daemon_receiver( &self, mut rx: tokio::sync::mpsc::UnboundedReceiver<DaemonEvent>, )
```

- **What it does**: Executes `attach daemon receiver` on `NativeChatPane`; calls `NativeChatPane::handle_daemon_event`, `NativeChatPane::connect_daemon_in_background`.
- **Calls**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1034)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1034)

<a id="fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1034"></a>

#### `NativeChatPane::connect_daemon_in_background` — `private` ([L1034–L1109](../../../../src/hyprpilot/ui/native_chat.rs.html#1034))

```rust,ignore
fn connect_daemon_in_background(&self, initial: bool)
```

- **What it does**: Connects (or reconnects) to `hyprpilotd` on a worker thread with exponential backoff. `initial` is the first connection at startup: it tries immediately and shows a neutral "Connecting" status instead of the disconnect warning.
- **Calls**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1011), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1995)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176), [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1011), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2098)

<a id="fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-1113"></a>

#### `NativeChatPane::update_config_offline` — `private` ([L1113–L1120](../../../../src/hyprpilot/ui/native_chat.rs.html#1113))

```rust,ignore
fn update_config_offline(&self, change: impl FnOnce(&mut AppConfig))
```

- **What it does**: Without a daemon the GUI writes `config.toml` itself: reload first so the change lands on the latest on-disk state rather than this window's possibly stale copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-449)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-1122"></a>

#### `NativeChatPane::set_on_title_change` — `pub` ([L1122–L1124](../../../../src/hyprpilot/ui/native_chat.rs.html#1122))

```rust,ignore
pub fn set_on_title_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on title change` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-1126"></a>

#### `NativeChatPane::set_on_preview` — `pub` ([L1126–L1128](../../../../src/hyprpilot/ui/native_chat.rs.html#1126))

```rust,ignore
pub fn set_on_preview<F: Fn(PreviewKind, String, String) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on preview` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_conversation_opened-1132"></a>

#### `NativeChatPane::set_on_conversation_opened` — `pub` ([L1132–L1134](../../../../src/hyprpilot/ui/native_chat.rs.html#1132))

```rust,ignore
pub fn set_on_conversation_opened<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Called whenever the user opens a chat (from Recents or New chat), so the window can bring the Chat view to the front and close an overlaid sidebar.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-1136"></a>

#### `NativeChatPane::emit_conversation_opened` — `private` ([L1136–L1141](../../../../src/hyprpilot/ui/native_chat.rs.html#1136))

```rust,ignore
fn emit_conversation_opened(&self)
```

- **What it does**: Executes `emit conversation opened` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1729), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2098)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-1143"></a>

#### `NativeChatPane::set_on_bg_activity` — `pub` ([L1143–L1146](../../../../src/hyprpilot/ui/native_chat.rs.html#1143))

```rust,ignore
pub fn set_on_bg_activity<F: Fn(usize) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on bg activity` on `NativeChatPane`; calls `NativeChatPane::emit_bg_activity`.
- **Calls**: [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-1166)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-1148"></a>

#### `NativeChatPane::notify_config_reloaded` — `pub` ([L1148–L1150](../../../../src/hyprpilot/ui/native_chat.rs.html#1148))

```rust,ignore
pub fn notify_config_reloaded(&self)
```

- **What it does**: Executes `notify config reloaded` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-1152"></a>

#### `NativeChatPane::send_daemon_cmd` — `pub` ([L1152–L1154](../../../../src/hyprpilot/ui/native_chat.rs.html#1152))

```rust,ignore
pub fn send_daemon_cmd(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon cmd` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160)
- **Called by**: [`NativeChatPane::select_conversation_by_id`](#fn-src-ui-native_chat-rs-nativechatpane-select_conversation_by_id-1506)

<a id="fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-1156"></a>

#### `NativeChatPane::select_active_portal` — `pub` ([L1156–L1158](../../../../src/hyprpilot/ui/native_chat.rs.html#1156))

```rust,ignore
pub fn select_active_portal(&self, id: &str)
```

- **What it does**: Executes `select active portal` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160"></a>

#### `NativeChatPane::send_daemon` — `private` ([L1160–L1164](../../../../src/hyprpilot/ui/native_chat.rs.html#1160))

```rust,ignore
fn send_daemon(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176), [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-1148), [`NativeChatPane::send_daemon_cmd`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-1152), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-1156), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-1720), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1729), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-1759), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2098), [`NativeChatPane::rename_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-2146), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-2181), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2301), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2341)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-1166"></a>

#### `NativeChatPane::emit_bg_activity` — `private` ([L1166–L1177](../../../../src/hyprpilot/ui/native_chat.rs.html#1166))

```rust,ignore
fn emit_bg_activity(&self)
```

- **What it does**: Executes `emit bg activity` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-1143), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_title-1179"></a>

#### `NativeChatPane::emit_title` — `private` ([L1179–L1183](../../../../src/hyprpilot/ui/native_chat.rs.html#1179))

```rust,ignore
fn emit_title(&self, title: &str)
```

- **What it does**: Executes `emit title` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1729), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2098), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2357), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422)

<a id="fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186"></a>

#### `NativeChatPane::wire_signals` — `private` ([L1186–L1346](../../../../src/hyprpilot/ui/native_chat.rs.html#1186))

```rust,ignore
fn wire_signals( &self, new_chat_btn: gtk4::Button, search_entry: gtk4::SearchEntry, send_btn: gtk4::Button, stop_btn: gtk4::Button, composer: gtk4::TextView, placeholder_lbl: gtk4::Label, linux_btn: gtk4::ToggleButton, provider_dropdown: gtk4::DropDown, model_dropdown: gtk4::DropDown, chip_buttons: Vec<(gtk4::Button, &'static str)>, )
```

- **What it does**: Executes `wire signals` on `NativeChatPane`; calls `NativeChatPane::new_chat`, `NativeChatPane::refresh_history`, `NativeChatPane::send_daemon`, `NativeChatPane::update_config_offline`.
- **Calls**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1729), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160), [`NativeChatPane::update_config_offline`](#fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-1113), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2269), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-1759), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2301), [`NativeChatPane::recall_prompt_history`](#fn-src-ui-native_chat-rs-nativechatpane-recall_prompt_history-1468), [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1407), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1396), [`NativeChatPane::is_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1392)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-52)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_input-1348"></a>

#### `NativeChatPane::focus_input` — `pub` ([L1348–L1350](../../../../src/hyprpilot/ui/native_chat.rs.html#1348))

```rust,ignore
pub fn focus_input(&self)
```

- **What it does**: Executes `focus input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1729), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2098)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_search-1352"></a>

#### `NativeChatPane::focus_search` — `pub` ([L1352–L1359](../../../../src/hyprpilot/ui/native_chat.rs.html#1352))

```rust,ignore
pub fn focus_search(&self)
```

- **What it does**: Executes `focus search` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_sidebar_open-1361"></a>

#### `NativeChatPane::set_sidebar_open` — `pub` ([L1361–L1368](../../../../src/hyprpilot/ui/native_chat.rs.html#1361))

```rust,ignore
pub fn set_sidebar_open(&self, open: bool)
```

- **What it does**: Executes `set sidebar open` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-open_provider_picker-1370"></a>

#### `NativeChatPane::open_provider_picker` — `pub` ([L1370–L1374](../../../../src/hyprpilot/ui/native_chat.rs.html#1370))

```rust,ignore
pub fn open_provider_picker(&self)
```

- **What it does**: Opens modal/resource for `open provider picker` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-open_model_picker-1376"></a>

#### `NativeChatPane::open_model_picker` — `pub` ([L1376–L1380](../../../../src/hyprpilot/ui/native_chat.rs.html#1376))

```rust,ignore
pub fn open_model_picker(&self)
```

- **What it does**: Opens modal/resource for `open model picker` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-toggle_linux_quick-1382"></a>

#### `NativeChatPane::toggle_linux_quick` — `pub` ([L1382–L1385](../../../../src/hyprpilot/ui/native_chat.rs.html#1382))

```rust,ignore
pub fn toggle_linux_quick(&self)
```

- **What it does**: Toggles state for `toggle linux quick` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750)

<a id="fn-src-ui-native_chat-rs-nativechatpane-toggle_agent_mode-1387"></a>

#### `NativeChatPane::toggle_agent_mode` — `pub` ([L1387–L1390](../../../../src/hyprpilot/ui/native_chat.rs.html#1387))

```rust,ignore
pub fn toggle_agent_mode(&self)
```

- **What it does**: Toggles state for `toggle agent mode` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1392"></a>

#### `NativeChatPane::is_streaming` — `pub` ([L1392–L1394](../../../../src/hyprpilot/ui/native_chat.rs.html#1392))

```rust,ignore
pub fn is_streaming(&self) -> bool
```

- **What it does**: Executes `is streaming` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186)

<a id="fn-src-ui-native_chat-rs-nativechatpane-clear_input-1396"></a>

#### `NativeChatPane::clear_input` — `pub` ([L1396–L1405](../../../../src/hyprpilot/ui/native_chat.rs.html#1396))

```rust,ignore
pub fn clear_input(&self)
```

- **What it does**: Executes `clear input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186)

<a id="fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1407"></a>

#### `NativeChatPane::copy_last_reply` — `pub` ([L1407–L1442](../../../../src/hyprpilot/ui/native_chat.rs.html#1407))

```rust,ignore
pub fn copy_last_reply(&self)
```

- **What it does**: Executes `copy last reply` on `NativeChatPane`; calls `copy_to_clipboard`.
- **Calls**: [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1444"></a>

#### `NativeChatPane::regenerate_last_reply` — `pub` ([L1444–L1446](../../../../src/hyprpilot/ui/native_chat.rs.html#1444))

```rust,ignore
pub fn regenerate_last_reply(&self)
```

- **What it does**: Executes `regenerate last reply` on `NativeChatPane`; calls `NativeChatPane::regenerate_last`.
- **Calls**: [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2341)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-2690)

<a id="fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1448"></a>

#### `NativeChatPane::edit_last_prompt` — `pub` ([L1448–L1466](../../../../src/hyprpilot/ui/native_chat.rs.html#1448))

```rust,ignore
pub fn edit_last_prompt(&self)
```

- **What it does**: Executes `edit last prompt` on `NativeChatPane`; calls `NativeChatPane::set_branch_target`, `NativeChatPane::load_into_composer`.
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2842), [`NativeChatPane::load_into_composer`](#fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-2848)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-recall_prompt_history-1468"></a>

#### `NativeChatPane::recall_prompt_history` — `private` ([L1468–L1500](../../../../src/hyprpilot/ui/native_chat.rs.html#1468))

```rust,ignore
fn recall_prompt_history(&self, delta: isize) -> bool
```

- **What it does**: Executes `recall prompt history` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186)

<a id="fn-src-ui-native_chat-rs-nativechatpane-active_conversation_id-1502"></a>

#### `NativeChatPane::active_conversation_id` — `pub` ([L1502–L1504](../../../../src/hyprpilot/ui/native_chat.rs.html#1502))

```rust,ignore
pub fn active_conversation_id(&self) -> Option<i64>
```

- **What it does**: Executes `active conversation id` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-select_conversation_by_id-1506"></a>

#### `NativeChatPane::select_conversation_by_id` — `pub` ([L1506–L1511](../../../../src/hyprpilot/ui/native_chat.rs.html#1506))

```rust,ignore
pub fn select_conversation_by_id(&self, cid: i64)
```

- **What it does**: Executes `select conversation by id` on `NativeChatPane`; calls `NativeChatPane::send_daemon_cmd`.
- **Calls**: [`NativeChatPane::send_daemon_cmd`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-1152)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-show_status_banner-1513"></a>

#### `NativeChatPane::show_status_banner` — `pub` ([L1513–L1517](../../../../src/hyprpilot/ui/native_chat.rs.html#1513))

```rust,ignore
pub fn show_status_banner(&self, text: &str)
```

- **What it does**: Executes `show status banner` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_open_settings-1519"></a>

#### `NativeChatPane::set_on_open_settings` — `pub` ([L1519–L1521](../../../../src/hyprpilot/ui/native_chat.rs.html#1519))

```rust,ignore
pub fn set_on_open_settings<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on open settings` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_open_guide-1523"></a>

#### `NativeChatPane::set_on_open_guide` — `pub` ([L1523–L1525](../../../../src/hyprpilot/ui/native_chat.rs.html#1523))

```rust,ignore
pub fn set_on_open_guide<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on open guide` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-1527"></a>

#### `NativeChatPane::refresh_onboarding_cta` — `pub` ([L1527–L1532](../../../../src/hyprpilot/ui/native_chat.rs.html#1527))

```rust,ignore
pub fn refresh_onboarding_cta(&self)
```

- **What it does**: Rebuilds/refreshes `refresh onboarding cta` on `NativeChatPane`; calls `AuthMode::requires_token`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1534), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1611)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1534"></a>

#### `NativeChatPane::sync_providers_from_config` — `pub` ([L1534–L1567](../../../../src/hyprpilot/ui/native_chat.rs.html#1534))

```rust,ignore
pub fn sync_providers_from_config(&self)
```

- **What it does**: Synchronizes state for `sync providers from config` on `NativeChatPane`; calls `NativeChatPane::refresh_onboarding_cta`, `NativeChatPane::sync_models_from_active_provider`.
- **Calls**: [`NativeChatPane::refresh_onboarding_cta`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-1527), [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-1569)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-2876)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-1569"></a>

#### `NativeChatPane::sync_models_from_active_provider` — `private` ([L1569–L1585](../../../../src/hyprpilot/ui/native_chat.rs.html#1569))

```rust,ignore
fn sync_models_from_active_provider(&self)
```

- **What it does**: Synchronizes state for `sync models from active provider` on `NativeChatPane`; calls `AppConfig::active_provider`, `NativeChatPane::apply_model_list`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-508), [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-1587)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1534)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-1587"></a>

#### `NativeChatPane::apply_model_list` — `private` ([L1587–L1609](../../../../src/hyprpilot/ui/native_chat.rs.html#1587))

```rust,ignore
fn apply_model_list(&self, models: Vec<String>, active_model: &str)
```

- **What it does**: Executes `apply model list` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-1569), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1611)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1611"></a>

#### `NativeChatPane::apply_global_state` — `private` ([L1611–L1718](../../../../src/hyprpilot/ui/native_chat.rs.html#1611))

```rust,ignore
fn apply_global_state(&self, gs: GlobalState)
```

- **What it does**: Executes `apply global state` on `NativeChatPane`; calls `NativeChatPane::refresh_onboarding_cta`, `AppConfig::active_provider`, `ProviderProfile::is_configured`, `NativeChatPane::apply_model_list`.
- **Calls**: [`NativeChatPane::refresh_onboarding_cta`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-1527), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-508), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-1587), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768), [`settings_dialog_open`](#fn-src-ui-settings-rs-settings_dialog_open-38), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-449)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422)

<a id="fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-1720"></a>

#### `NativeChatPane::fetch_models_for_active` — `pub` ([L1720–L1727](../../../../src/hyprpilot/ui/native_chat.rs.html#1720))

```rust,ignore
pub fn fetch_models_for_active(&self)
```

- **What it does**: Asynchronously fetches `fetch models for active` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_chat-1729"></a>

#### `NativeChatPane::new_chat` — `pub` ([L1729–L1757](../../../../src/hyprpilot/ui/native_chat.rs.html#1729))

```rust,ignore
pub fn new_chat(&self)
```

- **What it does**: Constructs a new instance `new chat` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::emit_conversation_opened`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1179), [`NativeChatPane::emit_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-1136), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1348), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-2910)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-2876)

<a id="fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-1759"></a>

#### `NativeChatPane::stop_streaming` — `pub` ([L1759–L1766](../../../../src/hyprpilot/ui/native_chat.rs.html#1759))

```rust,ignore
pub fn stop_streaming(&self)
```

- **What it does**: Executes `stop streaming` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768"></a>

#### `NativeChatPane::refresh_history` — `private` ([L1768–L2016](../../../../src/hyprpilot/ui/native_chat.rs.html#1768))

```rust,ignore
fn refresh_history(&self)
```

- **What it does**: Rebuilds/refreshes `refresh history` on `NativeChatPane`; calls `NativeChatPane::refresh_welcome_recents`, `HistoryDb::list_conversations`, `NativeChatPane::emit_bg_activity`, `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2018), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-237), [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-1166), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160), [`NativeChatPane::rename_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-2146), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-2181), [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1611), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1729), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2098), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2357), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2018"></a>

#### `NativeChatPane::refresh_welcome_recents` — `private` ([L2018–L2096](../../../../src/hyprpilot/ui/native_chat.rs.html#2018))

```rust,ignore
fn refresh_welcome_recents( &self, container: &gtk4::Box, flow: &gtk4::FlowBox, history: &[WireConversation], active_streams: &[ActiveStreamSummary], today: chrono::NaiveDate, )
```

- **What it does**: Rebuilds/refreshes `refresh welcome recents` on `NativeChatPane`; calls `NativeChatPane::load_conversation`, `short_timestamp`.
- **Calls**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2098), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2098"></a>

#### `NativeChatPane::load_conversation` — `private` ([L2098–L2123](../../../../src/hyprpilot/ui/native_chat.rs.html#2098))

```rust,ignore
fn load_conversation(&self, id: i64, title: &str)
```

- **What it does**: Loads persisted data for `load conversation` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::emit_conversation_opened`, `NativeChatPane::send_daemon`, `NativeChatPane::conversation_view_from_local_db`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1179), [`NativeChatPane::emit_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-1136), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160), [`NativeChatPane::conversation_view_from_local_db`](#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2126), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2357), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1034), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1348)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176), [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2018)

<a id="fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2126"></a>

#### `NativeChatPane::conversation_view_from_local_db` — `private` ([L2126–L2144](../../../../src/hyprpilot/ui/native_chat.rs.html#2126))

```rust,ignore
fn conversation_view_from_local_db(&self, id: i64, title: &str) -> Option<ConversationView>
```

- **What it does**: Builds a read-only conversation view from the local history database.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-269), [`wire_messages_from_db`](../daemon/index.html#fn-src-daemon-rs-wire_messages_from_db-77)
- **Called by**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2098)

<a id="fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-2146"></a>

#### `NativeChatPane::rename_conversation` — `private` ([L2146–L2179](../../../../src/hyprpilot/ui/native_chat.rs.html#2146))

```rust,ignore
fn rename_conversation(&self, id: i64, current_title: &str)
```

- **What it does**: Executes `rename conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768)

<a id="fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-2181"></a>

#### `NativeChatPane::delete_conversation` — `private` ([L2181–L2201](../../../../src/hyprpilot/ui/native_chat.rs.html#2181))

```rust,ignore
fn delete_conversation(&self, id: i64, title: &str)
```

- **What it does**: Deletes persisted record for `delete conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768)

<a id="fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2203"></a>

#### `NativeChatPane::attach_file_path` — `pub` ([L2203–L2219](../../../../src/hyprpilot/ui/native_chat.rs.html#2203))

```rust,ignore
pub fn attach_file_path(&self, path: &std::path::Path)
```

- **What it does**: Executes `attach file path` on `NativeChatPane`; calls `NativeChatPane::refresh_attachment_chips`.
- **Calls**: [`NativeChatPane::refresh_attachment_chips`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_attachment_chips-2221)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_attachment_chips-2221"></a>

#### `NativeChatPane::refresh_attachment_chips` — `private` ([L2221–L2267](../../../../src/hyprpilot/ui/native_chat.rs.html#2221))

```rust,ignore
fn refresh_attachment_chips(&self)
```

- **What it does**: Rebuilds/refreshes `refresh attachment chips` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::attach_file_path`](#fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2203), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2269)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2269"></a>

#### `NativeChatPane::send_current_prompt` — `private` ([L2269–L2299](../../../../src/hyprpilot/ui/native_chat.rs.html#2269))

```rust,ignore
fn send_current_prompt(&self)
```

- **What it does**: Serializes and transmits `send current prompt` on `NativeChatPane`; calls `NativeChatPane::refresh_attachment_chips`, `NativeChatPane::send_prompt_text`.
- **Calls**: [`NativeChatPane::refresh_attachment_chips`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_attachment_chips-2221), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2301)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2301"></a>

#### `NativeChatPane::send_prompt_text` — `private` ([L2301–L2339](../../../../src/hyprpilot/ui/native_chat.rs.html#2301))

```rust,ignore
fn send_prompt_text(&self, text: &str)
```

- **What it does**: Serializes and transmits `send prompt text` on `NativeChatPane`; calls `NativeChatPane::set_branch_target`, `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2842), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2269)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2341"></a>

#### `NativeChatPane::regenerate_last` — `private` ([L2341–L2354](../../../../src/hyprpilot/ui/native_chat.rs.html#2341))

```rust,ignore
fn regenerate_last(&self)
```

- **What it does**: Executes `regenerate last` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1160)
- **Called by**: [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1444), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2357"></a>

#### `NativeChatPane::apply_conversation_view` — `private` ([L2357–L2420](../../../../src/hyprpilot/ui/native_chat.rs.html#2357))

```rust,ignore
fn apply_conversation_view(&self, cv: ConversationView)
```

- **What it does**: Replaces the visible thread with `cv` (daemon sync or local-DB fallback).
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2842), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1179), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-2607), [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-2657), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-2856), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-2910)
- **Called by**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2098), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422)

<a id="fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422"></a>

#### `NativeChatPane::handle_daemon_event` — `private` ([L2422–L2584](../../../../src/hyprpilot/ui/native_chat.rs.html#2422))

```rust,ignore
fn handle_daemon_event(&self, ev: DaemonEvent)
```

- **What it does**: Dispatches and processes `handle daemon event` on `NativeChatPane`; calls `NativeChatPane::apply_global_state`, `NativeChatPane::apply_conversation_view`, `NativeChatPane::emit_title`, `NativeChatPane::append_rendered_message`.
- **Calls**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1611), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2357), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1179), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-2607), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-2856), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1768), [`NativeChatPane::schedule_live_render`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-2641), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-2690), [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-2864)
- **Called by**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1011)

<a id="fn-src-ui-native_chat-rs-nativechatpane-assistant_header-2587"></a>

#### `NativeChatPane::assistant_header` — `private` ([L2587–L2605](../../../../src/hyprpilot/ui/native_chat.rs.html#2587))

```rust,ignore
fn assistant_header(model: Option<&str>) -> gtk4::Box
```

- **What it does**: Avatar + name + model chip row shown above every assistant reply.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-2607"></a>

#### `NativeChatPane::append_streaming_placeholder` — `private` ([L2607–L2638](../../../../src/hyprpilot/ui/native_chat.rs.html#2607))

```rust,ignore
fn append_streaming_placeholder(&self, _provider_name: &str, model: &str) -> gtk4::Label
```

- **What it does**: Appends rendered widget/element for `append streaming placeholder` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2357), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422)

<a id="fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-2641"></a>

#### `NativeChatPane::schedule_live_render` — `private` ([L2641–L2655](../../../../src/hyprpilot/ui/native_chat.rs.html#2641))

```rust,ignore
fn schedule_live_render(&self)
```

- **What it does**: Schedules a throttled live Markdown render of the streaming reply.
- **Calls**: [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-2657)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422)

<a id="fn-src-ui-native_chat-rs-nativechatpane-render_live_now-2657"></a>

#### `NativeChatPane::render_live_now` — `private` ([L2657–L2688](../../../../src/hyprpilot/ui/native_chat.rs.html#2657))

```rust,ignore
fn render_live_now(&self)
```

- **What it does**: Renders `render live now` on `NativeChatPane`; calls `NativeChatPane::scroll_to_bottom_if_following`, `render_markdown_widgets_with_preview`.
- **Calls**: [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-2864), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2357), [`NativeChatPane::schedule_live_render`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-2641)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-2690"></a>

#### `NativeChatPane::append_error_bubble` — `private` ([L2690–L2720](../../../../src/hyprpilot/ui/native_chat.rs.html#2690))

```rust,ignore
fn append_error_bubble(&self, msg: &str)
```

- **What it does**: Appends rendered widget/element for `append error bubble` on `NativeChatPane`; calls `NativeChatPane::regenerate_last_reply`.
- **Calls**: [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1444)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722"></a>

#### `NativeChatPane::append_rendered_message` — `private` ([L2722–L2815](../../../../src/hyprpilot/ui/native_chat.rs.html#2722))

```rust,ignore
fn append_rendered_message( &self, role: &str, content: &str, model_badge: Option<&str>, stats: Option<&ResponseStats>, is_latest_reply: bool, msg_index: Option<usize>, )
```

- **What it does**: Appends rendered widget/element for `append rendered message` on `NativeChatPane`; calls `NativeChatPane::append_error_bubble`, `NativeChatPane::set_branch_target`, `NativeChatPane::load_into_composer`, `NativeChatPane::demote_previous_latest_reply`.
- **Calls**: [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-2690), [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2842), [`NativeChatPane::load_into_composer`](#fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-2848), [`NativeChatPane::demote_previous_latest_reply`](#fn-src-ui-native_chat-rs-nativechatpane-demote_previous_latest_reply-2818), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2341), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-499), [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-488), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2357), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-2876)

<a id="fn-src-ui-native_chat-rs-nativechatpane-demote_previous_latest_reply-2818"></a>

#### `NativeChatPane::demote_previous_latest_reply` — `private` ([L2818–L2838](../../../../src/hyprpilot/ui/native_chat.rs.html#2818))

```rust,ignore
fn demote_previous_latest_reply(&self)
```

- **What it does**: Only the newest reply keeps its Regenerate button and always-visible action bar.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-2842"></a>

#### `NativeChatPane::set_branch_target` — `private` ([L2842–L2846](../../../../src/hyprpilot/ui/native_chat.rs.html#2842))

```rust,ignore
fn set_branch_target(&self, target: Option<(i64, usize)>)
```

- **What it does**: Puts an earlier prompt back into the composer so it can be edited and re-sent. Arms (or clears) "edit earlier message" mode and its banner above the composer.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-176), [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1448), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2301), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2357), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-2848"></a>

#### `NativeChatPane::load_into_composer` — `private` ([L2848–L2854](../../../../src/hyprpilot/ui/native_chat.rs.html#2848))

```rust,ignore
fn load_into_composer(&self, text: &str)
```

- **What it does**: Loads persisted data for `load into composer` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1448), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-2856"></a>

#### `NativeChatPane::scroll_to_bottom` — `pub` ([L2856–L2862](../../../../src/hyprpilot/ui/native_chat.rs.html#2856))

```rust,ignore
pub fn scroll_to_bottom(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2357), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-2864"></a>

#### `NativeChatPane::scroll_to_bottom_if_following` — `pub` ([L2864–L2874](../../../../src/hyprpilot/ui/native_chat.rs.html#2864))

```rust,ignore
pub fn scroll_to_bottom_if_following(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom if following` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2422), [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-2657)

<a id="fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-2876"></a>

#### `NativeChatPane::self_test_render_and_reset` — `pub` ([L2876–L2907](../../../../src/hyprpilot/ui/native_chat.rs.html#2876))

```rust,ignore
pub fn self_test_render_and_reset(&self)
```

- **What it does**: Executes `self test render and reset` on `NativeChatPane`; calls `NativeChatPane::append_rendered_message`, `NativeChatPane::sync_providers_from_config`, `NativeChatPane::new_chat`.
- **Calls**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1534), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1729)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750)

<a id="fn-src-ui-native_chat-rs-clear_box-2910"></a>

#### `clear_box` — `private` ([L2910–L2914](../../../../src/hyprpilot/ui/native_chat.rs.html#2910))

```rust,ignore
fn clear_box(container: &gtk4::Box)
```

- **What it does**: Executes `clear box`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-1729), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2357)

### Unit / Integration Tests

<a id="fn-src-ui-native_chat-rs-rfc3339_local-2921"></a>
- **`rfc3339_local`** ([L2921–L2927](../../../../src/hyprpilot/ui/native_chat.rs.html#2921)) — Automated test verifying: rfc3339 local. Exercises: *self-contained*
<a id="fn-src-ui-native_chat-rs-recency_groups_follow_local_calendar_days-2930"></a>
- **`recency_groups_follow_local_calendar_days`** ([L2930–L2947](../../../../src/hyprpilot/ui/native_chat.rs.html#2930)) — Automated test verifying: recency groups follow local calendar days. Exercises: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49)
<a id="fn-src-ui-native_chat-rs-thread_column_scales_with_window_within_readable_bounds-2950"></a>
- **`thread_column_scales_with_window_within_readable_bounds`** ([L2950–L2956](../../../../src/hyprpilot/ui/native_chat.rs.html#2950)) — Automated test verifying: thread column scales with window within readable bounds. Exercises: [`thread_column_width`](#fn-src-ui-native_chat-rs-thread_column_width-89)
<a id="fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-2959"></a>
- **`missing_or_bad_timestamps_are_grouped_as_older`** ([L2959–L2964](../../../../src/hyprpilot/ui/native_chat.rs.html#2959)) — Automated test verifying: missing or bad timestamps are grouped as older. Exercises: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
<a id="fn-src-ui-native_chat-rs-short_timestamps_use_time_today_and_dates_later-2967"></a>
- **`short_timestamps_use_time_today_and_dates_later`** ([L2967–L2981](../../../../src/hyprpilot/ui/native_chat.rs.html#2967)) — Automated test verifying: short timestamps use time today and dates later. Exercises: [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)

<a id="file-src-ui-markdown_gtk-rs"></a>

## File: `src/ui/markdown_gtk.rs` (922 lines) — [View Full Source](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)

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
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389), [`[test] parses_headings_lists_code_quotes_tables_and_escapes_xml`](#fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-911), [`[test] chat_history_regenerate_and_markdown_pipeline`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-225)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets-378"></a>

#### `render_markdown_widgets` — `pub` ([L378–L380](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#378))

```rust,ignore
pub fn render_markdown_widgets(container: &gtk4::Box, content: &str)
```

- **What it does**: Renders `render markdown widgets`; calls `render_markdown_widgets_with_preview`.
- **Calls**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)
- **Called by**: [`build_inline_preview`](#fn-src-ui-markdown_gtk-rs-build_inline_preview-716), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-656)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389"></a>

#### `render_markdown_widgets_with_preview` — `pub` ([L389–L476](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#389))

```rust,ignore
pub fn render_markdown_widgets_with_preview( container: &gtk4::Box, content: &str, on_expand: Option<PreviewCallback>, live_artifacts: bool, )
```

- **What it does**: Renders Markdown into GTK widgets. With `on_expand`, fenced `html`, `svg` and `markdown` blocks become inline **artifact cards** with Preview / Code tabs and an Expand button that opens the full preview viewer. `live_artifacts` makes those cards open on the Preview tab immediately (used for the newest reply); older replies start on the Code tab so long histories do not spawn a web view per artifact until the user asks for one.
- **Calls**: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-30), [`preview_kind_for_lang`](#fn-src-ui-markdown_gtk-rs-preview_kind_for_lang-478), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-603), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-536), [`build_table_card`](#fn-src-ui-markdown_gtk-rs-build_table_card-866)
- **Called by**: [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-2657), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-378)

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
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-499), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-603)

<a id="fn-src-ui-markdown_gtk-rs-copy_button-499"></a>

#### `copy_button` — `pub` ([L499–L521](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#499))

```rust,ignore
pub fn copy_button(text: &str, tooltip: &str, with_label: bool) -> gtk4::Button
```

- **What it does**: Copy button that shows a check mark for a moment after copying `text`.
- **Calls**: [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-488), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86)
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-2722), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-536), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-603)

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

#### `build_artifact_card` — `private` ([L603–L713](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#603))

```rust,ignore
fn build_artifact_card( kind: PreviewKind, lang: &str, code: &str, on_expand: PreviewCallback, live: bool, ) -> gtk4::Box
```

- **What it does**: Claude-style inline artifact: a live preview of HTML / SVG / Markdown inside the message, with Preview / Code tabs, Copy, and Expand (opens the full in-window preview viewer).
- **Calls**: [`artifact_title`](#fn-src-ui-markdown_gtk-rs-artifact_title-554), [`extract_artifact_title`](#fn-src-ui-markdown_gtk-rs-extract_artifact_title-565), [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-488), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-499), [`code_scroller`](#fn-src-ui-markdown_gtk-rs-code_scroller-523), [`build_inline_preview`](#fn-src-ui-markdown_gtk-rs-build_inline_preview-716)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)

<a id="fn-src-ui-markdown_gtk-rs-build_inline_preview-716"></a>

#### `build_inline_preview` — `private` ([L716–L749](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#716))

```rust,ignore
fn build_inline_preview(kind: PreviewKind, code: &str, on_expand: &PreviewCallback) -> gtk4::Widget
```

- **What it does**: Builds the live preview body of an artifact card.
- **Calls**: [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-188), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-378)
- **Called by**: [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-603)

<a id="fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-757"></a>

#### `sandboxed_preview_webview` — `pub` ([L757–L803](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#757))

```rust,ignore
pub fn sandboxed_preview_webview() -> webkit6::WebView
```

- **What it does**: A WebView for untrusted (usually model-generated) pages. JavaScript stays on so interactive artifacts work, but the page is contained: - an ephemeral network session (no cookies/storage/cache shared with Web Portals); - no automatic popups and no cross-file reads from `file://` pages; - clicked links open in the user's browser instead of navigating the preview away.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`inline_web_preview`](#fn-src-ui-markdown_gtk-rs-inline_web_preview-817), [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-691)

<a id="fn-src-ui-markdown_gtk-rs-inline_web_preview-806"></a>

#### `inline_web_preview` — `private` ([L806–L814](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#806))

```rust,ignore
fn inline_web_preview(html: &str, _on_expand: &PreviewCallback) -> gtk4::Widget
```

- **What it does**: Executes `inline web preview`; calls `sandboxed_preview_webview`.
- **Calls**: [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-757)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-markdown_gtk-rs-inline_web_preview-817"></a>

#### `inline_web_preview` — `private` ([L817–L864](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#817))

```rust,ignore
fn inline_web_preview(html: &str, on_expand: &PreviewCallback) -> gtk4::Widget
```

- **What it does**: Executes `inline web preview`; calls `open_html_in_browser`.
- **Calls**: [`open_html_in_browser`](#fn-src-ui-mod-rs-open_html_in_browser-63)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-markdown_gtk-rs-build_table_card-866"></a>

#### `build_table_card` — `private` ([L866–L904](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#866))

```rust,ignore
fn build_table_card(headers: &[String], rows: &[Vec<String>]) -> gtk4::Frame
```

- **What it does**: Constructs and wires `build table card`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-389)

### Unit / Integration Tests

<a id="fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-911"></a>
- **`parses_headings_lists_code_quotes_tables_and_escapes_xml`** ([L911–L921](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#911)) — Automated test verifying: parses headings lists code quotes tables and escapes xml. Exercises: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-30)

<a id="file-src-ui-preview-rs"></a>

## File: `src/ui/preview.rs` (800 lines) — [View Full Source](../../../../src/hyprpilot/ui/preview.rs.html)

### Data Structures, Enums & Constants

- **`struct PreviewPane`** (`pub`, [L17–L20](../../../../src/hyprpilot/ui/preview.rs.html#17))
  - *Fields*: `root: gtk4::Box`, `state: Rc<RefCell<PreviewState>>`
- **`struct PreviewState`** (`private`, [L22–L49](../../../../src/hyprpilot/ui/preview.rs.html#22))
  - *Fields*: `open_btn: gtk4::Button`, `path_entry: gtk4::Entry`, `mode_badge: gtk4::Label`, `stack: gtk4::Stack`, `pdf_bar: gtk4::Box`, `pdf_prev_btn: gtk4::Button`, `pdf_page_lbl: gtk4::Label`, `pdf_next_btn: gtk4::Button`, `pdf_text_btn: gtk4::ToggleButton`, `picture: gtk4::Picture`, `md_box: gtk4::Box`, `text_view: gtk4::TextView`, `status_lbl: gtk4::Label`, `web_container: gtk4::Box`, `webview: Option<webkit6::WebView>`, `win_webview: Option<crate::ui::win_webview::WinWebViewHost>`, `current_pdf: Option<PathBuf>`, `pdf_page: u32`, `pdf_total: u32`, `pdf_dpi: u32`, `render_gen: u64`, `copy_text_btn: gtk4::Button`, `on_close: Option<Box<dyn Fn()>>`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-preview-rs-previewpane-new-52"></a>

#### `PreviewPane::new` — `pub` ([L52–L306](../../../../src/hyprpilot/ui/preview.rs.html#52))

```rust,ignore
pub fn new(parent_window: Option<gtk4::Window>) -> Self
```

- **What it does**: Constructs a new instance `new` on `PreviewPane`; calls `NativeChatPane::wire_signals`.
- **Calls**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1186)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750)

<a id="fn-src-ui-preview-rs-previewpane-set_on_close-308"></a>

#### `PreviewPane::set_on_close` — `pub` ([L308–L310](../../../../src/hyprpilot/ui/preview.rs.html#308))

```rust,ignore
pub fn set_on_close(&self, cb: impl Fn() + 'static)
```

- **What it does**: Executes `set on close` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-preview-rs-previewpane-prompt_open_file-313"></a>

#### `PreviewPane::prompt_open_file` — `pub` ([L313–L316](../../../../src/hyprpilot/ui/preview.rs.html#313))

```rust,ignore
pub fn prompt_open_file(&self)
```

- **What it does**: Opens the native file chooser dialog for loading a local file into the preview sheet.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-preview-rs-previewpane-wire_signals-319"></a>

#### `PreviewPane::wire_signals` — `private` ([L319–L412](../../../../src/hyprpilot/ui/preview.rs.html#319))

```rust,ignore
fn wire_signals( &self, parent_window: Option<gtk4::Window>, open_btn: gtk4::Button, path_entry: gtk4::Entry, go_btn: gtk4::Button, close_btn: gtk4::Button, pdf_prev_btn: gtk4::Button, pdf_next_btn: gtk4::Button, pdf_zoom_out: gtk4::Button, pdf_zoom_in: gtk4::Button, pdf_text_btn: gtk4::ToggleButton, copy_text_btn: gtk4::Button, )
```

- **What it does**: Executes `wire signals` on `PreviewPane`; calls `PreviewPane::open_file`, `PreviewPane::step_pdf_page`, `PreviewPane::adjust_pdf_dpi`, `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-421), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-569), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-581), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-589), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-preview-rs-previewpane-next_gen-414"></a>

#### `PreviewPane::next_gen` — `private` ([L414–L419](../../../../src/hyprpilot/ui/preview.rs.html#414))

```rust,ignore
fn next_gen(&self) -> u64
```

- **What it does**: Executes `next gen` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-421), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-543), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-589)

<a id="fn-src-ui-preview-rs-previewpane-open_file-421"></a>

#### `PreviewPane::open_file` — `pub` ([L421–L541](../../../../src/hyprpilot/ui/preview.rs.html#421))

```rust,ignore
pub fn open_file(&self, path: &Path)
```

- **What it does**: Opens modal/resource for `open file` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::show_error`, `PreviewPane::load_web_uri`, `PreviewPane::show_info`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-414), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-682), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-720), [`PreviewPane::show_info`](#fn-src-ui-preview-rs-previewpane-show_info-674), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-744), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-656), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-668), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-589), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-188), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1188), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-319)

<a id="fn-src-ui-preview-rs-previewpane-preview_inline-543"></a>

#### `PreviewPane::preview_inline` — `pub` ([L543–L567](../../../../src/hyprpilot/ui/preview.rs.html#543))

```rust,ignore
pub fn preview_inline(&self, kind: PreviewKind, title: &str, content: &str)
```

- **What it does**: Executes `preview inline` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::load_web_html`, `PreviewPane::render_markdown`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-414), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-744), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-656), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-668), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-188)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-767)

<a id="fn-src-ui-preview-rs-previewpane-step_pdf_page-569"></a>

#### `PreviewPane::step_pdf_page` — `private` ([L569–L579](../../../../src/hyprpilot/ui/preview.rs.html#569))

```rust,ignore
fn step_pdf_page(&self, delta: i32)
```

- **What it does**: Executes `step pdf page` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-589)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-319)

<a id="fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-581"></a>

#### `PreviewPane::adjust_pdf_dpi` — `private` ([L581–L587](../../../../src/hyprpilot/ui/preview.rs.html#581))

```rust,ignore
fn adjust_pdf_dpi(&self, delta: i32)
```

- **What it does**: Executes `adjust pdf dpi` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-589)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-319)

<a id="fn-src-ui-preview-rs-previewpane-refresh_current_pdf-589"></a>

#### `PreviewPane::refresh_current_pdf` — `private` ([L589–L654](../../../../src/hyprpilot/ui/preview.rs.html#589))

```rust,ignore
fn refresh_current_pdf(&self)
```

- **What it does**: Rebuilds/refreshes `refresh current pdf` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::show_info`, `PreviewPane::render_plain_text`, `PreviewPane::show_error`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-414), [`PreviewPane::show_info`](#fn-src-ui-preview-rs-previewpane-show_info-674), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-668), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-682), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-165), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-299), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-86)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-319), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-421), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-569), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-581)

<a id="fn-src-ui-preview-rs-previewpane-render_markdown-656"></a>

#### `PreviewPane::render_markdown` — `private` ([L656–L666](../../../../src/hyprpilot/ui/preview.rs.html#656))

```rust,ignore
fn render_markdown(&self, md: &str)
```

- **What it does**: Renders `render markdown` on `PreviewPane`; calls `render_markdown_widgets`.
- **Calls**: [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-378)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-421), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-543)

<a id="fn-src-ui-preview-rs-previewpane-render_plain_text-668"></a>

#### `PreviewPane::render_plain_text` — `private` ([L668–L672](../../../../src/hyprpilot/ui/preview.rs.html#668))

```rust,ignore
fn render_plain_text(&self, txt: &str)
```

- **What it does**: Renders `render plain text` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-421), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-543), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-589), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-744)

<a id="fn-src-ui-preview-rs-previewpane-show_info-674"></a>

#### `PreviewPane::show_info` — `private` ([L674–L680](../../../../src/hyprpilot/ui/preview.rs.html#674))

```rust,ignore
fn show_info(&self, msg: &str)
```

- **What it does**: Executes `show info` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-421), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-589)

<a id="fn-src-ui-preview-rs-previewpane-show_error-682"></a>

#### `PreviewPane::show_error` — `private` ([L682–L688](../../../../src/hyprpilot/ui/preview.rs.html#682))

```rust,ignore
fn show_error(&self, msg: &str)
```

- **What it does**: Executes `show error` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-421), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-589), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-720), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-744)

<a id="fn-src-ui-preview-rs-previewpane-ensure_webview-691"></a>

#### `PreviewPane::ensure_webview` — `private` ([L691–L705](../../../../src/hyprpilot/ui/preview.rs.html#691))

```rust,ignore
fn ensure_webview(&self) -> webkit6::WebView
```

- **What it does**: Executes `ensure webview` on `PreviewPane`; calls `sandboxed_preview_webview`.
- **Calls**: [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-757)
- **Called by**: [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-720), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-744)

<a id="fn-src-ui-preview-rs-previewpane-ensure_win_webview-708"></a>

#### `PreviewPane::ensure_win_webview` — `private` ([L708–L718](../../../../src/hyprpilot/ui/preview.rs.html#708))

```rust,ignore
fn ensure_win_webview(&self) -> crate::ui::win_webview::WinWebViewHost
```

- **What it does**: Executes `ensure win webview` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-720), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-744)

<a id="fn-src-ui-preview-rs-previewpane-load_web_uri-720"></a>

#### `PreviewPane::load_web_uri` — `private` ([L720–L742](../../../../src/hyprpilot/ui/preview.rs.html#720))

```rust,ignore
fn load_web_uri(&self, uri: &str)
```

- **What it does**: Loads persisted data for `load web uri` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::ensure_win_webview`, `PreviewPane::show_error`, `open_uri_external`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-691), [`PreviewPane::ensure_win_webview`](#fn-src-ui-preview-rs-previewpane-ensure_win_webview-708), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-682), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-421)

<a id="fn-src-ui-preview-rs-previewpane-load_web_html-744"></a>

#### `PreviewPane::load_web_html` — `private` ([L744–L765](../../../../src/hyprpilot/ui/preview.rs.html#744))

```rust,ignore
fn load_web_html(&self, html: &str)
```

- **What it does**: Loads persisted data for `load web html` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::ensure_win_webview`, `PreviewPane::show_error`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-691), [`PreviewPane::ensure_win_webview`](#fn-src-ui-preview-rs-previewpane-ensure_win_webview-708), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-682), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-668)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-421), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-543)

<a id="fn-src-ui-preview-rs-previewpane-self_test_preview-767"></a>

#### `PreviewPane::self_test_preview` — `pub` ([L767–L799](../../../../src/hyprpilot/ui/preview.rs.html#767))

```rust,ignore
pub fn self_test_preview(&self)
```

- **What it does**: Executes `self test preview` on `PreviewPane`; calls `PreviewPane::preview_inline`.
- **Calls**: [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-543)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750)

<a id="file-src-ui-web_portal-rs"></a>

## File: `src/ui/web_portal.rs` (762 lines) — [View Full Source](../../../../src/hyprpilot/ui/web_portal.rs.html)

### Data Structures, Enums & Constants

- **`struct WebPortalPane`** (`pub`, [L9–L18](../../../../src/hyprpilot/ui/web_portal.rs.html#9))
  - *Fields*: `root: gtk4::Box`, `config: Rc<RefCell<AppConfig>>`, `inner: Rc<RefCell<PortalState>>`, `win_inner: Rc<RefCell<WinPortalState>>`, `on_portal_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`
- **`struct WinPortalState`** (`private`, [L21–L31](../../../../src/hyprpilot/ui/web_portal.rs.html#21))
  - *Fields*: `data_dir: std::path::PathBuf`, `stack: gtk4::Stack`, `views: HashMap<String, crate::ui::win_webview::WinWebViewHost>`, `urls: HashMap<String, String>`, `buttons: HashMap<String, gtk4::ToggleButton>`, `tab_bar: gtk4::Box`, `active_id: String`, `url_label: gtk4::Label`, `syncing: bool`
- **`struct PortalState`** (`private`, [L34–L47](../../../../src/hyprpilot/ui/web_portal.rs.html#34))
  - *Fields*: `session: webkit6::NetworkSession`, `stack: gtk4::Stack`, `views: HashMap<String, webkit6::WebView>`, `urls: HashMap<String, String>`, `buttons: HashMap<String, gtk4::ToggleButton>`, `tab_bar: gtk4::Box`, `active_id: String`, `url_label: gtk4::Label`, `load_spinner: gtk4::Spinner`, `back_btn: gtk4::Button`, `fwd_btn: gtk4::Button`, `syncing: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-web_portal-rs-webportalpane-new-50"></a>

#### `WebPortalPane::new` — `pub` ([L50–L417](../../../../src/hyprpilot/ui/web_portal.rs.html#50))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>) -> Self
```

- **What it does**: Constructs a new instance `new` on `WebPortalPane`; calls `WebPortalPane::rebuild_tabs`, `data_dir`, `copy_to_clipboard`, `open_uri_external`.
- **Calls**: [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-443), [`data_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-data_dir-293), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750)

<a id="fn-src-ui-web_portal-rs-webportalpane-set_on_portal_change-419"></a>

#### `WebPortalPane::set_on_portal_change` — `pub` ([L419–L428](../../../../src/hyprpilot/ui/web_portal.rs.html#419))

```rust,ignore
pub fn set_on_portal_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on portal change` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-430"></a>

#### `WebPortalPane::ensure_active_loaded` — `pub` ([L430–L441](../../../../src/hyprpilot/ui/web_portal.rs.html#430))

```rust,ignore
pub fn ensure_active_loaded(&self)
```

- **What it does**: Executes `ensure active loaded` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33)

<a id="fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-443"></a>

#### `WebPortalPane::rebuild_tabs` — `pub` ([L443–L575](../../../../src/hyprpilot/ui/web_portal.rs.html#443))

```rust,ignore
pub fn rebuild_tabs(&self)
```

- **What it does**: Executes `rebuild tabs` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-50)

<a id="fn-src-ui-web_portal-rs-webportalpane-activate_portal-578"></a>

#### `WebPortalPane::activate_portal` — `private` ([L578–L692](../../../../src/hyprpilot/ui/web_portal.rs.html#578))

```rust,ignore
fn activate_portal( inner: &Rc<RefCell<PortalState>>, config: &Rc<RefCell<AppConfig>>, on_portal_change: &Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>, id: &str, )
```

- **What it does**: Executes `activate portal` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-webportalpane-activate_win_portal-695"></a>

#### `WebPortalPane::activate_win_portal` — `private` ([L695–L751](../../../../src/hyprpilot/ui/web_portal.rs.html#695))

```rust,ignore
fn activate_win_portal( inner: &Rc<RefCell<WinPortalState>>, config: &Rc<RefCell<AppConfig>>, on_portal_change: &Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>, id: &str, )
```

- **What it does**: Executes `activate win portal` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-portalstate-current_view-756"></a>

#### `PortalState::current_view` — `private` ([L756–L758](../../../../src/hyprpilot/ui/web_portal.rs.html#756))

```rust,ignore
fn current_view(&self) -> Option<&webkit6::WebView>
```

- **What it does**: Executes `current view` on `PortalState`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-_keep_portal_entry_used-762"></a>

#### `_keep_portal_entry_used` — `private` ([L762–L762](../../../../src/hyprpilot/ui/web_portal.rs.html#762))

```rust,ignore
fn _keep_portal_entry_used(_: PortalEntry)
```

- **What it does**: Executes ` keep portal entry used`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="file-src-ui-settings-rs"></a>

## File: `src/ui/settings.rs` (1633 lines) — [View Full Source](../../../../src/hyprpilot/ui/settings.rs.html)

### Data Structures, Enums & Constants

- **`const HOTKEY_PRESETS`** (`private`, [L16–L16](../../../../src/hyprpilot/ui/settings.rs.html#16))
- **`enum RecordTarget`** (`private`, [L43–L47](../../../../src/hyprpilot/ui/settings.rs.html#43))
  - *Variants*: `None`, `Gui`, `Tui`
- **`type RecordedCb`** (`private`, [L169–L169](../../../../src/hyprpilot/ui/settings.rs.html#169))

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-settings-rs-settings_dialog_open-38"></a>

#### `settings_dialog_open` — `pub` ([L38–L40](../../../../src/hyprpilot/ui/settings.rs.html#38))

```rust,ignore
pub fn settings_dialog_open() -> bool
```

- **What it does**: Whether the Settings dialog is currently open on the GTK main thread. While it is open, the dialog's in-memory `AppConfig` holds edits that are only written to disk when the dialog closes. Callers that would otherwise reload `config.toml` into the shared config (e.g. on every daemon `GlobalSnapshot`) must skip that reload, or the unsaved edits are silently discarded.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1611)

<a id="fn-src-ui-settings-rs-sync_hyprland_in_background-51"></a>

#### `sync_hyprland_in_background` — `private` ([L51–L64](../../../../src/hyprpilot/ui/settings.rs.html#51))

```rust,ignore
fn sync_hyprland_in_background( snapshot: AppConfig, done: impl FnOnce(Result<std::path::PathBuf, String>) + 'static, )
```

- **What it does**: Writes the Hyprland snippets and runs `hyprctl reload` on a worker thread (a reload can take a noticeable moment), then reports back on the GTK main loop.
- **Calls**: [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-690)
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-171)

<a id="fn-src-ui-settings-rs-show_settings_dialog-66"></a>

#### `show_settings_dialog` — `pub` ([L66–L167](../../../../src/hyprpilot/ui/settings.rs.html#66))

```rust,ignore
pub fn show_settings_dialog<F>( parent: &adw::ApplicationWindow, config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: F, ) where F: Fn(&AppConfig) + 'static,
```

- **What it does**: Executes `show settings dialog`; calls `AppConfig::save`, `AppConfig::load`, `build_general_page`, `build_providers_page`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-500), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-449), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-171), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-741), [`build_portals_page`](#fn-src-ui-settings-rs-build_portals_page-1354), [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1549)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-33), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-1750)

<a id="fn-src-ui-settings-rs-build_general_page-171"></a>

#### `build_general_page` — `private` ([L171–L739](../../../../src/hyprpilot/ui/settings.rs.html#171))

```rust,ignore
fn build_general_page( config: Rc<RefCell<AppConfig>>, recording: Rc<Cell<RecordTarget>>, app: Option<gtk4::Application>, ) -> (adw::PreferencesPage, RecordedCb)
```

- **What it does**: Constructs and wires `build general page`; calls `build_hotkey_selector_row`, `format_hyprland_hotkey`, `update_hotkey_row_widgets`, `sync_hyprland_in_background`.
- **Calls**: [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-1512), [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-610), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-1540), [`sync_hyprland_in_background`](#fn-src-ui-settings-rs-sync_hyprland_in_background-51), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-21)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-build_providers_page-741"></a>

#### `build_providers_page` — `private` ([L741–L1352](../../../../src/hyprpilot/ui/settings.rs.html#741))

```rust,ignore
fn build_providers_page( config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build providers page`; calls `AppConfig::save`, `AuthMode::requires_token`, `open_uri_external`, `auth_to_idx`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-500), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54), [`auth_to_idx`](#fn-src-ui-settings-rs-auth_to_idx-1480), [`idx_to_auth`](#fn-src-ui-settings-rs-idx_to_auth-1489), [`parse_headers`](#fn-src-ui-settings-rs-parse_headers-1498), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-build_portals_page-1354"></a>

#### `build_portals_page` — `private` ([L1354–L1478](../../../../src/hyprpilot/ui/settings.rs.html#1354))

```rust,ignore
fn build_portals_page( config: Rc<RefCell<AppConfig>>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build portals page`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-500)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-auth_to_idx-1480"></a>

#### `auth_to_idx` — `private` ([L1480–L1487](../../../../src/hyprpilot/ui/settings.rs.html#1480))

```rust,ignore
fn auth_to_idx(mode: &AuthMode) -> u32
```

- **What it does**: Executes `auth to idx`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-741)

<a id="fn-src-ui-settings-rs-idx_to_auth-1489"></a>

#### `idx_to_auth` — `private` ([L1489–L1496](../../../../src/hyprpilot/ui/settings.rs.html#1489))

```rust,ignore
fn idx_to_auth(idx: u32) -> AuthMode
```

- **What it does**: Executes `idx to auth`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-741)

<a id="fn-src-ui-settings-rs-parse_headers-1498"></a>

#### `parse_headers` — `private` ([L1498–L1510](../../../../src/hyprpilot/ui/settings.rs.html#1498))

```rust,ignore
fn parse_headers(raw: &str) -> BTreeMap<String, String>
```

- **What it does**: Parses input into structured types for `parse headers`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-741)

<a id="fn-src-ui-settings-rs-build_hotkey_selector_row-1512"></a>

#### `build_hotkey_selector_row` — `private` ([L1512–L1538](../../../../src/hyprpilot/ui/settings.rs.html#1512))

```rust,ignore
fn build_hotkey_selector_row( title: &str, initial_hotkey: &str, ) -> (adw::ActionRow, gtk4::DropDown, gtk4::ToggleButton)
```

- **What it does**: Constructs and wires `build hotkey selector row`; calls `format_hyprland_hotkey`, `update_hotkey_row_widgets`.
- **Calls**: [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-610), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-1540)
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-171)

<a id="fn-src-ui-settings-rs-update_hotkey_row_widgets-1540"></a>

#### `update_hotkey_row_widgets` — `private` ([L1540–L1547](../../../../src/hyprpilot/ui/settings.rs.html#1540))

```rust,ignore
fn update_hotkey_row_widgets(row: &adw::ActionRow, dd: &gtk4::DropDown, norm_hotkey: &str)
```

- **What it does**: Executes `update hotkey row widgets`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-171), [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-1512)

<a id="fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1549"></a>

#### `gdk_event_to_hyprland_combo` — `private` ([L1549–L1608](../../../../src/hyprpilot/ui/settings.rs.html#1549))

```rust,ignore
fn gdk_event_to_hyprland_combo( key: gtk4::gdk::Key, mods: gtk4::gdk::ModifierType, ) -> Option<String>
```

- **What it does**: Executes `gdk event to hyprland combo`.
- **Calls**: *none (leaf)*
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66), [`[test] converts_gdk_combo_to_hyprland_format`](#fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1616)

### Unit / Integration Tests

<a id="fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1616"></a>
- **`converts_gdk_combo_to_hyprland_format`** ([L1616–L1632](../../../../src/hyprpilot/ui/settings.rs.html#1616)) — Automated test verifying: converts gdk combo to hyprland format. Exercises: [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1549)

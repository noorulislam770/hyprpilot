# Code Reference: GTK4 / Libadwaita GUI & Web Portals

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/main.rs`](#file-src-main-rs) ([src](../../../../src/hyprpilot_bin/main.rs.html)) | 216 | 0 | 2 | 0 |
| [`src/ui/mod.rs`](#file-src-ui-mod-rs) ([src](../../../../src/hyprpilot/ui/mod.rs.html)) | 95 | 2 | 5 | 0 |
| [`src/ui/window.rs`](#file-src-ui-window-rs) ([src](../../../../src/hyprpilot/ui/window.rs.html)) | 2252 | 1 | 17 | 0 |
| [`src/ui/native_chat.rs`](#file-src-ui-native_chat-rs) ([src](../../../../src/hyprpilot/ui/native_chat.rs.html)) | 3709 | 4 | 86 | 5 |
| [`src/ui/markdown_gtk.rs`](#file-src-ui-markdown_gtk-rs) ([src](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 1302 | 5 | 21 | 3 |
| [`src/ui/preview.rs`](#file-src-ui-preview-rs) ([src](../../../../src/hyprpilot/ui/preview.rs.html)) | 978 | 3 | 24 | 0 |
| [`src/ui/web_portal.rs`](#file-src-ui-web_portal-rs) ([src](../../../../src/hyprpilot/ui/web_portal.rs.html)) | 910 | 3 | 10 | 0 |
| [`src/ui/settings.rs`](#file-src-ui-settings-rs) ([src](../../../../src/hyprpilot/ui/settings.rs.html)) | 2126 | 3 | 13 | 1 |

<a id="file-src-main-rs"></a>

## File: `src/main.rs` (216 lines) — [View Full Source](../../../../src/hyprpilot_bin/main.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-main-rs-main-21"></a>

#### `main` — `private` ([L21–L123](../../../../src/hyprpilot_bin/main.rs.html#21))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `configure_windows_gtk_runtime`, `run_daemon`, `load_css`, `run_gui_self_test`.
- **Calls**: [`configure_windows_gtk_runtime`](#fn-src-main-rs-configure_windows_gtk_runtime-132), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-756), [`load_css`](#fn-src-ui-mod-rs-load_css-31), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206), [`send_ipc_command`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-send_ipc_command-258), [`restore_geometry_when_mapped`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-294), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-475), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-690), [`toggle_or_launch`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_or_launch-354), [`hide_window`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-hide_window-284), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-95)
- **Called by**: *entry point / closure / external*

<a id="fn-src-main-rs-configure_windows_gtk_runtime-132"></a>

#### `configure_windows_gtk_runtime` — `private` ([L132–L216](../../../../src/hyprpilot_bin/main.rs.html#132))

```rust,ignore
fn configure_windows_gtk_runtime()
```

- **What it does**: Configures bundled GTK4/GLib/GDK-Pixbuf environment paths on Windows before GTK initializes. Portable Windows builds ship `share/glib-2.0/schemas`, `lib/gdk-pixbuf-2.0`, and DLLs next to `hyprpilot.exe`. Without setting these variables explicitly, launching `hyprpilot.exe` from another working directory (or via PATH/Start Menu) causes GLib/GTK4 to abort looking for MSYS2 build-machine paths, or crash on incompatible WGL/Vulkan drivers.
- **Calls**: [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-325)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-21)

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
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-177)

<a id="fn-src-ui-mod-rs-load_css-31"></a>

#### `load_css` — `pub` ([L31–L50](../../../../src/hyprpilot/ui/mod.rs.html#31))

```rust,ignore
pub fn load_css()
```

- **What it does**: Loads persisted data for `load css`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-21)

<a id="fn-src-ui-mod-rs-open_uri_external-54"></a>

#### `open_uri_external` — `pub` ([L54–L60](../../../../src/hyprpilot/ui/mod.rs.html#54))

```rust,ignore
pub fn open_uri_external(uri: &str)
```

- **What it does**: Opens `uri` in the user's default handler through GTK (portal-aware, no child process left to reap, works outside Hyprland/xdg-utils setups).
- **Calls**: *none (leaf)*
- **Called by**: [`open_html_in_browser`](#fn-src-ui-mod-rs-open_html_in_browser-63), [`show_onboarding_dialog`](#fn-src-ui-window-rs-show_onboarding_dialog-1636), [`show_bug_report_dialog`](#fn-src-ui-window-rs-show_bug_report_dialog-1744), [`show_whats_new_dialog`](#fn-src-ui-window-rs-show_whats_new_dialog-2105), [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-1084), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-83), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-881), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-76), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-550), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-1022)

<a id="fn-src-ui-mod-rs-open_html_in_browser-63"></a>

#### `open_html_in_browser` — `pub` ([L63–L84](../../../../src/hyprpilot/ui/mod.rs.html#63))

```rust,ignore
pub fn open_html_in_browser(html: &str, stem: &str)
```

- **What it does**: Writes an HTML document to a temporary `.html` file and opens it in the user's default browser.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`inline_web_preview`](#fn-src-ui-markdown_gtk-rs-inline_web_preview-1144)

<a id="fn-src-ui-mod-rs-copy_to_clipboard-86"></a>

#### `copy_to_clipboard` — `pub` ([L86–L95](../../../../src/hyprpilot/ui/mod.rs.html#86))

```rust,ignore
pub fn copy_to_clipboard(text: &str)
```

- **What it does**: Executes `copy to clipboard`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1848), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-420), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-76)

<a id="file-src-ui-window-rs"></a>

## File: `src/ui/window.rs` (2252 lines) — [View Full Source](../../../../src/hyprpilot/ui/window.rs.html)

### Data Structures, Enums & Constants

- **`struct OverlayGuard`** (`private`, [L23–L27](../../../../src/hyprpilot/ui/window.rs.html#23))
  - *Fields*: `portal_pane: Rc<WebPortalPane>`, `preview_pane: Rc<PreviewPane>`, `depth: Rc<Cell<usize>>`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-window-rs-overlayguard-new-30"></a>

#### `OverlayGuard::new` — `private` ([L30–L36](../../../../src/hyprpilot/ui/window.rs.html#30))

```rust,ignore
fn new(portal_pane: Rc<WebPortalPane>, preview_pane: Rc<PreviewPane>) -> Self
```

- **What it does**: Constructs a new instance `new` on `OverlayGuard`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-overlayguard-push-38"></a>

#### `OverlayGuard::push` — `private` ([L38–L45](../../../../src/hyprpilot/ui/window.rs.html#38))

```rust,ignore
fn push(&self)
```

- **What it does**: Executes `push` on `OverlayGuard`; calls `WebPortalPane::set_native_overlays_visible`, `PreviewPane::set_native_overlays_visible`.
- **Calls**: [`WebPortalPane::set_native_overlays_visible`](#fn-src-ui-web_portal-rs-webportalpane-set_native_overlays_visible-884), [`PreviewPane::set_native_overlays_visible`](#fn-src-ui-preview-rs-previewpane-set_native_overlays_visible-929)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-window-rs-overlayguard-pop-47"></a>

#### `OverlayGuard::pop` — `private` ([L47–L56](../../../../src/hyprpilot/ui/window.rs.html#47))

```rust,ignore
fn pop(&self)
```

- **What it does**: Executes `pop` on `OverlayGuard`; calls `WebPortalPane::set_native_overlays_visible`, `PreviewPane::set_native_overlays_visible`.
- **Calls**: [`WebPortalPane::set_native_overlays_visible`](#fn-src-ui-web_portal-rs-webportalpane-set_native_overlays_visible-884), [`PreviewPane::set_native_overlays_visible`](#fn-src-ui-preview-rs-previewpane-set_native_overlays_visible-929)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-window-rs-overlayguard-attach_window-58"></a>

#### `OverlayGuard::attach_window` — `private` ([L58–L67](../../../../src/hyprpilot/ui/window.rs.html#58))

```rust,ignore
fn attach_window(&self, win: &(impl IsA<gtk4::Window> + gtk4::prelude::WidgetExt))
```

- **What it does**: Executes `attach window` on `OverlayGuard`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-overlayguard-attach_popover-69"></a>

#### `OverlayGuard::attach_popover` — `private` ([L69–L88](../../../../src/hyprpilot/ui/window.rs.html#69))

```rust,ignore
fn attach_popover(&self, popover: &gtk4::Popover)
```

- **What it does**: Executes `attach popover` on `OverlayGuard`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-build_main_window-91"></a>

#### `build_main_window` — `pub` ([L91–L93](../../../../src/hyprpilot/ui/window.rs.html#91))

```rust,ignore
pub fn build_main_window(app: &adw::Application) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window`; calls `build_main_window_inner`.
- **Calls**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-window-rs-build_main_window_with_preview-95"></a>

#### `build_main_window_with_preview` — `pub` ([L95–L100](../../../../src/hyprpilot/ui/window.rs.html#95))

```rust,ignore
pub fn build_main_window_with_preview( app: &adw::Application, initial_preview: Option<&str>, ) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window with preview`; calls `build_main_window_inner`.
- **Calls**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-21)

<a id="fn-src-ui-window-rs-build_main_window_inner-102"></a>

#### `build_main_window_inner` — `private` ([L102–L1416](../../../../src/hyprpilot/ui/window.rs.html#102))

```rust,ignore
fn build_main_window_inner( app: &adw::Application, enable_ipc: bool, initial_preview: Option<&str>, ) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window inner`; calls `OverlayGuard::attach_popover`, `NativeChatPane::has_active_streams`, `OverlayGuard::attach_window`, `NativeChatPane::active_conversation_id`.
- **Calls**: [`OverlayGuard::attach_popover`](#fn-src-ui-window-rs-overlayguard-attach_popover-69), [`NativeChatPane::has_active_streams`](#fn-src-ui-native_chat-rs-nativechatpane-has_active_streams-1666), [`OverlayGuard::attach_window`](#fn-src-ui-window-rs-overlayguard-attach_window-58), [`NativeChatPane::active_conversation_id`](#fn-src-ui-native_chat-rs-nativechatpane-active_conversation_id-1943), [`NativeChatPane::show_status_banner`](#fn-src-ui-native_chat-rs-nativechatpane-show_status_banner-1998), [`NativeChatPane::active_conversation_title`](#fn-src-ui-native_chat-rs-nativechatpane-active_conversation_title-1947), [`NativeChatPane::select_conversation_by_id`](#fn-src-ui-native_chat-rs-nativechatpane-select_conversation_by_id-1991), [`NativeChatPane::current_status_text`](#fn-src-ui-native_chat-rs-nativechatpane-current_status_text-1671), [`PreviewPane::set_on_close`](#fn-src-ui-preview-rs-previewpane-set_on_close-409), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`WebPortalPane::ensure_active_loaded`](#fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-537), [`NativeChatPane::set_on_preview`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-1363), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-669), [`NativeChatPane::set_on_title_change`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-1359), [`NativeChatPane::set_on_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_conversation_opened-1369), [`WebPortalPane::set_on_portal_change`](#fn-src-ui-web_portal-rs-webportalpane-set_on_portal_change-526), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-1393), [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-1380), [`NativeChatPane::set_sidebar_open`](#fn-src-ui-native_chat-rs-nativechatpane-set_sidebar_open-1631), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1618), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-2020), [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-1385), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-550), [`NativeChatPane::set_on_open_settings`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_open_settings-2005), [`NativeChatPane::set_on_open_guide`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_open_guide-2009), [`NativeChatPane::open_provider_picker`](#fn-src-ui-native_chat-rs-nativechatpane-open_provider_picker-1640), [`NativeChatPane::open_model_picker`](#fn-src-ui-native_chat-rs-nativechatpane-open_model_picker-1646), [`NativeChatPane::focus_search`](#fn-src-ui-native_chat-rs-nativechatpane-focus_search-1622), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-2267), [`NativeChatPane::has_pending_agent_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-has_pending_agent_prompt-1964), [`NativeChatPane::reject_pending_agent_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-reject_pending_agent_prompt-1969), [`NativeChatPane::is_find_bar_visible`](#fn-src-ui-native_chat-rs-nativechatpane-is_find_bar_visible-1709), [`NativeChatPane::close_find_bar`](#fn-src-ui-native_chat-rs-nativechatpane-close_find_bar-1694), [`NativeChatPane::toggle_agent_mode`](#fn-src-ui-native_chat-rs-nativechatpane-toggle_agent_mode-1652), [`NativeChatPane::toggle_web_search`](#fn-src-ui-native_chat-rs-nativechatpane-toggle_web_search-1657), [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1885), [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1889), [`PreviewPane::prompt_open_file`](#fn-src-ui-preview-rs-previewpane-prompt_open_file-414), [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1848), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1837), [`NativeChatPane::is_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1662), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-2306), [`NativeChatPane::open_find_bar`](#fn-src-ui-native_chat-rs-nativechatpane-open_find_bar-1675), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2276), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-528), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-21), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-76), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-83), [`OverlayGuard::new`](#fn-src-ui-window-rs-overlayguard-new-30), [`stop_running_daemon_for_upgrade`](../daemon/index.html#fn-src-daemon-rs-stop_running_daemon_for_upgrade-2810), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-331), [`quit_app`](#fn-src-ui-window-rs-quit_app-1434), [`show_whats_new_dialog`](#fn-src-ui-window-rs-show_whats_new_dialog-2105), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`show_bug_report_dialog`](#fn-src-ui-window-rs-show_bug_report_dialog-1744), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1439), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-1418), [`toggle_fullscreen`](#fn-src-ui-window-rs-toggle_fullscreen-1509), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66), [`show_onboarding_dialog`](#fn-src-ui-window-rs-show_onboarding_dialog-1636), [`show_shortcuts_dialog`](#fn-src-ui-window-rs-show_shortcuts_dialog-1517)
- **Called by**: [`build_main_window`](#fn-src-ui-window-rs-build_main_window-91), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-95), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206)

<a id="fn-src-ui-window-rs-hide_to_background-1418"></a>

#### `hide_to_background` — `private` ([L1418–L1432](../../../../src/hyprpilot/ui/window.rs.html#1418))

```rust,ignore
fn hide_to_background(win: &adw::ApplicationWindow, app: &adw::Application)
```

- **What it does**: Executes `hide to background`; calls `snapshot_and_save_geometry`.
- **Calls**: [`snapshot_and_save_geometry`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-267)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1439)

<a id="fn-src-ui-window-rs-quit_app-1434"></a>

#### `quit_app` — `private` ([L1434–L1437](../../../../src/hyprpilot/ui/window.rs.html#1434))

```rust,ignore
fn quit_app(app: &adw::Application)
```

- **What it does**: Executes `quit app`; calls `socket_path`.
- **Calls**: [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-331)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1439)

<a id="fn-src-ui-window-rs-start_ipc_server-1439"></a>

#### `start_ipc_server` — `private` ([L1439–L1507](../../../../src/hyprpilot/ui/window.rs.html#1439))

```rust,ignore
fn start_ipc_server( win: adw::ApplicationWindow, app: adw::Application, preview_pane: Rc<PreviewPane>, set_preview_open: Rc<dyn Fn(bool)>, )
```

- **What it does**: Executes `start ipc server`; calls `PreviewPane::open_file`, `socket_path`, `expand_user_path`, `hide_to_background`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-331), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-1418), [`quit_app`](#fn-src-ui-window-rs-quit_app-1434)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-toggle_fullscreen-1509"></a>

#### `toggle_fullscreen` — `private` ([L1509–L1515](../../../../src/hyprpilot/ui/window.rs.html#1509))

```rust,ignore
fn toggle_fullscreen(win: &adw::ApplicationWindow)
```

- **What it does**: Toggles state for `toggle fullscreen`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-show_shortcuts_dialog-1517"></a>

#### `show_shortcuts_dialog` — `private` ([L1517–L1634](../../../../src/hyprpilot/ui/window.rs.html#1517))

```rust,ignore
fn show_shortcuts_dialog(parent: &adw::ApplicationWindow) -> adw::Window
```

- **What it does**: Executes `show shortcuts dialog`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206)

<a id="fn-src-ui-window-rs-show_onboarding_dialog-1636"></a>

#### `show_onboarding_dialog` — `private` ([L1636–L1742](../../../../src/hyprpilot/ui/window.rs.html#1636))

```rust,ignore
fn show_onboarding_dialog<F: Fn() + 'static>( parent: &adw::ApplicationWindow, open_settings: F, ) -> adw::Window
```

- **What it does**: Executes `show onboarding dialog`; calls `open_uri_external`, `config_path`, `copy_button`.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-349), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-show_bug_report_dialog-1744"></a>

#### `show_bug_report_dialog` — `private` ([L1744–L2103](../../../../src/hyprpilot/ui/window.rs.html#1744))

```rust,ignore
fn show_bug_report_dialog(parent: &adw::ApplicationWindow, recent_status: &str) -> adw::Window
```

- **What it does**: Executes `show bug report dialog`; calls `copy_button`, `open_uri_external`.
- **Calls**: [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-show_whats_new_dialog-2105"></a>

#### `show_whats_new_dialog` — `private` ([L2105–L2204](../../../../src/hyprpilot/ui/window.rs.html#2105))

```rust,ignore
fn show_whats_new_dialog( parent: &adw::ApplicationWindow, info: &crate::updater::UpdateInfo, on_install: Rc<dyn Fn()>, ) -> adw::Window
```

- **What it does**: Executes `show whats new dialog`; calls `render_markdown_widgets`, `open_uri_external`.
- **Calls**: [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-474), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-run_gui_self_test-2206"></a>

#### `run_gui_self_test` — `pub` ([L2206–L2252](../../../../src/hyprpilot/ui/window.rs.html#2206))

```rust,ignore
pub fn run_gui_self_test(app: &adw::Application)
```

- **What it does**: Executes `run gui self test`; calls `PreviewPane::self_test_preview`, `NativeChatPane::self_test_render_and_reset`, `NativeChatPane::clear_input`, `NativeChatPane::sync_providers_from_config`.
- **Calls**: [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-945), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-3603), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1837), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-2020), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-550), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-528), [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-83), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`show_shortcuts_dialog`](#fn-src-ui-window-rs-show_shortcuts_dialog-1517), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-76), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-21)

<a id="file-src-ui-native_chat-rs"></a>

## File: `src/ui/native_chat.rs` (3709 lines) — [View Full Source](../../../../src/hyprpilot/ui/native_chat.rs.html)

### Data Structures, Enums & Constants

- **`const RECENT_ROW_PREFIX`** (`private`, [L23–L23](../../../../src/hyprpilot/ui/native_chat.rs.html#23))
  - *Purpose*: Widget-name prefix identifying a Recents row; the conversation id follows it.
- **`enum RecencyGroup`** (`private`, [L27–L33](../../../../src/hyprpilot/ui/native_chat.rs.html#27))
  - *Purpose*: Recency groups shown as section headers in the Recents sidebar, newest first.
  - *Variants*: `Today`, `Yesterday`, `Previous7Days`, `Previous30Days`, `Older`
- **`struct NativeChatPane`** (`pub`, [L96–L105](../../../../src/hyprpilot/ui/native_chat.rs.html#96))
  - *Fields*: `root: gtk4::Box`, `sidebar: gtk4::Box`, `state: Rc<RefCell<ChatState>>`, `config: Rc<RefCell<AppConfig>>`, `on_title_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`, `on_preview: Rc<RefCell<Option<PreviewCallback>>>`, `on_bg_activity: Rc<RefCell<Option<Rc<dyn Fn(usize)>>>>`, `on_conversation_opened: Rc<RefCell<Option<Rc<dyn Fn()>>>>`
- **`struct ChatState`** (`private`, [L107–L178](../../../../src/hyprpilot/ui/native_chat.rs.html#107))
  - *Fields*: `daemon: Option<DaemonHandle>`, `db_search: Option<HistoryDb>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `current_streaming: bool`, `pending_send: bool`, `pending_attachments: Vec<crate::attachments::Attachment>`, `attach_chips_box: gtk4::FlowBox`, `live_text: String`, `live_label: Option<gtk4::Label>`, `live_render_pending: bool`, `syncing: bool`, `w_badge: gtk4::Label`, `onboarding_card: gtk4::Box`, `on_open_settings: Option<Rc<dyn Fn()>>`, `on_open_guide: Option<Rc<dyn Fn()>>`, `sidebar_open: bool`, `welcome_recent_box: gtk4::Box`, `welcome_recent_flow: gtk4::FlowBox`, `history_list: gtk4::ListBox`, `row_titles: std::collections::HashMap<i64, String>`, `reconnecting: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-native_chat-rs-recencygroup-label-36"></a>

#### `RecencyGroup::label` — `private` ([L36–L44](../../../../src/hyprpilot/ui/native_chat.rs.html#36))

```rust,ignore
fn label(self) -> &'static str
```

- **What it does**: Executes `label` on `RecencyGroup`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185)

<a id="fn-src-ui-native_chat-rs-recency_group-49"></a>

#### `recency_group` — `private` ([L49–L61](../../../../src/hyprpilot/ui/native_chat.rs.html#49))

```rust,ignore
fn recency_group(updated_at: &str, today: chrono::NaiveDate) -> RecencyGroup
```

- **What it does**: Buckets an RFC 3339 timestamp by local calendar day relative to `today`. Unparseable or missing timestamps fall into `RecencyGroup::Older`.
- **Calls**: *none (leaf)*
- **Called by**: [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315), [`[test] recency_groups_follow_local_calendar_days`](#fn-src-ui-native_chat-rs-recency_groups_follow_local_calendar_days-3657), [`[test] missing_or_bad_timestamps_are_grouped_as_older`](#fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-3686)

<a id="fn-src-ui-native_chat-rs-short_timestamp-64"></a>

#### `short_timestamp` — `private` ([L64–L74](../../../../src/hyprpilot/ui/native_chat.rs.html#64))

```rust,ignore
fn short_timestamp(updated_at: &str, today: chrono::NaiveDate) -> Option<String>
```

- **What it does**: Short human label for a timestamp, used in row tooltips ("14:05", "Mon", "28 Nov").
- **Calls**: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315), [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2617), [`[test] missing_or_bad_timestamps_are_grouped_as_older`](#fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-3686), [`[test] short_timestamps_use_time_today_and_dates_later`](#fn-src-ui-native_chat-rs-short_timestamps_use_time_today_and_dates_later-3694)

<a id="fn-src-ui-native_chat-rs-greeting_for_hour-77"></a>

#### `greeting_for_hour` — `private` ([L77–L84](../../../../src/hyprpilot/ui/native_chat.rs.html#77))

```rust,ignore
fn greeting_for_hour(hour: u32) -> &'static str
```

- **What it does**: Time-of-day greeting shown on the new-chat page.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185)

<a id="fn-src-ui-native_chat-rs-thread_column_width-89"></a>

#### `thread_column_width` — `private` ([L89–L93](../../../../src/hyprpilot/ui/native_chat.rs.html#89))

```rust,ignore
fn thread_column_width(available: i32) -> i32
```

- **What it does**: Width of the conversation column for a chat viewport of `available` px: about 84% of the space, never narrower than a comfortable reading width and capped so lines stay readable on ultra-wide windows.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`[test] thread_column_scales_with_window_within_readable_bounds`](#fn-src-ui-native_chat-rs-thread_column_scales_with_window_within_readable_bounds-3677)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new-181"></a>

#### `NativeChatPane::new` — `pub` ([L181–L183](../../../../src/hyprpilot/ui/native_chat.rs.html#181))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>) -> Self
```

- **What it does**: Constructs a new instance `new` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185"></a>

#### `NativeChatPane::new_with_sync` — `pub` ([L185–L1246](../../../../src/hyprpilot/ui/native_chat.rs.html#185))

```rust,ignore
pub fn new_with_sync( config: Rc<RefCell<AppConfig>>, _runtime: Rc<Runtime>, enable_daemon: bool, ) -> Self
```

- **What it does**: Constructs a new instance `new with sync` on `NativeChatPane`; calls `AuthMode::requires_token`, `ProviderProfile::is_configured`, `RecencyGroup::label`, `HistoryDb::list_conversations`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`RecencyGroup::label`](#fn-src-ui-native_chat-rs-recencygroup-label-36), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-277), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2697), [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3569), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397), [`NativeChatPane::update_config_offline`](#fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-1350), [`NativeChatPane::reject_pending_agent_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-reject_pending_agent_prompt-1969), [`NativeChatPane::select_conversation_by_id`](#fn-src-ui-native_chat-rs-nativechatpane-select_conversation_by_id-1991), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-2020), [`NativeChatPane::attach_file_path`](#fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2802), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315), [`NativeChatPane::run_find_in_thread`](#fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1738), [`NativeChatPane::step_find_match`](#fn-src-ui-native_chat-rs-nativechatpane-step_find_match-1783), [`NativeChatPane::close_find_bar`](#fn-src-ui-native_chat-rs-nativechatpane-close_find_bar-1694), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1271), [`greeting_for_hour`](#fn-src-ui-native_chat-rs-greeting_for_hour-77), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`thread_column_width`](#fn-src-ui-native_chat-rs-thread_column_width-89), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206)

<a id="fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1248"></a>

#### `NativeChatPane::attach_daemon_receiver` — `private` ([L1248–L1266](../../../../src/hyprpilot/ui/native_chat.rs.html#1248))

```rust,ignore
fn attach_daemon_receiver( &self, mut rx: tokio::sync::mpsc::UnboundedReceiver<DaemonEvent>, )
```

- **What it does**: Executes `attach daemon receiver` on `NativeChatPane`; calls `NativeChatPane::handle_daemon_event`, `NativeChatPane::connect_daemon_in_background`.
- **Calls**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1271)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1271)

<a id="fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1271"></a>

#### `NativeChatPane::connect_daemon_in_background` — `private` ([L1271–L1346](../../../../src/hyprpilot/ui/native_chat.rs.html#1271))

```rust,ignore
fn connect_daemon_in_background(&self, initial: bool)
```

- **What it does**: Connects (or reconnects) to `hyprpilotd` on a worker thread with exponential backoff. `initial` is the first connection at startup: it tries immediately and shows a neutral "Connecting" status instead of the disconnect warning.
- **Calls**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1248), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-2656)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1248), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2697)

<a id="fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-1350"></a>

#### `NativeChatPane::update_config_offline` — `private` ([L1350–L1357](../../../../src/hyprpilot/ui/native_chat.rs.html#1350))

```rust,ignore
fn update_config_offline(&self, change: impl FnOnce(&mut AppConfig))
```

- **What it does**: Without a daemon the GUI writes `config.toml` itself: reload first so the change lands on the latest on-disk state rather than this window's possibly stale copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-475)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-1359"></a>

#### `NativeChatPane::set_on_title_change` — `pub` ([L1359–L1361](../../../../src/hyprpilot/ui/native_chat.rs.html#1359))

```rust,ignore
pub fn set_on_title_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on title change` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-1363"></a>

#### `NativeChatPane::set_on_preview` — `pub` ([L1363–L1365](../../../../src/hyprpilot/ui/native_chat.rs.html#1363))

```rust,ignore
pub fn set_on_preview<F: Fn(PreviewKind, String, String) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on preview` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_conversation_opened-1369"></a>

#### `NativeChatPane::set_on_conversation_opened` — `pub` ([L1369–L1371](../../../../src/hyprpilot/ui/native_chat.rs.html#1369))

```rust,ignore
pub fn set_on_conversation_opened<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Called whenever the user opens a chat (from Recents or New chat), so the window can bring the Chat view to the front and close an overlaid sidebar.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-1373"></a>

#### `NativeChatPane::emit_conversation_opened` — `private` ([L1373–L1378](../../../../src/hyprpilot/ui/native_chat.rs.html#1373))

```rust,ignore
fn emit_conversation_opened(&self)
```

- **What it does**: Executes `emit conversation opened` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2276), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2697)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-1380"></a>

#### `NativeChatPane::set_on_bg_activity` — `pub` ([L1380–L1383](../../../../src/hyprpilot/ui/native_chat.rs.html#1380))

```rust,ignore
pub fn set_on_bg_activity<F: Fn(usize) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on bg activity` on `NativeChatPane`; calls `NativeChatPane::emit_bg_activity`.
- **Calls**: [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-1403)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-1385"></a>

#### `NativeChatPane::notify_config_reloaded` — `pub` ([L1385–L1387](../../../../src/hyprpilot/ui/native_chat.rs.html#1385))

```rust,ignore
pub fn notify_config_reloaded(&self)
```

- **What it does**: Executes `notify config reloaded` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-1389"></a>

#### `NativeChatPane::send_daemon_cmd` — `pub` ([L1389–L1391](../../../../src/hyprpilot/ui/native_chat.rs.html#1389))

```rust,ignore
pub fn send_daemon_cmd(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon cmd` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397)
- **Called by**: [`NativeChatPane::select_conversation_by_id`](#fn-src-ui-native_chat-rs-nativechatpane-select_conversation_by_id-1991)

<a id="fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-1393"></a>

#### `NativeChatPane::select_active_portal` — `pub` ([L1393–L1395](../../../../src/hyprpilot/ui/native_chat.rs.html#1393))

```rust,ignore
pub fn select_active_portal(&self, id: &str)
```

- **What it does**: Executes `select active portal` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397"></a>

#### `NativeChatPane::send_daemon` — `private` ([L1397–L1401](../../../../src/hyprpilot/ui/native_chat.rs.html#1397))

```rust,ignore
fn send_daemon(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-1385), [`NativeChatPane::send_daemon_cmd`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-1389), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-1393), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423), [`NativeChatPane::reject_pending_agent_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-reject_pending_agent_prompt-1969), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-2267), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2276), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-2306), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2697), [`NativeChatPane::rename_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-2745), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-2780), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2909), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2949)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-1403"></a>

#### `NativeChatPane::emit_bg_activity` — `private` ([L1403–L1414](../../../../src/hyprpilot/ui/native_chat.rs.html#1403))

```rust,ignore
fn emit_bg_activity(&self)
```

- **What it does**: Executes `emit bg activity` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-1380), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_title-1416"></a>

#### `NativeChatPane::emit_title` — `private` ([L1416–L1420](../../../../src/hyprpilot/ui/native_chat.rs.html#1416))

```rust,ignore
fn emit_title(&self, title: &str)
```

- **What it does**: Executes `emit title` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2276), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2697), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038)

<a id="fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423"></a>

#### `NativeChatPane::wire_signals` — `private` ([L1423–L1616](../../../../src/hyprpilot/ui/native_chat.rs.html#1423))

```rust,ignore
fn wire_signals( &self, new_chat_btn: gtk4::Button, search_entry: gtk4::SearchEntry, send_btn: gtk4::Button, stop_btn: gtk4::Button, composer: gtk4::TextView, placeholder_lbl: gtk4::Label, provider_dropdown: gtk4::DropDown, model_dropdown: gtk4::DropDown, chip_buttons: Vec<(gtk4::Button, &'static str)>, )
```

- **What it does**: Executes `wire signals` on `NativeChatPane`; calls `NativeChatPane::new_chat`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`, `NativeChatPane::update_config_offline`.
- **Calls**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2276), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315), [`NativeChatPane::update_config_offline`](#fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-1350), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2877), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-2306), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2909), [`NativeChatPane::recall_prompt_history`](#fn-src-ui-native_chat-rs-nativechatpane-recall_prompt_history-1909), [`NativeChatPane::attach_file_path`](#fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2802), [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1848), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1837), [`NativeChatPane::is_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1662)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-83)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_input-1618"></a>

#### `NativeChatPane::focus_input` — `pub` ([L1618–L1620](../../../../src/hyprpilot/ui/native_chat.rs.html#1618))

```rust,ignore
pub fn focus_input(&self)
```

- **What it does**: Executes `focus input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::close_find_bar`](#fn-src-ui-native_chat-rs-nativechatpane-close_find_bar-1694), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2276), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2697)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_search-1622"></a>

#### `NativeChatPane::focus_search` — `pub` ([L1622–L1629](../../../../src/hyprpilot/ui/native_chat.rs.html#1622))

```rust,ignore
pub fn focus_search(&self)
```

- **What it does**: Executes `focus search` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_sidebar_open-1631"></a>

#### `NativeChatPane::set_sidebar_open` — `pub` ([L1631–L1638](../../../../src/hyprpilot/ui/native_chat.rs.html#1631))

```rust,ignore
pub fn set_sidebar_open(&self, open: bool)
```

- **What it does**: Executes `set sidebar open` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-open_provider_picker-1640"></a>

#### `NativeChatPane::open_provider_picker` — `pub` ([L1640–L1644](../../../../src/hyprpilot/ui/native_chat.rs.html#1640))

```rust,ignore
pub fn open_provider_picker(&self)
```

- **What it does**: Opens modal/resource for `open provider picker` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-open_model_picker-1646"></a>

#### `NativeChatPane::open_model_picker` — `pub` ([L1646–L1650](../../../../src/hyprpilot/ui/native_chat.rs.html#1646))

```rust,ignore
pub fn open_model_picker(&self)
```

- **What it does**: Opens modal/resource for `open model picker` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-3354)

<a id="fn-src-ui-native_chat-rs-nativechatpane-toggle_agent_mode-1652"></a>

#### `NativeChatPane::toggle_agent_mode` — `pub` ([L1652–L1655](../../../../src/hyprpilot/ui/native_chat.rs.html#1652))

```rust,ignore
pub fn toggle_agent_mode(&self)
```

- **What it does**: Toggles state for `toggle agent mode` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-toggle_web_search-1657"></a>

#### `NativeChatPane::toggle_web_search` — `pub` ([L1657–L1660](../../../../src/hyprpilot/ui/native_chat.rs.html#1657))

```rust,ignore
pub fn toggle_web_search(&self)
```

- **What it does**: Toggles state for `toggle web search` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1662"></a>

#### `NativeChatPane::is_streaming` — `pub` ([L1662–L1664](../../../../src/hyprpilot/ui/native_chat.rs.html#1662))

```rust,ignore
pub fn is_streaming(&self) -> bool
```

- **What it does**: Executes `is streaming` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423)

<a id="fn-src-ui-native_chat-rs-nativechatpane-has_active_streams-1666"></a>

#### `NativeChatPane::has_active_streams` — `pub` ([L1666–L1669](../../../../src/hyprpilot/ui/native_chat.rs.html#1666))

```rust,ignore
pub fn has_active_streams(&self) -> bool
```

- **What it does**: Executes `has active streams` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-current_status_text-1671"></a>

#### `NativeChatPane::current_status_text` — `pub` ([L1671–L1673](../../../../src/hyprpilot/ui/native_chat.rs.html#1671))

```rust,ignore
pub fn current_status_text(&self) -> String
```

- **What it does**: Executes `current status text` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-open_find_bar-1675"></a>

#### `NativeChatPane::open_find_bar` — `pub` ([L1675–L1692](../../../../src/hyprpilot/ui/native_chat.rs.html#1675))

```rust,ignore
pub fn open_find_bar(&self)
```

- **What it does**: Opens modal/resource for `open find bar` on `NativeChatPane`; calls `NativeChatPane::run_find_in_thread`.
- **Calls**: [`NativeChatPane::run_find_in_thread`](#fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1738)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-close_find_bar-1694"></a>

#### `NativeChatPane::close_find_bar` — `pub` ([L1694–L1707](../../../../src/hyprpilot/ui/native_chat.rs.html#1694))

```rust,ignore
pub fn close_find_bar(&self)
```

- **What it does**: Executes `close find bar` on `NativeChatPane`; calls `NativeChatPane::focus_input`.
- **Calls**: [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1618)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185)

<a id="fn-src-ui-native_chat-rs-nativechatpane-is_find_bar_visible-1709"></a>

#### `NativeChatPane::is_find_bar_visible` — `pub` ([L1709–L1711](../../../../src/hyprpilot/ui/native_chat.rs.html#1709))

```rust,ignore
pub fn is_find_bar_visible(&self) -> bool
```

- **What it does**: Executes `is find bar visible` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038)

<a id="fn-src-ui-native_chat-rs-nativechatpane-collect_widget_text-1713"></a>

#### `NativeChatPane::collect_widget_text` — `private` ([L1713–L1736](../../../../src/hyprpilot/ui/native_chat.rs.html#1713))

```rust,ignore
fn collect_widget_text(root: &gtk4::Widget, out: &mut String)
```

- **What it does**: Executes `collect widget text` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1738"></a>

#### `NativeChatPane::run_find_in_thread` — `private` ([L1738–L1781](../../../../src/hyprpilot/ui/native_chat.rs.html#1738))

```rust,ignore
fn run_find_in_thread(&self)
```

- **What it does**: Executes `run find in thread` on `NativeChatPane`; calls `NativeChatPane::highlight_and_scroll_find_match`.
- **Calls**: [`NativeChatPane::highlight_and_scroll_find_match`](#fn-src-ui-native_chat-rs-nativechatpane-highlight_and_scroll_find_match-1804)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`NativeChatPane::open_find_bar`](#fn-src-ui-native_chat-rs-nativechatpane-open_find_bar-1675), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038)

<a id="fn-src-ui-native_chat-rs-nativechatpane-step_find_match-1783"></a>

#### `NativeChatPane::step_find_match` — `private` ([L1783–L1802](../../../../src/hyprpilot/ui/native_chat.rs.html#1783))

```rust,ignore
fn step_find_match(&self, delta: isize)
```

- **What it does**: Executes `step find match` on `NativeChatPane`; calls `NativeChatPane::highlight_and_scroll_find_match`.
- **Calls**: [`NativeChatPane::highlight_and_scroll_find_match`](#fn-src-ui-native_chat-rs-nativechatpane-highlight_and_scroll_find_match-1804)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185)

<a id="fn-src-ui-native_chat-rs-nativechatpane-highlight_and_scroll_find_match-1804"></a>

#### `NativeChatPane::highlight_and_scroll_find_match` — `private` ([L1804–L1835](../../../../src/hyprpilot/ui/native_chat.rs.html#1804))

```rust,ignore
fn highlight_and_scroll_find_match(&self)
```

- **What it does**: Executes `highlight and scroll find match` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::run_find_in_thread`](#fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1738), [`NativeChatPane::step_find_match`](#fn-src-ui-native_chat-rs-nativechatpane-step_find_match-1783)

<a id="fn-src-ui-native_chat-rs-nativechatpane-clear_input-1837"></a>

#### `NativeChatPane::clear_input` — `pub` ([L1837–L1846](../../../../src/hyprpilot/ui/native_chat.rs.html#1837))

```rust,ignore
pub fn clear_input(&self)
```

- **What it does**: Executes `clear input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423)

<a id="fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1848"></a>

#### `NativeChatPane::copy_last_reply` — `pub` ([L1848–L1883](../../../../src/hyprpilot/ui/native_chat.rs.html#1848))

```rust,ignore
pub fn copy_last_reply(&self)
```

- **What it does**: Executes `copy last reply` on `NativeChatPane`; calls `copy_to_clipboard`.
- **Calls**: [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1885"></a>

#### `NativeChatPane::regenerate_last_reply` — `pub` ([L1885–L1887](../../../../src/hyprpilot/ui/native_chat.rs.html#1885))

```rust,ignore
pub fn regenerate_last_reply(&self)
```

- **What it does**: Executes `regenerate last reply` on `NativeChatPane`; calls `NativeChatPane::regenerate_last`.
- **Calls**: [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2949)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-3354)

<a id="fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1889"></a>

#### `NativeChatPane::edit_last_prompt` — `pub` ([L1889–L1907](../../../../src/hyprpilot/ui/native_chat.rs.html#1889))

```rust,ignore
pub fn edit_last_prompt(&self)
```

- **What it does**: Executes `edit last prompt` on `NativeChatPane`; calls `NativeChatPane::set_branch_target`, `NativeChatPane::load_into_composer`.
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3569), [`NativeChatPane::load_into_composer`](#fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-3575)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-recall_prompt_history-1909"></a>

#### `NativeChatPane::recall_prompt_history` — `private` ([L1909–L1941](../../../../src/hyprpilot/ui/native_chat.rs.html#1909))

```rust,ignore
fn recall_prompt_history(&self, delta: isize) -> bool
```

- **What it does**: Executes `recall prompt history` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423)

<a id="fn-src-ui-native_chat-rs-nativechatpane-active_conversation_id-1943"></a>

#### `NativeChatPane::active_conversation_id` — `pub` ([L1943–L1945](../../../../src/hyprpilot/ui/native_chat.rs.html#1943))

```rust,ignore
pub fn active_conversation_id(&self) -> Option<i64>
```

- **What it does**: Executes `active conversation id` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-active_conversation_title-1947"></a>

#### `NativeChatPane::active_conversation_title` — `pub` ([L1947–L1962](../../../../src/hyprpilot/ui/native_chat.rs.html#1947))

```rust,ignore
pub fn active_conversation_title(&self) -> String
```

- **What it does**: Executes `active conversation title` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-has_pending_agent_prompt-1964"></a>

#### `NativeChatPane::has_pending_agent_prompt` — `pub` ([L1964–L1967](../../../../src/hyprpilot/ui/native_chat.rs.html#1964))

```rust,ignore
pub fn has_pending_agent_prompt(&self) -> bool
```

- **What it does**: Executes `has pending agent prompt` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-reject_pending_agent_prompt-1969"></a>

#### `NativeChatPane::reject_pending_agent_prompt` — `pub` ([L1969–L1989](../../../../src/hyprpilot/ui/native_chat.rs.html#1969))

```rust,ignore
pub fn reject_pending_agent_prompt(&self)
```

- **What it does**: Executes `reject pending agent prompt` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185)

<a id="fn-src-ui-native_chat-rs-nativechatpane-select_conversation_by_id-1991"></a>

#### `NativeChatPane::select_conversation_by_id` — `pub` ([L1991–L1996](../../../../src/hyprpilot/ui/native_chat.rs.html#1991))

```rust,ignore
pub fn select_conversation_by_id(&self, cid: i64)
```

- **What it does**: Executes `select conversation by id` on `NativeChatPane`; calls `NativeChatPane::send_daemon_cmd`.
- **Calls**: [`NativeChatPane::send_daemon_cmd`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-1389)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185)

<a id="fn-src-ui-native_chat-rs-nativechatpane-show_status_banner-1998"></a>

#### `NativeChatPane::show_status_banner` — `pub` ([L1998–L2003](../../../../src/hyprpilot/ui/native_chat.rs.html#1998))

```rust,ignore
pub fn show_status_banner(&self, text: &str)
```

- **What it does**: Executes `show status banner` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_open_settings-2005"></a>

#### `NativeChatPane::set_on_open_settings` — `pub` ([L2005–L2007](../../../../src/hyprpilot/ui/native_chat.rs.html#2005))

```rust,ignore
pub fn set_on_open_settings<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on open settings` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_open_guide-2009"></a>

#### `NativeChatPane::set_on_open_guide` — `pub` ([L2009–L2011](../../../../src/hyprpilot/ui/native_chat.rs.html#2009))

```rust,ignore
pub fn set_on_open_guide<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on open guide` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-2013"></a>

#### `NativeChatPane::refresh_onboarding_cta` — `pub` ([L2013–L2018](../../../../src/hyprpilot/ui/native_chat.rs.html#2013))

```rust,ignore
pub fn refresh_onboarding_cta(&self)
```

- **What it does**: Rebuilds/refreshes `refresh onboarding cta` on `NativeChatPane`; calls `AuthMode::requires_token`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-2020), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2103)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-2020"></a>

#### `NativeChatPane::sync_providers_from_config` — `pub` ([L2020–L2059](../../../../src/hyprpilot/ui/native_chat.rs.html#2020))

```rust,ignore
pub fn sync_providers_from_config(&self)
```

- **What it does**: Synchronizes state for `sync providers from config` on `NativeChatPane`; calls `NativeChatPane::refresh_onboarding_cta`, `NativeChatPane::sync_models_from_active_provider`.
- **Calls**: [`NativeChatPane::refresh_onboarding_cta`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-2013), [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-2061)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-3603)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-2061"></a>

#### `NativeChatPane::sync_models_from_active_provider` — `private` ([L2061–L2077](../../../../src/hyprpilot/ui/native_chat.rs.html#2061))

```rust,ignore
fn sync_models_from_active_provider(&self)
```

- **What it does**: Synchronizes state for `sync models from active provider` on `NativeChatPane`; calls `AppConfig::active_provider`, `NativeChatPane::apply_model_list`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-546), [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-2079)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-2020)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-2079"></a>

#### `NativeChatPane::apply_model_list` — `private` ([L2079–L2101](../../../../src/hyprpilot/ui/native_chat.rs.html#2079))

```rust,ignore
fn apply_model_list(&self, models: Vec<String>, active_model: &str)
```

- **What it does**: Executes `apply model list` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-2061), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2103)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2103"></a>

#### `NativeChatPane::apply_global_state` — `private` ([L2103–L2265](../../../../src/hyprpilot/ui/native_chat.rs.html#2103))

```rust,ignore
fn apply_global_state(&self, gs: GlobalState)
```

- **What it does**: Executes `apply global state` on `NativeChatPane`; calls `NativeChatPane::refresh_onboarding_cta`, `AppConfig::active_provider`, `ProviderProfile::is_configured`, `NativeChatPane::apply_model_list`.
- **Calls**: [`NativeChatPane::refresh_onboarding_cta`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-2013), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-546), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-2079), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315), [`settings_dialog_open`](#fn-src-ui-settings-rs-settings_dialog_open-38), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-475)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038)

<a id="fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-2267"></a>

#### `NativeChatPane::fetch_models_for_active` — `pub` ([L2267–L2274](../../../../src/hyprpilot/ui/native_chat.rs.html#2267))

```rust,ignore
pub fn fetch_models_for_active(&self)
```

- **What it does**: Asynchronously fetches `fetch models for active` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_chat-2276"></a>

#### `NativeChatPane::new_chat` — `pub` ([L2276–L2304](../../../../src/hyprpilot/ui/native_chat.rs.html#2276))

```rust,ignore
pub fn new_chat(&self)
```

- **What it does**: Constructs a new instance `new chat` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::emit_conversation_opened`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1416), [`NativeChatPane::emit_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-1373), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1618), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-3637)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-3603)

<a id="fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-2306"></a>

#### `NativeChatPane::stop_streaming` — `pub` ([L2306–L2313](../../../../src/hyprpilot/ui/native_chat.rs.html#2306))

```rust,ignore
pub fn stop_streaming(&self)
```

- **What it does**: Executes `stop streaming` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315"></a>

#### `NativeChatPane::refresh_history` — `private` ([L2315–L2615](../../../../src/hyprpilot/ui/native_chat.rs.html#2315))

```rust,ignore
fn refresh_history(&self)
```

- **What it does**: Rebuilds/refreshes `refresh history` on `NativeChatPane`; calls `NativeChatPane::refresh_welcome_recents`, `HistoryDb::list_conversations_paged`, `NativeChatPane::emit_bg_activity`, `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2617), [`HistoryDb::list_conversations_paged`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations_paged-284), [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-1403), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397), [`NativeChatPane::rename_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-2745), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-2780), [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2103), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2276), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2697), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2617"></a>

#### `NativeChatPane::refresh_welcome_recents` — `private` ([L2617–L2695](../../../../src/hyprpilot/ui/native_chat.rs.html#2617))

```rust,ignore
fn refresh_welcome_recents( &self, container: &gtk4::Box, flow: &gtk4::FlowBox, history: &[WireConversation], active_streams: &[ActiveStreamSummary], today: chrono::NaiveDate, )
```

- **What it does**: Rebuilds/refreshes `refresh welcome recents` on `NativeChatPane`; calls `NativeChatPane::load_conversation`, `short_timestamp`.
- **Calls**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2697), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2697"></a>

#### `NativeChatPane::load_conversation` — `private` ([L2697–L2722](../../../../src/hyprpilot/ui/native_chat.rs.html#2697))

```rust,ignore
fn load_conversation(&self, id: i64, title: &str)
```

- **What it does**: Loads persisted data for `load conversation` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::emit_conversation_opened`, `NativeChatPane::send_daemon`, `NativeChatPane::conversation_view_from_local_db`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1416), [`NativeChatPane::emit_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-1373), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397), [`NativeChatPane::conversation_view_from_local_db`](#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2725), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1271), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1618)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2617)

<a id="fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2725"></a>

#### `NativeChatPane::conversation_view_from_local_db` — `private` ([L2725–L2743](../../../../src/hyprpilot/ui/native_chat.rs.html#2725))

```rust,ignore
fn conversation_view_from_local_db(&self, id: i64, title: &str) -> Option<ConversationView>
```

- **What it does**: Builds a read-only conversation view from the local history database.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`wire_messages_from_db`](../daemon/index.html#fn-src-daemon-rs-wire_messages_from_db-80)
- **Called by**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2697)

<a id="fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-2745"></a>

#### `NativeChatPane::rename_conversation` — `private` ([L2745–L2778](../../../../src/hyprpilot/ui/native_chat.rs.html#2745))

```rust,ignore
fn rename_conversation(&self, id: i64, current_title: &str)
```

- **What it does**: Executes `rename conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315)

<a id="fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-2780"></a>

#### `NativeChatPane::delete_conversation` — `private` ([L2780–L2800](../../../../src/hyprpilot/ui/native_chat.rs.html#2780))

```rust,ignore
fn delete_conversation(&self, id: i64, title: &str)
```

- **What it does**: Deletes persisted record for `delete conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315)

<a id="fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2802"></a>

#### `NativeChatPane::attach_file_path` — `pub` ([L2802–L2818](../../../../src/hyprpilot/ui/native_chat.rs.html#2802))

```rust,ignore
pub fn attach_file_path(&self, path: &std::path::Path)
```

- **What it does**: Executes `attach file path` on `NativeChatPane`; calls `NativeChatPane::refresh_attachment_chips`.
- **Calls**: [`NativeChatPane::refresh_attachment_chips`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_attachment_chips-2820)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_attachment_chips-2820"></a>

#### `NativeChatPane::refresh_attachment_chips` — `private` ([L2820–L2875](../../../../src/hyprpilot/ui/native_chat.rs.html#2820))

```rust,ignore
fn refresh_attachment_chips(&self)
```

- **What it does**: Rebuilds/refreshes `refresh attachment chips` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::attach_file_path`](#fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2802), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2877), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2877"></a>

#### `NativeChatPane::send_current_prompt` — `private` ([L2877–L2907](../../../../src/hyprpilot/ui/native_chat.rs.html#2877))

```rust,ignore
fn send_current_prompt(&self)
```

- **What it does**: Serializes and transmits `send current prompt` on `NativeChatPane`; calls `NativeChatPane::refresh_attachment_chips`, `NativeChatPane::send_prompt_text`.
- **Calls**: [`NativeChatPane::refresh_attachment_chips`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_attachment_chips-2820), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2909)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2909"></a>

#### `NativeChatPane::send_prompt_text` — `private` ([L2909–L2947](../../../../src/hyprpilot/ui/native_chat.rs.html#2909))

```rust,ignore
fn send_prompt_text(&self, text: &str)
```

- **What it does**: Serializes and transmits `send prompt text` on `NativeChatPane`; calls `NativeChatPane::set_branch_target`, `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3569), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2877)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2949"></a>

#### `NativeChatPane::regenerate_last` — `private` ([L2949–L2962](../../../../src/hyprpilot/ui/native_chat.rs.html#2949))

```rust,ignore
fn regenerate_last(&self)
```

- **What it does**: Executes `regenerate last` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1397)
- **Called by**: [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1885), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965"></a>

#### `NativeChatPane::apply_conversation_view` — `private` ([L2965–L3036](../../../../src/hyprpilot/ui/native_chat.rs.html#2965))

```rust,ignore
fn apply_conversation_view(&self, cv: ConversationView)
```

- **What it does**: Replaces the visible thread with `cv` (daemon sync or local-DB fallback).
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3569), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1416), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-3271), [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-3321), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315), [`NativeChatPane::is_find_bar_visible`](#fn-src-ui-native_chat-rs-nativechatpane-is_find_bar_visible-1709), [`NativeChatPane::run_find_in_thread`](#fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1738), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-3583), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-3637)
- **Called by**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2697), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038)

<a id="fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038"></a>

#### `NativeChatPane::handle_daemon_event` — `private` ([L3038–L3246](../../../../src/hyprpilot/ui/native_chat.rs.html#3038))

```rust,ignore
fn handle_daemon_event(&self, ev: DaemonEvent)
```

- **What it does**: Dispatches and processes `handle daemon event` on `NativeChatPane`; calls `NativeChatPane::apply_global_state`, `NativeChatPane::apply_conversation_view`, `NativeChatPane::refresh_history`, `NativeChatPane::emit_title`.
- **Calls**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2103), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2315), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1416), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-3271), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-3583), [`NativeChatPane::schedule_live_render`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-3305), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-3354), [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-3591), [`NativeChatPane::is_find_bar_visible`](#fn-src-ui-native_chat-rs-nativechatpane-is_find_bar_visible-1709), [`NativeChatPane::run_find_in_thread`](#fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1738)
- **Called by**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1248)

<a id="fn-src-ui-native_chat-rs-nativechatpane-assistant_header-3249"></a>

#### `NativeChatPane::assistant_header` — `private` ([L3249–L3269](../../../../src/hyprpilot/ui/native_chat.rs.html#3249))

```rust,ignore
fn assistant_header(model: Option<&str>) -> gtk4::Box
```

- **What it does**: Avatar + name + model chip row shown above every assistant reply.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-3271"></a>

#### `NativeChatPane::append_streaming_placeholder` — `private` ([L3271–L3302](../../../../src/hyprpilot/ui/native_chat.rs.html#3271))

```rust,ignore
fn append_streaming_placeholder(&self, _provider_name: &str, model: &str) -> gtk4::Label
```

- **What it does**: Appends rendered widget/element for `append streaming placeholder` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038)

<a id="fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-3305"></a>

#### `NativeChatPane::schedule_live_render` — `private` ([L3305–L3319](../../../../src/hyprpilot/ui/native_chat.rs.html#3305))

```rust,ignore
fn schedule_live_render(&self)
```

- **What it does**: Schedules a throttled live Markdown render of the streaming reply.
- **Calls**: [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-3321)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038)

<a id="fn-src-ui-native_chat-rs-nativechatpane-render_live_now-3321"></a>

#### `NativeChatPane::render_live_now` — `private` ([L3321–L3352](../../../../src/hyprpilot/ui/native_chat.rs.html#3321))

```rust,ignore
fn render_live_now(&self)
```

- **What it does**: Renders `render live now` on `NativeChatPane`; calls `NativeChatPane::scroll_to_bottom_if_following`, `render_markdown_widgets_with_preview`.
- **Calls**: [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-3591), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965), [`NativeChatPane::schedule_live_render`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-3305)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-3354"></a>

#### `NativeChatPane::append_error_bubble` — `private` ([L3354–L3431](../../../../src/hyprpilot/ui/native_chat.rs.html#3354))

```rust,ignore
fn append_error_bubble(&self, msg: &str)
```

- **What it does**: Appends rendered widget/element for `append error bubble` on `NativeChatPane`; calls `NativeChatPane::open_model_picker`, `NativeChatPane::regenerate_last_reply`, `classify_friendly_error`.
- **Calls**: [`NativeChatPane::open_model_picker`](#fn-src-ui-native_chat-rs-nativechatpane-open_model_picker-1646), [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1885), [`classify_friendly_error`](../ai_and_preview/index.html#fn-src-ai-mod-rs-classify_friendly_error-195)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433"></a>

#### `NativeChatPane::append_rendered_message` — `private` ([L3433–L3542](../../../../src/hyprpilot/ui/native_chat.rs.html#3433))

```rust,ignore
fn append_rendered_message( &self, role: &str, content: &str, model_badge: Option<&str>, stats: Option<&ResponseStats>, is_latest_reply: bool, msg_index: Option<usize>, )
```

- **What it does**: Appends rendered widget/element for `append rendered message` on `NativeChatPane`; calls `NativeChatPane::append_error_bubble`, `NativeChatPane::set_branch_target`, `NativeChatPane::refresh_attachment_chips`, `NativeChatPane::load_into_composer`.
- **Calls**: [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-3354), [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3569), [`NativeChatPane::refresh_attachment_chips`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_attachment_chips-2820), [`NativeChatPane::load_into_composer`](#fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-3575), [`NativeChatPane::demote_previous_latest_reply`](#fn-src-ui-native_chat-rs-nativechatpane-demote_previous_latest_reply-3545), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2949), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-604), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-3603)

<a id="fn-src-ui-native_chat-rs-nativechatpane-demote_previous_latest_reply-3545"></a>

#### `NativeChatPane::demote_previous_latest_reply` — `private` ([L3545–L3565](../../../../src/hyprpilot/ui/native_chat.rs.html#3545))

```rust,ignore
fn demote_previous_latest_reply(&self)
```

- **What it does**: Only the newest reply keeps its Regenerate button and always-visible action bar.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3569"></a>

#### `NativeChatPane::set_branch_target` — `private` ([L3569–L3573](../../../../src/hyprpilot/ui/native_chat.rs.html#3569))

```rust,ignore
fn set_branch_target(&self, target: Option<(i64, usize)>)
```

- **What it does**: Puts an earlier prompt back into the composer so it can be edited and re-sent. Arms (or clears) "edit earlier message" mode and its banner above the composer.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-185), [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1889), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2909), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-3575"></a>

#### `NativeChatPane::load_into_composer` — `private` ([L3575–L3581](../../../../src/hyprpilot/ui/native_chat.rs.html#3575))

```rust,ignore
fn load_into_composer(&self, text: &str)
```

- **What it does**: Loads persisted data for `load into composer` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1889), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-3583"></a>

#### `NativeChatPane::scroll_to_bottom` — `pub` ([L3583–L3589](../../../../src/hyprpilot/ui/native_chat.rs.html#3583))

```rust,ignore
pub fn scroll_to_bottom(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-3591"></a>

#### `NativeChatPane::scroll_to_bottom_if_following` — `pub` ([L3591–L3601](../../../../src/hyprpilot/ui/native_chat.rs.html#3591))

```rust,ignore
pub fn scroll_to_bottom_if_following(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom if following` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-3038), [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-3321)

<a id="fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-3603"></a>

#### `NativeChatPane::self_test_render_and_reset` — `pub` ([L3603–L3634](../../../../src/hyprpilot/ui/native_chat.rs.html#3603))

```rust,ignore
pub fn self_test_render_and_reset(&self)
```

- **What it does**: Executes `self test render and reset` on `NativeChatPane`; calls `NativeChatPane::append_rendered_message`, `NativeChatPane::sync_providers_from_config`, `NativeChatPane::new_chat`.
- **Calls**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-2020), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2276)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206)

<a id="fn-src-ui-native_chat-rs-clear_box-3637"></a>

#### `clear_box` — `private` ([L3637–L3641](../../../../src/hyprpilot/ui/native_chat.rs.html#3637))

```rust,ignore
fn clear_box(container: &gtk4::Box)
```

- **What it does**: Executes `clear box`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2276), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2965)

### Unit / Integration Tests

<a id="fn-src-ui-native_chat-rs-rfc3339_local-3648"></a>
- **`rfc3339_local`** ([L3648–L3654](../../../../src/hyprpilot/ui/native_chat.rs.html#3648)) — Automated test verifying: rfc3339 local. Exercises: *self-contained*
<a id="fn-src-ui-native_chat-rs-recency_groups_follow_local_calendar_days-3657"></a>
- **`recency_groups_follow_local_calendar_days`** ([L3657–L3674](../../../../src/hyprpilot/ui/native_chat.rs.html#3657)) — Automated test verifying: recency groups follow local calendar days. Exercises: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49)
<a id="fn-src-ui-native_chat-rs-thread_column_scales_with_window_within_readable_bounds-3677"></a>
- **`thread_column_scales_with_window_within_readable_bounds`** ([L3677–L3683](../../../../src/hyprpilot/ui/native_chat.rs.html#3677)) — Automated test verifying: thread column scales with window within readable bounds. Exercises: [`thread_column_width`](#fn-src-ui-native_chat-rs-thread_column_width-89)
<a id="fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-3686"></a>
- **`missing_or_bad_timestamps_are_grouped_as_older`** ([L3686–L3691](../../../../src/hyprpilot/ui/native_chat.rs.html#3686)) — Automated test verifying: missing or bad timestamps are grouped as older. Exercises: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
<a id="fn-src-ui-native_chat-rs-short_timestamps_use_time_today_and_dates_later-3694"></a>
- **`short_timestamps_use_time_today_and_dates_later`** ([L3694–L3708](../../../../src/hyprpilot/ui/native_chat.rs.html#3694)) — Automated test verifying: short timestamps use time today and dates later. Exercises: [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)

<a id="file-src-ui-markdown_gtk-rs"></a>

## File: `src/ui/markdown_gtk.rs` (1302 lines) — [View Full Source](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)

### Data Structures, Enums & Constants

- **`const INLINE_PREVIEW_HEIGHT`** (`private`, [L10–L10](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#10))
  - *Purpose*: Fixed height of a live inline artifact preview (HTML / SVG / Markdown) inside a message.
- **`type PreviewCallback`** (`pub`, [L12–L12](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#12))
- **`enum ToolCardStatus`** (`pub`, [L15–L20](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#15))
  - *Variants*: `Ok`, `Blocked`, `Rejected`, `Failed`
- **`enum MdBlock`** (`pub`, [L23–L38](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#23))
  - *Variants*: `Heading`, `Paragraph`, `ListItem`, `Blockquote`, `Code`, `ToolCard`, `Table`, `Rule`
- **`enum ListState`** (`private`, [L40–L43](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#40))
  - *Variants*: `Unordered`, `Ordered`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-45"></a>

#### `parse_markdown_blocks` — `pub` ([L45–L391](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#45))

```rust,ignore
pub fn parse_markdown_blocks(input: &str) -> Vec<MdBlock>
```

- **What it does**: Parses input into structured types for `parse markdown blocks`; calls `coalesce_tool_cards`.
- **Calls**: [`coalesce_tool_cards`](#fn-src-ui-markdown_gtk-rs-coalesce_tool_cards-395)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485), [`[test] parses_headings_lists_code_quotes_tables_and_escapes_xml`](#fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-1243), [`[test] coalesces_claude_style_tool_cards`](#fn-src-ui-markdown_gtk-rs-coalesces_claude_style_tool_cards-1256), [`[test] tool_card_unescapes_shell_ampersands_and_redirects`](#fn-src-ui-markdown_gtk-rs-tool_card_unescapes_shell_ampersands_and_redirects-1289), [`[test] chat_history_regenerate_and_markdown_pipeline`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-225)

<a id="fn-src-ui-markdown_gtk-rs-coalesce_tool_cards-395"></a>

#### `coalesce_tool_cards` — `private` ([L395–L443](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#395))

```rust,ignore
fn coalesce_tool_cards(blocks: Vec<MdBlock>) -> Vec<MdBlock>
```

- **What it does**: Collapses `format_tool_card_markdown` paragraph + fenced-output pairs into dedicated `MdBlock::ToolCard` widgets without altering the persisted SQLite Markdown format.
- **Calls**: [`parse_tool_card_header_pango`](#fn-src-ui-markdown_gtk-rs-parse_tool_card_header_pango-445)
- **Called by**: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-45)

<a id="fn-src-ui-markdown_gtk-rs-parse_tool_card_header_pango-445"></a>

#### `parse_tool_card_header_pango` — `private` ([L445–L464](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#445))

```rust,ignore
fn parse_tool_card_header_pango(pango: &str) -> Option<(ToolCardStatus, String, String)>
```

- **What it does**: Parses input into structured types for `parse tool card header pango`; calls `unescape_pango`.
- **Calls**: [`unescape_pango`](#fn-src-ui-markdown_gtk-rs-unescape_pango-466)
- **Called by**: [`coalesce_tool_cards`](#fn-src-ui-markdown_gtk-rs-coalesce_tool_cards-395)

<a id="fn-src-ui-markdown_gtk-rs-unescape_pango-466"></a>

#### `unescape_pango` — `private` ([L466–L472](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#466))

```rust,ignore
fn unescape_pango(s: &str) -> String
```

- **What it does**: Executes `unescape pango`.
- **Calls**: *none (leaf)*
- **Called by**: [`parse_tool_card_header_pango`](#fn-src-ui-markdown_gtk-rs-parse_tool_card_header_pango-445)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets-474"></a>

#### `render_markdown_widgets` — `pub` ([L474–L476](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#474))

```rust,ignore
pub fn render_markdown_widgets(container: &gtk4::Box, content: &str)
```

- **What it does**: Renders `render markdown widgets`; calls `render_markdown_widgets_with_preview`.
- **Calls**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)
- **Called by**: [`show_whats_new_dialog`](#fn-src-ui-window-rs-show_whats_new_dialog-2105), [`build_inline_preview`](#fn-src-ui-markdown_gtk-rs-build_inline_preview-1043), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-817)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485"></a>

#### `render_markdown_widgets_with_preview` — `pub` ([L485–L592](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#485))

```rust,ignore
pub fn render_markdown_widgets_with_preview( container: &gtk4::Box, content: &str, on_expand: Option<PreviewCallback>, live_artifacts: bool, )
```

- **What it does**: Renders Markdown into GTK widgets. With `on_expand`, fenced `html`, `svg` and `markdown` blocks become inline **artifact cards** with Preview / Code tabs and an Expand button that opens the full preview viewer. `live_artifacts` makes those cards open on the Preview tab immediately (used for the newest reply); older replies start on the Code tab so long histories do not spawn a web view per artifact until the user asks for one.
- **Calls**: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-45), [`preview_kind_for_lang`](#fn-src-ui-markdown_gtk-rs-preview_kind_for_lang-594), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-927), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-658), [`build_tool_card`](#fn-src-ui-markdown_gtk-rs-build_tool_card-678), [`build_table_card`](#fn-src-ui-markdown_gtk-rs-build_table_card-1193)
- **Called by**: [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-3321), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-474)

<a id="fn-src-ui-markdown_gtk-rs-preview_kind_for_lang-594"></a>

#### `preview_kind_for_lang` — `private` ([L594–L601](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#594))

```rust,ignore
fn preview_kind_for_lang(lang: &str) -> Option<PreviewKind>
```

- **What it does**: Executes `preview kind for lang`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)

<a id="fn-src-ui-markdown_gtk-rs-icon_action_button-604"></a>

#### `icon_action_button` — `pub` ([L604–L612](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#604))

```rust,ignore
pub fn icon_action_button(icon: &str, tooltip: &str) -> gtk4::Button
```

- **What it does**: Small flat icon button with a tooltip, used in message and code-card toolbars.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-927)

<a id="fn-src-ui-markdown_gtk-rs-copy_button-615"></a>

#### `copy_button` — `pub` ([L615–L641](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#615))

```rust,ignore
pub fn copy_button(text: &str, tooltip: &str, with_label: bool) -> gtk4::Button
```

- **What it does**: Copy button that shows a check mark for a moment after copying `text`.
- **Calls**: [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-604), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86)
- **Called by**: [`show_onboarding_dialog`](#fn-src-ui-window-rs-show_onboarding_dialog-1636), [`show_bug_report_dialog`](#fn-src-ui-window-rs-show_bug_report_dialog-1744), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3433), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-658), [`build_tool_card`](#fn-src-ui-markdown_gtk-rs-build_tool_card-678), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-927)

<a id="fn-src-ui-markdown_gtk-rs-code_scroller-643"></a>

#### `code_scroller` — `private` ([L643–L656](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#643))

```rust,ignore
fn code_scroller(code: &str) -> gtk4::ScrolledWindow
```

- **What it does**: Executes `code scroller`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-658), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-927)

<a id="fn-src-ui-markdown_gtk-rs-build_code_card-658"></a>

#### `build_code_card` — `private` ([L658–L675](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#658))

```rust,ignore
fn build_code_card(lang: &str, code: &str) -> gtk4::Box
```

- **What it does**: Constructs and wires `build code card`; calls `copy_button`, `code_scroller`.
- **Calls**: [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`code_scroller`](#fn-src-ui-markdown_gtk-rs-code_scroller-643)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)

<a id="fn-src-ui-markdown_gtk-rs-build_tool_card-678"></a>

#### `build_tool_card` — `private` ([L678–L844](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#678))

```rust,ignore
fn build_tool_card( status: ToolCardStatus, verb: &str, summary: &str, lang: &str, output: Option<&str>, ) -> gtk4::Box
```

- **What it does**: Builds a compact, Claude-style collapsible tool execution card for System Agent turns.
- **Calls**: [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`render_diff_pango`](#fn-src-ui-markdown_gtk-rs-render_diff_pango-846)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)

<a id="fn-src-ui-markdown_gtk-rs-render_diff_pango-846"></a>

#### `render_diff_pango` — `private` ([L846–L876](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#846))

```rust,ignore
fn render_diff_pango(diff: &str) -> String
```

- **What it does**: Renders `render diff pango`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_tool_card`](#fn-src-ui-markdown_gtk-rs-build_tool_card-678)

<a id="fn-src-ui-markdown_gtk-rs-artifact_title-878"></a>

#### `artifact_title` — `private` ([L878–L887](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#878))

```rust,ignore
fn artifact_title(kind: PreviewKind) -> (&'static str, &'static str)
```

- **What it does**: Executes `artifact title`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_artifact_title`](#fn-src-ui-markdown_gtk-rs-extract_artifact_title-889), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-927)

<a id="fn-src-ui-markdown_gtk-rs-extract_artifact_title-889"></a>

#### `extract_artifact_title` — `private` ([L889–L923](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#889))

```rust,ignore
fn extract_artifact_title(kind: PreviewKind, code: &str) -> String
```

- **What it does**: Extracts structured items from `extract artifact title`; calls `artifact_title`.
- **Calls**: [`artifact_title`](#fn-src-ui-markdown_gtk-rs-artifact_title-878)
- **Called by**: [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-927)

<a id="fn-src-ui-markdown_gtk-rs-build_artifact_card-927"></a>

#### `build_artifact_card` — `private` ([L927–L1040](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#927))

```rust,ignore
fn build_artifact_card( kind: PreviewKind, lang: &str, code: &str, on_expand: PreviewCallback, live: bool, ) -> gtk4::Box
```

- **What it does**: Claude-style inline artifact: a live preview of HTML / SVG / Markdown inside the message, with Preview / Code tabs, Copy, and Expand (opens the full in-window preview viewer).
- **Calls**: [`artifact_title`](#fn-src-ui-markdown_gtk-rs-artifact_title-878), [`extract_artifact_title`](#fn-src-ui-markdown_gtk-rs-extract_artifact_title-889), [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-604), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`code_scroller`](#fn-src-ui-markdown_gtk-rs-code_scroller-643), [`build_inline_preview`](#fn-src-ui-markdown_gtk-rs-build_inline_preview-1043)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)

<a id="fn-src-ui-markdown_gtk-rs-build_inline_preview-1043"></a>

#### `build_inline_preview` — `private` ([L1043–L1076](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1043))

```rust,ignore
fn build_inline_preview(kind: PreviewKind, code: &str, on_expand: &PreviewCallback) -> gtk4::Widget
```

- **What it does**: Builds the live preview body of an artifact card.
- **Calls**: [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-208), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-474)
- **Called by**: [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-927)

<a id="fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-1084"></a>

#### `sandboxed_preview_webview` — `pub` ([L1084–L1130](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1084))

```rust,ignore
pub fn sandboxed_preview_webview() -> webkit6::WebView
```

- **What it does**: A WebView for untrusted (usually model-generated) pages. JavaScript stays on so interactive artifacts work, but the page is contained: - an ephemeral network session (no cookies/storage/cache shared with Web Portals); - no automatic popups and no cross-file reads from `file://` pages; - clicked links open in the user's browser instead of navigating the preview away.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`inline_web_preview`](#fn-src-ui-markdown_gtk-rs-inline_web_preview-1144), [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-852)

<a id="fn-src-ui-markdown_gtk-rs-inline_web_preview-1133"></a>

#### `inline_web_preview` — `private` ([L1133–L1141](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1133))

```rust,ignore
fn inline_web_preview(html: &str, _on_expand: &PreviewCallback) -> gtk4::Widget
```

- **What it does**: Executes `inline web preview`; calls `sandboxed_preview_webview`.
- **Calls**: [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-1084)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-markdown_gtk-rs-inline_web_preview-1144"></a>

#### `inline_web_preview` — `private` ([L1144–L1191](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1144))

```rust,ignore
fn inline_web_preview(html: &str, on_expand: &PreviewCallback) -> gtk4::Widget
```

- **What it does**: Executes `inline web preview`; calls `open_html_in_browser`.
- **Calls**: [`open_html_in_browser`](#fn-src-ui-mod-rs-open_html_in_browser-63)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-markdown_gtk-rs-build_table_card-1193"></a>

#### `build_table_card` — `private` ([L1193–L1236](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1193))

```rust,ignore
fn build_table_card(headers: &[String], rows: &[Vec<String>]) -> gtk4::Frame
```

- **What it does**: Constructs and wires `build table card`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)

### Unit / Integration Tests

<a id="fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-1243"></a>
- **`parses_headings_lists_code_quotes_tables_and_escapes_xml`** ([L1243–L1253](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1243)) — Automated test verifying: parses headings lists code quotes tables and escapes xml. Exercises: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-45)
<a id="fn-src-ui-markdown_gtk-rs-coalesces_claude_style_tool_cards-1256"></a>
- **`coalesces_claude_style_tool_cards`** ([L1256–L1286](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1256)) — Automated test verifying: coalesces claude style tool cards. Exercises: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-45)
<a id="fn-src-ui-markdown_gtk-rs-tool_card_unescapes_shell_ampersands_and_redirects-1289"></a>
- **`tool_card_unescapes_shell_ampersands_and_redirects`** ([L1289–L1301](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1289)) — Automated test verifying: tool card unescapes shell ampersands and redirects. Exercises: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-45)

<a id="file-src-ui-preview-rs"></a>

## File: `src/ui/preview.rs` (978 lines) — [View Full Source](../../../../src/hyprpilot/ui/preview.rs.html)

### Data Structures, Enums & Constants

- **`const MAX_PREVIEW_TEXT_BYTES`** (`private`, [L16–L16](../../../../src/hyprpilot/ui/preview.rs.html#16))
- **`struct PreviewPane`** (`pub`, [L35–L38](../../../../src/hyprpilot/ui/preview.rs.html#35))
  - *Fields*: `root: gtk4::Box`, `state: Rc<RefCell<PreviewState>>`
- **`struct PreviewState`** (`private`, [L40–L72](../../../../src/hyprpilot/ui/preview.rs.html#40))
  - *Fields*: `open_btn: gtk4::Button`, `path_entry: gtk4::Entry`, `open_ext_btn: gtk4::Button`, `mode_badge: gtk4::Label`, `stack: gtk4::Stack`, `pdf_bar: gtk4::Box`, `pdf_prev_btn: gtk4::Button`, `pdf_page_lbl: gtk4::Label`, `pdf_next_btn: gtk4::Button`, `pdf_text_btn: gtk4::ToggleButton`, `img_bar: gtk4::Box`, `img_zoom_lbl: gtk4::Label`, `img_zoom_pct: Option<i32>`, `picture: gtk4::Picture`, `md_box: gtk4::Box`, `text_view: gtk4::TextView`, `status_lbl: gtk4::Label`, `current_file: Option<PathBuf>`, `web_container: gtk4::Box`, `webview: Option<webkit6::WebView>`, `win_webview: Option<crate::ui::win_webview::WinWebViewHost>`, `current_pdf: Option<PathBuf>`, `pdf_page: u32`, `pdf_total: u32`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-preview-rs-read_preview_text_bounded-18"></a>

#### `read_preview_text_bounded` — `private` ([L18–L32](../../../../src/hyprpilot/ui/preview.rs.html#18))

```rust,ignore
fn read_preview_text_bounded(path: &Path) -> std::io::Result<(String, bool, u64)>
```

- **What it does**: Executes `read preview text bounded`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522)

<a id="fn-src-ui-preview-rs-set_mode_badge-74"></a>

#### `set_mode_badge` — `private` ([L74–L80](../../../../src/hyprpilot/ui/preview.rs.html#74))

```rust,ignore
fn set_mode_badge(badge: &gtk4::Label, text: &str, state_cls: &str)
```

- **What it does**: Executes `set mode badge`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-669)

<a id="fn-src-ui-preview-rs-previewpane-new-83"></a>

#### `PreviewPane::new` — `pub` ([L83–L407](../../../../src/hyprpilot/ui/preview.rs.html#83))

```rust,ignore
pub fn new(parent_window: Option<gtk4::Window>) -> Self
```

- **What it does**: Constructs a new instance `new` on `PreviewPane`; calls `PreviewPane::adjust_image_zoom`, `PreviewPane::set_image_zoom`, `NativeChatPane::wire_signals`, `open_uri_external`.
- **Calls**: [`PreviewPane::adjust_image_zoom`](#fn-src-ui-preview-rs-previewpane-adjust_image_zoom-718), [`PreviewPane::set_image_zoom`](#fn-src-ui-preview-rs-previewpane-set_image_zoom-724), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1423), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206)

<a id="fn-src-ui-preview-rs-previewpane-set_on_close-409"></a>

#### `PreviewPane::set_on_close` — `pub` ([L409–L411](../../../../src/hyprpilot/ui/preview.rs.html#409))

```rust,ignore
pub fn set_on_close(&self, cb: impl Fn() + 'static)
```

- **What it does**: Executes `set on close` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-preview-rs-previewpane-prompt_open_file-414"></a>

#### `PreviewPane::prompt_open_file` — `pub` ([L414–L417](../../../../src/hyprpilot/ui/preview.rs.html#414))

```rust,ignore
pub fn prompt_open_file(&self)
```

- **What it does**: Opens the native file chooser dialog for loading a local file into the preview sheet.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-preview-rs-previewpane-wire_signals-420"></a>

#### `PreviewPane::wire_signals` — `private` ([L420–L513](../../../../src/hyprpilot/ui/preview.rs.html#420))

```rust,ignore
fn wire_signals( &self, parent_window: Option<gtk4::Window>, open_btn: gtk4::Button, path_entry: gtk4::Entry, go_btn: gtk4::Button, close_btn: gtk4::Button, pdf_prev_btn: gtk4::Button, pdf_next_btn: gtk4::Button, pdf_zoom_out: gtk4::Button, pdf_zoom_in: gtk4::Button, pdf_text_btn: gtk4::ToggleButton, copy_text_btn: gtk4::Button, )
```

- **What it does**: Executes `wire signals` on `PreviewPane`; calls `PreviewPane::open_file`, `PreviewPane::step_pdf_page`, `PreviewPane::adjust_pdf_dpi`, `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-698), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-710), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-preview-rs-previewpane-next_gen-515"></a>

#### `PreviewPane::next_gen` — `private` ([L515–L520](../../../../src/hyprpilot/ui/preview.rs.html#515))

```rust,ignore
fn next_gen(&self) -> u64
```

- **What it does**: Executes `next gen` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-669), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750)

<a id="fn-src-ui-preview-rs-previewpane-open_file-522"></a>

#### `PreviewPane::open_file` — `pub` ([L522–L667](../../../../src/hyprpilot/ui/preview.rs.html#522))

```rust,ignore
pub fn open_file(&self, path: &Path)
```

- **What it does**: Opens modal/resource for `open file` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::show_error`, `PreviewPane::load_web_uri`, `PreviewPane::set_image_zoom`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-515), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-843), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-881), [`PreviewPane::set_image_zoom`](#fn-src-ui-preview-rs-previewpane-set_image_zoom-724), [`PreviewPane::show_info`](#fn-src-ui-preview-rs-previewpane-show_info-835), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-905), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-817), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-829), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750), [`set_mode_badge`](#fn-src-ui-preview-rs-set_mode_badge-74), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`read_preview_text_bounded`](#fn-src-ui-preview-rs-read_preview_text_bounded-18), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-208), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-56)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1439), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-420)

<a id="fn-src-ui-preview-rs-previewpane-preview_inline-669"></a>

#### `PreviewPane::preview_inline` — `pub` ([L669–L696](../../../../src/hyprpilot/ui/preview.rs.html#669))

```rust,ignore
pub fn preview_inline(&self, kind: PreviewKind, title: &str, content: &str)
```

- **What it does**: Executes `preview inline` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::load_web_html`, `PreviewPane::render_markdown`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-515), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-905), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-817), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-829), [`set_mode_badge`](#fn-src-ui-preview-rs-set_mode_badge-74), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-208)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-945)

<a id="fn-src-ui-preview-rs-previewpane-step_pdf_page-698"></a>

#### `PreviewPane::step_pdf_page` — `private` ([L698–L708](../../../../src/hyprpilot/ui/preview.rs.html#698))

```rust,ignore
fn step_pdf_page(&self, delta: i32)
```

- **What it does**: Executes `step pdf page` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-420)

<a id="fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-710"></a>

#### `PreviewPane::adjust_pdf_dpi` — `private` ([L710–L716](../../../../src/hyprpilot/ui/preview.rs.html#710))

```rust,ignore
fn adjust_pdf_dpi(&self, delta: i32)
```

- **What it does**: Executes `adjust pdf dpi` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-420)

<a id="fn-src-ui-preview-rs-previewpane-adjust_image_zoom-718"></a>

#### `PreviewPane::adjust_image_zoom` — `private` ([L718–L722](../../../../src/hyprpilot/ui/preview.rs.html#718))

```rust,ignore
fn adjust_image_zoom(&self, delta: i32)
```

- **What it does**: Executes `adjust image zoom` on `PreviewPane`; calls `PreviewPane::set_image_zoom`.
- **Calls**: [`PreviewPane::set_image_zoom`](#fn-src-ui-preview-rs-previewpane-set_image_zoom-724)
- **Called by**: [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-83)

<a id="fn-src-ui-preview-rs-previewpane-set_image_zoom-724"></a>

#### `PreviewPane::set_image_zoom` — `private` ([L724–L748](../../../../src/hyprpilot/ui/preview.rs.html#724))

```rust,ignore
fn set_image_zoom(&self, zoom: Option<i32>)
```

- **What it does**: Executes `set image zoom` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-83), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`PreviewPane::adjust_image_zoom`](#fn-src-ui-preview-rs-previewpane-adjust_image_zoom-718)

<a id="fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750"></a>

#### `PreviewPane::refresh_current_pdf` — `private` ([L750–L815](../../../../src/hyprpilot/ui/preview.rs.html#750))

```rust,ignore
fn refresh_current_pdf(&self)
```

- **What it does**: Rebuilds/refreshes `refresh current pdf` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::show_info`, `PreviewPane::render_plain_text`, `PreviewPane::show_error`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-515), [`PreviewPane::show_info`](#fn-src-ui-preview-rs-previewpane-show_info-835), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-829), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-843), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-171), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-325), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-92)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-420), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-698), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-710)

<a id="fn-src-ui-preview-rs-previewpane-render_markdown-817"></a>

#### `PreviewPane::render_markdown` — `private` ([L817–L827](../../../../src/hyprpilot/ui/preview.rs.html#817))

```rust,ignore
fn render_markdown(&self, md: &str)
```

- **What it does**: Renders `render markdown` on `PreviewPane`; calls `render_markdown_widgets`.
- **Calls**: [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-474)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-669)

<a id="fn-src-ui-preview-rs-previewpane-render_plain_text-829"></a>

#### `PreviewPane::render_plain_text` — `private` ([L829–L833](../../../../src/hyprpilot/ui/preview.rs.html#829))

```rust,ignore
fn render_plain_text(&self, txt: &str)
```

- **What it does**: Renders `render plain text` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-669), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-905)

<a id="fn-src-ui-preview-rs-previewpane-show_info-835"></a>

#### `PreviewPane::show_info` — `private` ([L835–L841](../../../../src/hyprpilot/ui/preview.rs.html#835))

```rust,ignore
fn show_info(&self, msg: &str)
```

- **What it does**: Executes `show info` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750)

<a id="fn-src-ui-preview-rs-previewpane-show_error-843"></a>

#### `PreviewPane::show_error` — `private` ([L843–L849](../../../../src/hyprpilot/ui/preview.rs.html#843))

```rust,ignore
fn show_error(&self, msg: &str)
```

- **What it does**: Executes `show error` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-881), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-905)

<a id="fn-src-ui-preview-rs-previewpane-ensure_webview-852"></a>

#### `PreviewPane::ensure_webview` — `private` ([L852–L866](../../../../src/hyprpilot/ui/preview.rs.html#852))

```rust,ignore
fn ensure_webview(&self) -> webkit6::WebView
```

- **What it does**: Executes `ensure webview` on `PreviewPane`; calls `sandboxed_preview_webview`.
- **Calls**: [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-1084)
- **Called by**: [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-881), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-905)

<a id="fn-src-ui-preview-rs-previewpane-ensure_win_webview-869"></a>

#### `PreviewPane::ensure_win_webview` — `private` ([L869–L879](../../../../src/hyprpilot/ui/preview.rs.html#869))

```rust,ignore
fn ensure_win_webview(&self) -> crate::ui::win_webview::WinWebViewHost
```

- **What it does**: Executes `ensure win webview` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-881), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-905)

<a id="fn-src-ui-preview-rs-previewpane-load_web_uri-881"></a>

#### `PreviewPane::load_web_uri` — `private` ([L881–L903](../../../../src/hyprpilot/ui/preview.rs.html#881))

```rust,ignore
fn load_web_uri(&self, uri: &str)
```

- **What it does**: Loads persisted data for `load web uri` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::ensure_win_webview`, `PreviewPane::show_error`, `open_uri_external`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-852), [`PreviewPane::ensure_win_webview`](#fn-src-ui-preview-rs-previewpane-ensure_win_webview-869), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-843), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522)

<a id="fn-src-ui-preview-rs-previewpane-load_web_html-905"></a>

#### `PreviewPane::load_web_html` — `private` ([L905–L926](../../../../src/hyprpilot/ui/preview.rs.html#905))

```rust,ignore
fn load_web_html(&self, html: &str)
```

- **What it does**: Loads persisted data for `load web html` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::ensure_win_webview`, `PreviewPane::show_error`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-852), [`PreviewPane::ensure_win_webview`](#fn-src-ui-preview-rs-previewpane-ensure_win_webview-869), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-843), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-829)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-522), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-669)

<a id="fn-src-ui-preview-rs-previewpane-set_native_overlays_visible-929"></a>

#### `PreviewPane::set_native_overlays_visible` — `pub` ([L929–L943](../../../../src/hyprpilot/ui/preview.rs.html#929))

```rust,ignore
pub fn set_native_overlays_visible(&self, visible: bool)
```

- **What it does**: Shows or hides the Windows child WebView2 preview surface beneath modal dialogs/popovers.
- **Calls**: *none (leaf)*
- **Called by**: [`OverlayGuard::push`](#fn-src-ui-window-rs-overlayguard-push-38), [`OverlayGuard::pop`](#fn-src-ui-window-rs-overlayguard-pop-47)

<a id="fn-src-ui-preview-rs-previewpane-self_test_preview-945"></a>

#### `PreviewPane::self_test_preview` — `pub` ([L945–L977](../../../../src/hyprpilot/ui/preview.rs.html#945))

```rust,ignore
pub fn self_test_preview(&self)
```

- **What it does**: Executes `self test preview` on `PreviewPane`; calls `PreviewPane::preview_inline`.
- **Calls**: [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-669)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206)

<a id="file-src-ui-web_portal-rs"></a>

## File: `src/ui/web_portal.rs` (910 lines) — [View Full Source](../../../../src/hyprpilot/ui/web_portal.rs.html)

### Data Structures, Enums & Constants

- **`struct WebPortalPane`** (`pub`, [L9–L20](../../../../src/hyprpilot/ui/web_portal.rs.html#9))
  - *Fields*: `root: gtk4::Box`, `config: Rc<RefCell<AppConfig>>`, `inner: Rc<RefCell<PortalState>>`, `win_inner: Rc<RefCell<WinPortalState>>`, `fallback_list: gtk4::ListBox`, `on_portal_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`
- **`struct WinPortalState`** (`private`, [L45–L57](../../../../src/hyprpilot/ui/web_portal.rs.html#45))
  - *Fields*: `data_dir: std::path::PathBuf`, `stack: gtk4::Stack`, `views: HashMap<String, crate::ui::win_webview::WinWebViewHost>`, `urls: HashMap<String, String>`, `buttons: HashMap<String, gtk4::ToggleButton>`, `tab_bar: gtk4::Box`, `active_id: String`, `url_entry: gtk4::Entry`, `syncing: bool`, `overlay_suppressed: bool`, `copied_flash: bool`
- **`struct PortalState`** (`private`, [L60–L73](../../../../src/hyprpilot/ui/web_portal.rs.html#60))
  - *Fields*: `session: webkit6::NetworkSession`, `stack: gtk4::Stack`, `views: HashMap<String, webkit6::WebView>`, `urls: HashMap<String, String>`, `buttons: HashMap<String, gtk4::ToggleButton>`, `tab_bar: gtk4::Box`, `active_id: String`, `url_entry: gtk4::Entry`, `load_spinner: gtk4::Spinner`, `back_btn: gtk4::Button`, `fwd_btn: gtk4::Button`, `syncing: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-web_portal-rs-normalize_nav_url-23"></a>

#### `normalize_nav_url` — `private` ([L23–L42](../../../../src/hyprpilot/ui/web_portal.rs.html#23))

```rust,ignore
fn normalize_nav_url(raw: &str) -> Option<String>
```

- **What it does**: Executes `normalize nav url`.
- **Calls**: *none (leaf)*
- **Called by**: [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-76)

<a id="fn-src-ui-web_portal-rs-webportalpane-new-76"></a>

#### `WebPortalPane::new` — `pub` ([L76–L524](../../../../src/hyprpilot/ui/web_portal.rs.html#76))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>) -> Self
```

- **What it does**: Constructs a new instance `new` on `WebPortalPane`; calls `WebPortalPane::rebuild_tabs`, `data_dir`, `normalize_nav_url`, `copy_to_clipboard`.
- **Calls**: [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-550), [`data_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-data_dir-319), [`normalize_nav_url`](#fn-src-ui-web_portal-rs-normalize_nav_url-23), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206)

<a id="fn-src-ui-web_portal-rs-webportalpane-set_on_portal_change-526"></a>

#### `WebPortalPane::set_on_portal_change` — `pub` ([L526–L535](../../../../src/hyprpilot/ui/web_portal.rs.html#526))

```rust,ignore
pub fn set_on_portal_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on portal change` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-537"></a>

#### `WebPortalPane::ensure_active_loaded` — `pub` ([L537–L548](../../../../src/hyprpilot/ui/web_portal.rs.html#537))

```rust,ignore
pub fn ensure_active_loaded(&self)
```

- **What it does**: Executes `ensure active loaded` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-550"></a>

#### `WebPortalPane::rebuild_tabs` — `pub` ([L550–L700](../../../../src/hyprpilot/ui/web_portal.rs.html#550))

```rust,ignore
pub fn rebuild_tabs(&self)
```

- **What it does**: Executes `rebuild tabs` on `WebPortalPane`; calls `open_uri_external`.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-76)

<a id="fn-src-ui-web_portal-rs-webportalpane-activate_portal-703"></a>

#### `WebPortalPane::activate_portal` — `private` ([L703–L821](../../../../src/hyprpilot/ui/web_portal.rs.html#703))

```rust,ignore
fn activate_portal( inner: &Rc<RefCell<PortalState>>, config: &Rc<RefCell<AppConfig>>, on_portal_change: &Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>, id: &str, )
```

- **What it does**: Executes `activate portal` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-webportalpane-activate_win_portal-824"></a>

#### `WebPortalPane::activate_win_portal` — `private` ([L824–L881](../../../../src/hyprpilot/ui/web_portal.rs.html#824))

```rust,ignore
fn activate_win_portal( inner: &Rc<RefCell<WinPortalState>>, config: &Rc<RefCell<AppConfig>>, on_portal_change: &Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>, id: &str, )
```

- **What it does**: Executes `activate win portal` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-webportalpane-set_native_overlays_visible-884"></a>

#### `WebPortalPane::set_native_overlays_visible` — `pub` ([L884–L899](../../../../src/hyprpilot/ui/web_portal.rs.html#884))

```rust,ignore
pub fn set_native_overlays_visible(&self, visible: bool)
```

- **What it does**: Shows or hides native child WebView2 surfaces so GTK popovers/dialogs are never occluded.
- **Calls**: *none (leaf)*
- **Called by**: [`OverlayGuard::push`](#fn-src-ui-window-rs-overlayguard-push-38), [`OverlayGuard::pop`](#fn-src-ui-window-rs-overlayguard-pop-47)

<a id="fn-src-ui-web_portal-rs-portalstate-current_view-904"></a>

#### `PortalState::current_view` — `private` ([L904–L906](../../../../src/hyprpilot/ui/web_portal.rs.html#904))

```rust,ignore
fn current_view(&self) -> Option<&webkit6::WebView>
```

- **What it does**: Executes `current view` on `PortalState`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-_keep_portal_entry_used-910"></a>

#### `_keep_portal_entry_used` — `private` ([L910–L910](../../../../src/hyprpilot/ui/web_portal.rs.html#910))

```rust,ignore
fn _keep_portal_entry_used(_: PortalEntry)
```

- **What it does**: Executes ` keep portal entry used`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="file-src-ui-settings-rs"></a>

## File: `src/ui/settings.rs` (2126 lines) — [View Full Source](../../../../src/hyprpilot/ui/settings.rs.html)

### Data Structures, Enums & Constants

- **`const HOTKEY_PRESETS`** (`private`, [L16–L16](../../../../src/hyprpilot/ui/settings.rs.html#16))
- **`enum RecordTarget`** (`private`, [L43–L47](../../../../src/hyprpilot/ui/settings.rs.html#43))
  - *Variants*: `None`, `Gui`, `Tui`
- **`type RecordedCb`** (`private`, [L175–L175](../../../../src/hyprpilot/ui/settings.rs.html#175))

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-settings-rs-settings_dialog_open-38"></a>

#### `settings_dialog_open` — `pub` ([L38–L40](../../../../src/hyprpilot/ui/settings.rs.html#38))

```rust,ignore
pub fn settings_dialog_open() -> bool
```

- **What it does**: Whether the Settings dialog is currently open on the GTK main thread. While it is open, the dialog's in-memory `AppConfig` holds edits that are only written to disk when the dialog closes. Callers that would otherwise reload `config.toml` into the shared config (e.g. on every daemon `GlobalSnapshot`) must skip that reload, or the unsaved edits are silently discarded.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2103)

<a id="fn-src-ui-settings-rs-sync_hyprland_in_background-51"></a>

#### `sync_hyprland_in_background` — `private` ([L51–L64](../../../../src/hyprpilot/ui/settings.rs.html#51))

```rust,ignore
fn sync_hyprland_in_background( snapshot: AppConfig, done: impl FnOnce(Result<std::path::PathBuf, String>) + 'static, )
```

- **What it does**: Writes the Hyprland snippets and runs `hyprctl reload` on a worker thread (a reload can take a noticeable moment), then reports back on the GTK main loop.
- **Calls**: [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-690)
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-177)

<a id="fn-src-ui-settings-rs-show_settings_dialog-66"></a>

#### `show_settings_dialog` — `pub` ([L66–L173](../../../../src/hyprpilot/ui/settings.rs.html#66))

```rust,ignore
pub fn show_settings_dialog<F>( parent: &adw::ApplicationWindow, config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, initial_tab: Option<&str>, on_saved: F, ) -> adw::Window where F: Fn(&AppConfig) + 'static,
```

- **What it does**: Executes `show settings dialog`; calls `AppConfig::save`, `AppConfig::load`, `build_general_page`, `build_providers_page`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-538), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-475), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-177), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-1022), [`build_portals_page`](#fn-src-ui-settings-rs-build_portals_page-1771), [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-2042)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2206)

<a id="fn-src-ui-settings-rs-build_general_page-177"></a>

#### `build_general_page` — `private` ([L177–L1020](../../../../src/hyprpilot/ui/settings.rs.html#177))

```rust,ignore
fn build_general_page( config: Rc<RefCell<AppConfig>>, recording: Rc<Cell<RecordTarget>>, app: Option<gtk4::Application>, ) -> (adw::PreferencesPage, RecordedCb)
```

- **What it does**: Constructs and wires `build general page`; calls `AppConfig::ensure_telemetry_install_id`, `build_hotkey_selector_row`, `format_hyprland_hotkey`, `update_hotkey_row_widgets`.
- **Calls**: [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-558), [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-2005), [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-649), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-2033), [`sync_hyprland_in_background`](#fn-src-ui-settings-rs-sync_hyprland_in_background-51), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-21), [`stop_running_daemon_for_upgrade`](../daemon/index.html#fn-src-daemon-rs-stop_running_daemon_for_upgrade-2810), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-331), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-build_providers_page-1022"></a>

#### `build_providers_page` — `private` ([L1022–L1769](../../../../src/hyprpilot/ui/settings.rs.html#1022))

```rust,ignore
fn build_providers_page( config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> (adw::PreferencesPage, Rc<dyn Fn()>)
```

- **What it does**: Constructs and wires `build providers page`; calls `ProviderProfile::is_configured`, `AppConfig::save`, `AuthMode::requires_token`, `open_uri_external`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-538), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54), [`auth_to_idx`](#fn-src-ui-settings-rs-auth_to_idx-1973), [`idx_to_auth`](#fn-src-ui-settings-rs-idx_to_auth-1982), [`parse_headers`](#fn-src-ui-settings-rs-parse_headers-1991), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-build_portals_page-1771"></a>

#### `build_portals_page` — `private` ([L1771–L1944](../../../../src/hyprpilot/ui/settings.rs.html#1771))

```rust,ignore
fn build_portals_page( config: Rc<RefCell<AppConfig>>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build portals page`; calls `AppConfig::save`, `data_dir`, `normalize_portal_url`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-538), [`data_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-data_dir-319), [`normalize_portal_url`](#fn-src-ui-settings-rs-normalize_portal_url-1946)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-normalize_portal_url-1946"></a>

#### `normalize_portal_url` — `private` ([L1946–L1971](../../../../src/hyprpilot/ui/settings.rs.html#1946))

```rust,ignore
fn normalize_portal_url(raw: &str) -> Option<String>
```

- **What it does**: Executes `normalize portal url`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_portals_page`](#fn-src-ui-settings-rs-build_portals_page-1771)

<a id="fn-src-ui-settings-rs-auth_to_idx-1973"></a>

#### `auth_to_idx` — `private` ([L1973–L1980](../../../../src/hyprpilot/ui/settings.rs.html#1973))

```rust,ignore
fn auth_to_idx(mode: &AuthMode) -> u32
```

- **What it does**: Executes `auth to idx`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-1022)

<a id="fn-src-ui-settings-rs-idx_to_auth-1982"></a>

#### `idx_to_auth` — `private` ([L1982–L1989](../../../../src/hyprpilot/ui/settings.rs.html#1982))

```rust,ignore
fn idx_to_auth(idx: u32) -> AuthMode
```

- **What it does**: Executes `idx to auth`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-1022)

<a id="fn-src-ui-settings-rs-parse_headers-1991"></a>

#### `parse_headers` — `private` ([L1991–L2003](../../../../src/hyprpilot/ui/settings.rs.html#1991))

```rust,ignore
fn parse_headers(raw: &str) -> BTreeMap<String, String>
```

- **What it does**: Parses input into structured types for `parse headers`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-1022)

<a id="fn-src-ui-settings-rs-build_hotkey_selector_row-2005"></a>

#### `build_hotkey_selector_row` — `private` ([L2005–L2031](../../../../src/hyprpilot/ui/settings.rs.html#2005))

```rust,ignore
fn build_hotkey_selector_row( title: &str, initial_hotkey: &str, ) -> (adw::ActionRow, gtk4::DropDown, gtk4::ToggleButton)
```

- **What it does**: Constructs and wires `build hotkey selector row`; calls `format_hyprland_hotkey`, `update_hotkey_row_widgets`.
- **Calls**: [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-649), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-2033)
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-177)

<a id="fn-src-ui-settings-rs-update_hotkey_row_widgets-2033"></a>

#### `update_hotkey_row_widgets` — `private` ([L2033–L2040](../../../../src/hyprpilot/ui/settings.rs.html#2033))

```rust,ignore
fn update_hotkey_row_widgets(row: &adw::ActionRow, dd: &gtk4::DropDown, norm_hotkey: &str)
```

- **What it does**: Executes `update hotkey row widgets`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-177), [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-2005)

<a id="fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-2042"></a>

#### `gdk_event_to_hyprland_combo` — `private` ([L2042–L2101](../../../../src/hyprpilot/ui/settings.rs.html#2042))

```rust,ignore
fn gdk_event_to_hyprland_combo( key: gtk4::gdk::Key, mods: gtk4::gdk::ModifierType, ) -> Option<String>
```

- **What it does**: Executes `gdk event to hyprland combo`.
- **Calls**: *none (leaf)*
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66), [`[test] converts_gdk_combo_to_hyprland_format`](#fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-2109)

### Unit / Integration Tests

<a id="fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-2109"></a>
- **`converts_gdk_combo_to_hyprland_format`** ([L2109–L2125](../../../../src/hyprpilot/ui/settings.rs.html#2109)) — Automated test verifying: converts gdk combo to hyprland format. Exercises: [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-2042)

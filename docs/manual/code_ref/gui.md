# Code Reference: GTK4 / Libadwaita GUI & Web Portals

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/main.rs`](#file-src-main-rs) ([src](../../../../src/hyprpilot_bin/main.rs.html)) | 214 | 0 | 2 | 0 |
| [`src/ui/mod.rs`](#file-src-ui-mod-rs) ([src](../../../../src/hyprpilot/ui/mod.rs.html)) | 95 | 2 | 5 | 0 |
| [`src/ui/window.rs`](#file-src-ui-window-rs) ([src](../../../../src/hyprpilot/ui/window.rs.html)) | 2191 | 1 | 17 | 0 |
| [`src/ui/native_chat.rs`](#file-src-ui-native_chat-rs) ([src](../../../../src/hyprpilot/ui/native_chat.rs.html)) | 3622 | 4 | 83 | 5 |
| [`src/ui/markdown_gtk.rs`](#file-src-ui-markdown_gtk-rs) ([src](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)) | 1267 | 5 | 21 | 2 |
| [`src/ui/preview.rs`](#file-src-ui-preview-rs) ([src](../../../../src/hyprpilot/ui/preview.rs.html)) | 837 | 2 | 21 | 0 |
| [`src/ui/web_portal.rs`](#file-src-ui-web_portal-rs) ([src](../../../../src/hyprpilot/ui/web_portal.rs.html)) | 855 | 3 | 9 | 0 |
| [`src/ui/settings.rs`](#file-src-ui-settings-rs) ([src](../../../../src/hyprpilot/ui/settings.rs.html)) | 1836 | 3 | 12 | 1 |

<a id="file-src-main-rs"></a>

## File: `src/main.rs` (214 lines) — [View Full Source](../../../../src/hyprpilot_bin/main.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-main-rs-main-19"></a>

#### `main` — `private` ([L19–L121](../../../../src/hyprpilot_bin/main.rs.html#19))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `configure_windows_gtk_runtime`, `run_daemon`, `load_css`, `run_gui_self_test`.
- **Calls**: [`configure_windows_gtk_runtime`](#fn-src-main-rs-configure_windows_gtk_runtime-130), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-711), [`load_css`](#fn-src-ui-mod-rs-load_css-31), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145), [`send_ipc_command`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-send_ipc_command-258), [`restore_geometry_when_mapped`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-294), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-459), [`sync_hyprland_config`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-sync_hyprland_config-690), [`toggle_or_launch`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-toggle_or_launch-354), [`hide_window`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-hide_window-284), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-95)
- **Called by**: *entry point / closure / external*

<a id="fn-src-main-rs-configure_windows_gtk_runtime-130"></a>

#### `configure_windows_gtk_runtime` — `private` ([L130–L214](../../../../src/hyprpilot_bin/main.rs.html#130))

```rust,ignore
fn configure_windows_gtk_runtime()
```

- **What it does**: Configures bundled GTK4/GLib/GDK-Pixbuf environment paths on Windows before GTK initializes. Portable Windows builds ship `share/glib-2.0/schemas`, `lib/gdk-pixbuf-2.0`, and DLLs next to `hyprpilot.exe`. Without setting these variables explicitly, launching `hyprpilot.exe` from another working directory (or via PATH/Start Menu) causes GLib/GTK4 to abort looking for MSYS2 build-machine paths, or crash on incompatible WGL/Vulkan drivers.
- **Calls**: [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-309)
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
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-177)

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
- **Called by**: [`open_html_in_browser`](#fn-src-ui-mod-rs-open_html_in_browser-63), [`show_onboarding_dialog`](#fn-src-ui-window-rs-show_onboarding_dialog-1575), [`show_bug_report_dialog`](#fn-src-ui-window-rs-show_bug_report_dialog-1683), [`show_whats_new_dialog`](#fn-src-ui-window-rs-show_whats_new_dialog-2044), [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-1064), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-740), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-52), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-833)

<a id="fn-src-ui-mod-rs-open_html_in_browser-63"></a>

#### `open_html_in_browser` — `pub` ([L63–L84](../../../../src/hyprpilot/ui/mod.rs.html#63))

```rust,ignore
pub fn open_html_in_browser(html: &str, stem: &str)
```

- **What it does**: Writes an HTML document to a temporary `.html` file and opens it in the user's default browser.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`inline_web_preview`](#fn-src-ui-markdown_gtk-rs-inline_web_preview-1124)

<a id="fn-src-ui-mod-rs-copy_to_clipboard-86"></a>

#### `copy_to_clipboard` — `pub` ([L86–L95](../../../../src/hyprpilot/ui/mod.rs.html#86))

```rust,ignore
pub fn copy_to_clipboard(text: &str)
```

- **What it does**: Executes `copy to clipboard`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1827), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-339), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-52)

<a id="file-src-ui-window-rs"></a>

## File: `src/ui/window.rs` (2191 lines) — [View Full Source](../../../../src/hyprpilot/ui/window.rs.html)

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
- **Calls**: [`WebPortalPane::set_native_overlays_visible`](#fn-src-ui-web_portal-rs-webportalpane-set_native_overlays_visible-829), [`PreviewPane::set_native_overlays_visible`](#fn-src-ui-preview-rs-previewpane-set_native_overlays_visible-788)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-window-rs-overlayguard-pop-47"></a>

#### `OverlayGuard::pop` — `private` ([L47–L56](../../../../src/hyprpilot/ui/window.rs.html#47))

```rust,ignore
fn pop(&self)
```

- **What it does**: Executes `pop` on `OverlayGuard`; calls `WebPortalPane::set_native_overlays_visible`, `PreviewPane::set_native_overlays_visible`.
- **Calls**: [`WebPortalPane::set_native_overlays_visible`](#fn-src-ui-web_portal-rs-webportalpane-set_native_overlays_visible-829), [`PreviewPane::set_native_overlays_visible`](#fn-src-ui-preview-rs-previewpane-set_native_overlays_visible-788)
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
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-19)

<a id="fn-src-ui-window-rs-build_main_window_inner-102"></a>

#### `build_main_window_inner` — `private` ([L102–L1360](../../../../src/hyprpilot/ui/window.rs.html#102))

```rust,ignore
fn build_main_window_inner( app: &adw::Application, enable_ipc: bool, initial_preview: Option<&str>, ) -> adw::ApplicationWindow
```

- **What it does**: Constructs and wires `build main window inner`; calls `OverlayGuard::attach_popover`, `NativeChatPane::has_active_streams`, `OverlayGuard::attach_window`, `NativeChatPane::active_conversation_id`.
- **Calls**: [`OverlayGuard::attach_popover`](#fn-src-ui-window-rs-overlayguard-attach_popover-69), [`NativeChatPane::has_active_streams`](#fn-src-ui-native_chat-rs-nativechatpane-has_active_streams-1645), [`OverlayGuard::attach_window`](#fn-src-ui-window-rs-overlayguard-attach_window-58), [`NativeChatPane::active_conversation_id`](#fn-src-ui-native_chat-rs-nativechatpane-active_conversation_id-1922), [`NativeChatPane::show_status_banner`](#fn-src-ui-native_chat-rs-nativechatpane-show_status_banner-1933), [`NativeChatPane::select_conversation_by_id`](#fn-src-ui-native_chat-rs-nativechatpane-select_conversation_by_id-1926), [`NativeChatPane::current_status_text`](#fn-src-ui-native_chat-rs-nativechatpane-current_status_text-1650), [`PreviewPane::set_on_close`](#fn-src-ui-preview-rs-previewpane-set_on_close-328), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441), [`WebPortalPane::ensure_active_loaded`](#fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-504), [`NativeChatPane::set_on_preview`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-1342), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-563), [`NativeChatPane::set_on_title_change`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-1338), [`NativeChatPane::set_on_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_conversation_opened-1348), [`WebPortalPane::set_on_portal_change`](#fn-src-ui-web_portal-rs-webportalpane-set_on_portal_change-493), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-1372), [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-1359), [`NativeChatPane::set_sidebar_open`](#fn-src-ui-native_chat-rs-nativechatpane-set_sidebar_open-1610), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1597), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1954), [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-1364), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-517), [`NativeChatPane::set_on_open_settings`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_open_settings-1939), [`NativeChatPane::set_on_open_guide`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_open_guide-1943), [`NativeChatPane::open_provider_picker`](#fn-src-ui-native_chat-rs-nativechatpane-open_provider_picker-1619), [`NativeChatPane::open_model_picker`](#fn-src-ui-native_chat-rs-nativechatpane-open_model_picker-1625), [`NativeChatPane::focus_search`](#fn-src-ui-native_chat-rs-nativechatpane-focus_search-1601), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-2185), [`NativeChatPane::is_find_bar_visible`](#fn-src-ui-native_chat-rs-nativechatpane-is_find_bar_visible-1688), [`NativeChatPane::close_find_bar`](#fn-src-ui-native_chat-rs-nativechatpane-close_find_bar-1673), [`NativeChatPane::toggle_agent_mode`](#fn-src-ui-native_chat-rs-nativechatpane-toggle_agent_mode-1631), [`NativeChatPane::toggle_web_search`](#fn-src-ui-native_chat-rs-nativechatpane-toggle_web_search-1636), [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1864), [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1868), [`PreviewPane::prompt_open_file`](#fn-src-ui-preview-rs-previewpane-prompt_open_file-333), [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1827), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1816), [`NativeChatPane::is_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1641), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-2224), [`NativeChatPane::open_find_bar`](#fn-src-ui-native_chat-rs-nativechatpane-open_find_bar-1654), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2194), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-500), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-21), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-52), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-60), [`OverlayGuard::new`](#fn-src-ui-window-rs-overlayguard-new-30), [`stop_running_daemon_for_upgrade`](../daemon/index.html#fn-src-daemon-rs-stop_running_daemon_for_upgrade-2648), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-315), [`quit_app`](#fn-src-ui-window-rs-quit_app-1378), [`show_whats_new_dialog`](#fn-src-ui-window-rs-show_whats_new_dialog-2044), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`show_bug_report_dialog`](#fn-src-ui-window-rs-show_bug_report_dialog-1683), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1383), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-1362), [`toggle_fullscreen`](#fn-src-ui-window-rs-toggle_fullscreen-1453), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66), [`show_onboarding_dialog`](#fn-src-ui-window-rs-show_onboarding_dialog-1575), [`show_shortcuts_dialog`](#fn-src-ui-window-rs-show_shortcuts_dialog-1461)
- **Called by**: [`build_main_window`](#fn-src-ui-window-rs-build_main_window-91), [`build_main_window_with_preview`](#fn-src-ui-window-rs-build_main_window_with_preview-95), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145)

<a id="fn-src-ui-window-rs-hide_to_background-1362"></a>

#### `hide_to_background` — `private` ([L1362–L1376](../../../../src/hyprpilot/ui/window.rs.html#1362))

```rust,ignore
fn hide_to_background(win: &adw::ApplicationWindow, app: &adw::Application)
```

- **What it does**: Executes `hide to background`; calls `snapshot_and_save_geometry`.
- **Calls**: [`snapshot_and_save_geometry`](../storage_and_hyprland/index.html#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-267)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1383)

<a id="fn-src-ui-window-rs-quit_app-1378"></a>

#### `quit_app` — `private` ([L1378–L1381](../../../../src/hyprpilot/ui/window.rs.html#1378))

```rust,ignore
fn quit_app(app: &adw::Application)
```

- **What it does**: Executes `quit app`; calls `socket_path`.
- **Calls**: [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-315)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1383)

<a id="fn-src-ui-window-rs-start_ipc_server-1383"></a>

#### `start_ipc_server` — `private` ([L1383–L1451](../../../../src/hyprpilot/ui/window.rs.html#1383))

```rust,ignore
fn start_ipc_server( win: adw::ApplicationWindow, app: adw::Application, preview_pane: Rc<PreviewPane>, set_preview_open: Rc<dyn Fn(bool)>, )
```

- **What it does**: Executes `start ipc server`; calls `PreviewPane::open_file`, `socket_path`, `expand_user_path`, `hide_to_background`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-315), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`hide_to_background`](#fn-src-ui-window-rs-hide_to_background-1362), [`quit_app`](#fn-src-ui-window-rs-quit_app-1378)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-toggle_fullscreen-1453"></a>

#### `toggle_fullscreen` — `private` ([L1453–L1459](../../../../src/hyprpilot/ui/window.rs.html#1453))

```rust,ignore
fn toggle_fullscreen(win: &adw::ApplicationWindow)
```

- **What it does**: Toggles state for `toggle fullscreen`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-show_shortcuts_dialog-1461"></a>

#### `show_shortcuts_dialog` — `private` ([L1461–L1573](../../../../src/hyprpilot/ui/window.rs.html#1461))

```rust,ignore
fn show_shortcuts_dialog(parent: &adw::ApplicationWindow) -> adw::Window
```

- **What it does**: Executes `show shortcuts dialog`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145)

<a id="fn-src-ui-window-rs-show_onboarding_dialog-1575"></a>

#### `show_onboarding_dialog` — `private` ([L1575–L1681](../../../../src/hyprpilot/ui/window.rs.html#1575))

```rust,ignore
fn show_onboarding_dialog<F: Fn() + 'static>( parent: &adw::ApplicationWindow, open_settings: F, ) -> adw::Window
```

- **What it does**: Executes `show onboarding dialog`; calls `open_uri_external`, `config_path`, `copy_button`.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-333), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-show_bug_report_dialog-1683"></a>

#### `show_bug_report_dialog` — `private` ([L1683–L2042](../../../../src/hyprpilot/ui/window.rs.html#1683))

```rust,ignore
fn show_bug_report_dialog(parent: &adw::ApplicationWindow, recent_status: &str) -> adw::Window
```

- **What it does**: Executes `show bug report dialog`; calls `copy_button`, `open_uri_external`.
- **Calls**: [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-show_whats_new_dialog-2044"></a>

#### `show_whats_new_dialog` — `private` ([L2044–L2143](../../../../src/hyprpilot/ui/window.rs.html#2044))

```rust,ignore
fn show_whats_new_dialog( parent: &adw::ApplicationWindow, info: &crate::updater::UpdateInfo, on_install: Rc<dyn Fn()>, ) -> adw::Window
```

- **What it does**: Executes `show whats new dialog`; calls `render_markdown_widgets`, `open_uri_external`.
- **Calls**: [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-474), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-window-rs-run_gui_self_test-2145"></a>

#### `run_gui_self_test` — `pub` ([L2145–L2191](../../../../src/hyprpilot/ui/window.rs.html#2145))

```rust,ignore
pub fn run_gui_self_test(app: &adw::Application)
```

- **What it does**: Executes `run gui self test`; calls `PreviewPane::self_test_preview`, `NativeChatPane::self_test_render_and_reset`, `NativeChatPane::clear_input`, `NativeChatPane::sync_providers_from_config`.
- **Calls**: [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-804), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-3516), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1816), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1954), [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-517), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-500), [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-60), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`show_shortcuts_dialog`](#fn-src-ui-window-rs-show_shortcuts_dialog-1461), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-52), [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)
- **Called by**: [`src/main.rs::main`](#fn-src-main-rs-main-19)

<a id="file-src-ui-native_chat-rs"></a>

## File: `src/ui/native_chat.rs` (3622 lines) — [View Full Source](../../../../src/hyprpilot/ui/native_chat.rs.html)

### Data Structures, Enums & Constants

- **`const RECENT_ROW_PREFIX`** (`private`, [L23–L23](../../../../src/hyprpilot/ui/native_chat.rs.html#23))
  - *Purpose*: Widget-name prefix identifying a Recents row; the conversation id follows it.
- **`enum RecencyGroup`** (`private`, [L27–L33](../../../../src/hyprpilot/ui/native_chat.rs.html#27))
  - *Purpose*: Recency groups shown as section headers in the Recents sidebar, newest first.
  - *Variants*: `Today`, `Yesterday`, `Previous7Days`, `Previous30Days`, `Older`
- **`struct NativeChatPane`** (`pub`, [L96–L105](../../../../src/hyprpilot/ui/native_chat.rs.html#96))
  - *Fields*: `root: gtk4::Box`, `sidebar: gtk4::Box`, `state: Rc<RefCell<ChatState>>`, `config: Rc<RefCell<AppConfig>>`, `on_title_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`, `on_preview: Rc<RefCell<Option<PreviewCallback>>>`, `on_bg_activity: Rc<RefCell<Option<Rc<dyn Fn(usize)>>>>`, `on_conversation_opened: Rc<RefCell<Option<Rc<dyn Fn()>>>>`
- **`struct ChatState`** (`private`, [L107–L174](../../../../src/hyprpilot/ui/native_chat.rs.html#107))
  - *Fields*: `daemon: Option<DaemonHandle>`, `db_search: Option<HistoryDb>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `current_streaming: bool`, `pending_send: bool`, `pending_attachments: Vec<crate::attachments::Attachment>`, `attach_chips_box: gtk4::FlowBox`, `live_text: String`, `live_label: Option<gtk4::Label>`, `live_render_pending: bool`, `syncing: bool`, `w_badge: gtk4::Label`, `onboarding_card: gtk4::Box`, `on_open_settings: Option<Rc<dyn Fn()>>`, `on_open_guide: Option<Rc<dyn Fn()>>`, `sidebar_open: bool`, `welcome_recent_box: gtk4::Box`, `welcome_recent_flow: gtk4::FlowBox`, `history_list: gtk4::ListBox`, `row_titles: std::collections::HashMap<i64, String>`, `reconnecting: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-native_chat-rs-recencygroup-label-36"></a>

#### `RecencyGroup::label` — `private` ([L36–L44](../../../../src/hyprpilot/ui/native_chat.rs.html#36))

```rust,ignore
fn label(self) -> &'static str
```

- **What it does**: Executes `label` on `RecencyGroup`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181)

<a id="fn-src-ui-native_chat-rs-recency_group-49"></a>

#### `recency_group` — `private` ([L49–L61](../../../../src/hyprpilot/ui/native_chat.rs.html#49))

```rust,ignore
fn recency_group(updated_at: &str, today: chrono::NaiveDate) -> RecencyGroup
```

- **What it does**: Buckets an RFC 3339 timestamp by local calendar day relative to `today`. Unparseable or missing timestamps fall into `RecencyGroup::Older`.
- **Calls**: *none (leaf)*
- **Called by**: [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233), [`[test] recency_groups_follow_local_calendar_days`](#fn-src-ui-native_chat-rs-recency_groups_follow_local_calendar_days-3570), [`[test] missing_or_bad_timestamps_are_grouped_as_older`](#fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-3599)

<a id="fn-src-ui-native_chat-rs-short_timestamp-64"></a>

#### `short_timestamp` — `private` ([L64–L74](../../../../src/hyprpilot/ui/native_chat.rs.html#64))

```rust,ignore
fn short_timestamp(updated_at: &str, today: chrono::NaiveDate) -> Option<String>
```

- **What it does**: Short human label for a timestamp, used in row tooltips ("14:05", "Mon", "28 Nov").
- **Calls**: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233), [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2535), [`[test] missing_or_bad_timestamps_are_grouped_as_older`](#fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-3599), [`[test] short_timestamps_use_time_today_and_dates_later`](#fn-src-ui-native_chat-rs-short_timestamps_use_time_today_and_dates_later-3607)

<a id="fn-src-ui-native_chat-rs-greeting_for_hour-77"></a>

#### `greeting_for_hour` — `private` ([L77–L84](../../../../src/hyprpilot/ui/native_chat.rs.html#77))

```rust,ignore
fn greeting_for_hour(hour: u32) -> &'static str
```

- **What it does**: Time-of-day greeting shown on the new-chat page.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181)

<a id="fn-src-ui-native_chat-rs-thread_column_width-89"></a>

#### `thread_column_width` — `private` ([L89–L93](../../../../src/hyprpilot/ui/native_chat.rs.html#89))

```rust,ignore
fn thread_column_width(available: i32) -> i32
```

- **What it does**: Width of the conversation column for a chat viewport of `available` px: about 84% of the space, never narrower than a comfortable reading width and capped so lines stay readable on ultra-wide windows.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`[test] thread_column_scales_with_window_within_readable_bounds`](#fn-src-ui-native_chat-rs-thread_column_scales_with_window_within_readable_bounds-3590)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new-177"></a>

#### `NativeChatPane::new` — `pub` ([L177–L179](../../../../src/hyprpilot/ui/native_chat.rs.html#177))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>) -> Self
```

- **What it does**: Constructs a new instance `new` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181"></a>

#### `NativeChatPane::new_with_sync` — `pub` ([L181–L1225](../../../../src/hyprpilot/ui/native_chat.rs.html#181))

```rust,ignore
pub fn new_with_sync( config: Rc<RefCell<AppConfig>>, _runtime: Rc<Runtime>, enable_daemon: bool, ) -> Self
```

- **What it does**: Constructs a new instance `new with sync` on `NativeChatPane`; calls `AuthMode::requires_token`, `ProviderProfile::is_configured`, `RecencyGroup::label`, `HistoryDb::list_conversations`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`RecencyGroup::label`](#fn-src-ui-native_chat-rs-recencygroup-label-36), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-237), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2615), [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3482), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376), [`NativeChatPane::update_config_offline`](#fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-1329), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1954), [`NativeChatPane::attach_file_path`](#fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2720), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233), [`NativeChatPane::run_find_in_thread`](#fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1717), [`NativeChatPane::step_find_match`](#fn-src-ui-native_chat-rs-nativechatpane-step_find_match-1762), [`NativeChatPane::close_find_bar`](#fn-src-ui-native_chat-rs-nativechatpane-close_find_bar-1673), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1250), [`greeting_for_hour`](#fn-src-ui-native_chat-rs-greeting_for_hour-77), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`thread_column_width`](#fn-src-ui-native_chat-rs-thread_column_width-89), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145)

<a id="fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1227"></a>

#### `NativeChatPane::attach_daemon_receiver` — `private` ([L1227–L1245](../../../../src/hyprpilot/ui/native_chat.rs.html#1227))

```rust,ignore
fn attach_daemon_receiver( &self, mut rx: tokio::sync::mpsc::UnboundedReceiver<DaemonEvent>, )
```

- **What it does**: Executes `attach daemon receiver` on `NativeChatPane`; calls `NativeChatPane::handle_daemon_event`, `NativeChatPane::connect_daemon_in_background`.
- **Calls**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1250)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1250)

<a id="fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1250"></a>

#### `NativeChatPane::connect_daemon_in_background` — `private` ([L1250–L1325](../../../../src/hyprpilot/ui/native_chat.rs.html#1250))

```rust,ignore
fn connect_daemon_in_background(&self, initial: bool)
```

- **What it does**: Connects (or reconnects) to `hyprpilotd` on a worker thread with exponential backoff. `initial` is the first connection at startup: it tries immediately and shows a neutral "Connecting" status instead of the disconnect warning.
- **Calls**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1227), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-2494)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1227), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2615)

<a id="fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-1329"></a>

#### `NativeChatPane::update_config_offline` — `private` ([L1329–L1336](../../../../src/hyprpilot/ui/native_chat.rs.html#1329))

```rust,ignore
fn update_config_offline(&self, change: impl FnOnce(&mut AppConfig))
```

- **What it does**: Without a daemon the GUI writes `config.toml` itself: reload first so the change lands on the latest on-disk state rather than this window's possibly stale copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-459)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_title_change-1338"></a>

#### `NativeChatPane::set_on_title_change` — `pub` ([L1338–L1340](../../../../src/hyprpilot/ui/native_chat.rs.html#1338))

```rust,ignore
pub fn set_on_title_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on title change` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_preview-1342"></a>

#### `NativeChatPane::set_on_preview` — `pub` ([L1342–L1344](../../../../src/hyprpilot/ui/native_chat.rs.html#1342))

```rust,ignore
pub fn set_on_preview<F: Fn(PreviewKind, String, String) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on preview` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_conversation_opened-1348"></a>

#### `NativeChatPane::set_on_conversation_opened` — `pub` ([L1348–L1350](../../../../src/hyprpilot/ui/native_chat.rs.html#1348))

```rust,ignore
pub fn set_on_conversation_opened<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Called whenever the user opens a chat (from Recents or New chat), so the window can bring the Chat view to the front and close an overlaid sidebar.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-1352"></a>

#### `NativeChatPane::emit_conversation_opened` — `private` ([L1352–L1357](../../../../src/hyprpilot/ui/native_chat.rs.html#1352))

```rust,ignore
fn emit_conversation_opened(&self)
```

- **What it does**: Executes `emit conversation opened` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2194), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2615)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-1359"></a>

#### `NativeChatPane::set_on_bg_activity` — `pub` ([L1359–L1362](../../../../src/hyprpilot/ui/native_chat.rs.html#1359))

```rust,ignore
pub fn set_on_bg_activity<F: Fn(usize) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on bg activity` on `NativeChatPane`; calls `NativeChatPane::emit_bg_activity`.
- **Calls**: [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-1382)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-1364"></a>

#### `NativeChatPane::notify_config_reloaded` — `pub` ([L1364–L1366](../../../../src/hyprpilot/ui/native_chat.rs.html#1364))

```rust,ignore
pub fn notify_config_reloaded(&self)
```

- **What it does**: Executes `notify config reloaded` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-1368"></a>

#### `NativeChatPane::send_daemon_cmd` — `pub` ([L1368–L1370](../../../../src/hyprpilot/ui/native_chat.rs.html#1368))

```rust,ignore
pub fn send_daemon_cmd(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon cmd` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376)
- **Called by**: [`NativeChatPane::select_conversation_by_id`](#fn-src-ui-native_chat-rs-nativechatpane-select_conversation_by_id-1926)

<a id="fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-1372"></a>

#### `NativeChatPane::select_active_portal` — `pub` ([L1372–L1374](../../../../src/hyprpilot/ui/native_chat.rs.html#1372))

```rust,ignore
pub fn select_active_portal(&self, id: &str)
```

- **What it does**: Executes `select active portal` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376"></a>

#### `NativeChatPane::send_daemon` — `private` ([L1376–L1380](../../../../src/hyprpilot/ui/native_chat.rs.html#1376))

```rust,ignore
fn send_daemon(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send daemon` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`NativeChatPane::notify_config_reloaded`](#fn-src-ui-native_chat-rs-nativechatpane-notify_config_reloaded-1364), [`NativeChatPane::send_daemon_cmd`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-1368), [`NativeChatPane::select_active_portal`](#fn-src-ui-native_chat-rs-nativechatpane-select_active_portal-1372), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402), [`NativeChatPane::fetch_models_for_active`](#fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-2185), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2194), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-2224), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2615), [`NativeChatPane::rename_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-2663), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-2698), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2827), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2867)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-1382"></a>

#### `NativeChatPane::emit_bg_activity` — `private` ([L1382–L1393](../../../../src/hyprpilot/ui/native_chat.rs.html#1382))

```rust,ignore
fn emit_bg_activity(&self)
```

- **What it does**: Executes `emit bg activity` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::set_on_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-set_on_bg_activity-1359), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233)

<a id="fn-src-ui-native_chat-rs-nativechatpane-emit_title-1395"></a>

#### `NativeChatPane::emit_title` — `private` ([L1395–L1399](../../../../src/hyprpilot/ui/native_chat.rs.html#1395))

```rust,ignore
fn emit_title(&self, title: &str)
```

- **What it does**: Executes `emit title` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2194), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2615), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951)

<a id="fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402"></a>

#### `NativeChatPane::wire_signals` — `private` ([L1402–L1595](../../../../src/hyprpilot/ui/native_chat.rs.html#1402))

```rust,ignore
fn wire_signals( &self, new_chat_btn: gtk4::Button, search_entry: gtk4::SearchEntry, send_btn: gtk4::Button, stop_btn: gtk4::Button, composer: gtk4::TextView, placeholder_lbl: gtk4::Label, provider_dropdown: gtk4::DropDown, model_dropdown: gtk4::DropDown, chip_buttons: Vec<(gtk4::Button, &'static str)>, )
```

- **What it does**: Executes `wire signals` on `NativeChatPane`; calls `NativeChatPane::new_chat`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`, `NativeChatPane::update_config_offline`.
- **Calls**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2194), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233), [`NativeChatPane::update_config_offline`](#fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-1329), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2795), [`NativeChatPane::stop_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-2224), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2827), [`NativeChatPane::recall_prompt_history`](#fn-src-ui-native_chat-rs-nativechatpane-recall_prompt_history-1888), [`NativeChatPane::attach_file_path`](#fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2720), [`NativeChatPane::copy_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1827), [`NativeChatPane::clear_input`](#fn-src-ui-native_chat-rs-nativechatpane-clear_input-1816), [`NativeChatPane::is_streaming`](#fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1641)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`PreviewPane::new`](#fn-src-ui-preview-rs-previewpane-new-60)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_input-1597"></a>

#### `NativeChatPane::focus_input` — `pub` ([L1597–L1599](../../../../src/hyprpilot/ui/native_chat.rs.html#1597))

```rust,ignore
pub fn focus_input(&self)
```

- **What it does**: Executes `focus input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::close_find_bar`](#fn-src-ui-native_chat-rs-nativechatpane-close_find_bar-1673), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2194), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2615)

<a id="fn-src-ui-native_chat-rs-nativechatpane-focus_search-1601"></a>

#### `NativeChatPane::focus_search` — `pub` ([L1601–L1608](../../../../src/hyprpilot/ui/native_chat.rs.html#1601))

```rust,ignore
pub fn focus_search(&self)
```

- **What it does**: Executes `focus search` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_sidebar_open-1610"></a>

#### `NativeChatPane::set_sidebar_open` — `pub` ([L1610–L1617](../../../../src/hyprpilot/ui/native_chat.rs.html#1610))

```rust,ignore
pub fn set_sidebar_open(&self, open: bool)
```

- **What it does**: Executes `set sidebar open` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-open_provider_picker-1619"></a>

#### `NativeChatPane::open_provider_picker` — `pub` ([L1619–L1623](../../../../src/hyprpilot/ui/native_chat.rs.html#1619))

```rust,ignore
pub fn open_provider_picker(&self)
```

- **What it does**: Opens modal/resource for `open provider picker` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-open_model_picker-1625"></a>

#### `NativeChatPane::open_model_picker` — `pub` ([L1625–L1629](../../../../src/hyprpilot/ui/native_chat.rs.html#1625))

```rust,ignore
pub fn open_model_picker(&self)
```

- **What it does**: Opens modal/resource for `open model picker` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-3267)

<a id="fn-src-ui-native_chat-rs-nativechatpane-toggle_agent_mode-1631"></a>

#### `NativeChatPane::toggle_agent_mode` — `pub` ([L1631–L1634](../../../../src/hyprpilot/ui/native_chat.rs.html#1631))

```rust,ignore
pub fn toggle_agent_mode(&self)
```

- **What it does**: Toggles state for `toggle agent mode` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-toggle_web_search-1636"></a>

#### `NativeChatPane::toggle_web_search` — `pub` ([L1636–L1639](../../../../src/hyprpilot/ui/native_chat.rs.html#1636))

```rust,ignore
pub fn toggle_web_search(&self)
```

- **What it does**: Toggles state for `toggle web search` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-is_streaming-1641"></a>

#### `NativeChatPane::is_streaming` — `pub` ([L1641–L1643](../../../../src/hyprpilot/ui/native_chat.rs.html#1641))

```rust,ignore
pub fn is_streaming(&self) -> bool
```

- **What it does**: Executes `is streaming` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402)

<a id="fn-src-ui-native_chat-rs-nativechatpane-has_active_streams-1645"></a>

#### `NativeChatPane::has_active_streams` — `pub` ([L1645–L1648](../../../../src/hyprpilot/ui/native_chat.rs.html#1645))

```rust,ignore
pub fn has_active_streams(&self) -> bool
```

- **What it does**: Executes `has active streams` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-current_status_text-1650"></a>

#### `NativeChatPane::current_status_text` — `pub` ([L1650–L1652](../../../../src/hyprpilot/ui/native_chat.rs.html#1650))

```rust,ignore
pub fn current_status_text(&self) -> String
```

- **What it does**: Executes `current status text` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-open_find_bar-1654"></a>

#### `NativeChatPane::open_find_bar` — `pub` ([L1654–L1671](../../../../src/hyprpilot/ui/native_chat.rs.html#1654))

```rust,ignore
pub fn open_find_bar(&self)
```

- **What it does**: Opens modal/resource for `open find bar` on `NativeChatPane`; calls `NativeChatPane::run_find_in_thread`.
- **Calls**: [`NativeChatPane::run_find_in_thread`](#fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1717)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-close_find_bar-1673"></a>

#### `NativeChatPane::close_find_bar` — `pub` ([L1673–L1686](../../../../src/hyprpilot/ui/native_chat.rs.html#1673))

```rust,ignore
pub fn close_find_bar(&self)
```

- **What it does**: Executes `close find bar` on `NativeChatPane`; calls `NativeChatPane::focus_input`.
- **Calls**: [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1597)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181)

<a id="fn-src-ui-native_chat-rs-nativechatpane-is_find_bar_visible-1688"></a>

#### `NativeChatPane::is_find_bar_visible` — `pub` ([L1688–L1690](../../../../src/hyprpilot/ui/native_chat.rs.html#1688))

```rust,ignore
pub fn is_find_bar_visible(&self) -> bool
```

- **What it does**: Executes `is find bar visible` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951)

<a id="fn-src-ui-native_chat-rs-nativechatpane-collect_widget_text-1692"></a>

#### `NativeChatPane::collect_widget_text` — `private` ([L1692–L1715](../../../../src/hyprpilot/ui/native_chat.rs.html#1692))

```rust,ignore
fn collect_widget_text(root: &gtk4::Widget, out: &mut String)
```

- **What it does**: Executes `collect widget text` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1717"></a>

#### `NativeChatPane::run_find_in_thread` — `private` ([L1717–L1760](../../../../src/hyprpilot/ui/native_chat.rs.html#1717))

```rust,ignore
fn run_find_in_thread(&self)
```

- **What it does**: Executes `run find in thread` on `NativeChatPane`; calls `NativeChatPane::highlight_and_scroll_find_match`.
- **Calls**: [`NativeChatPane::highlight_and_scroll_find_match`](#fn-src-ui-native_chat-rs-nativechatpane-highlight_and_scroll_find_match-1783)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`NativeChatPane::open_find_bar`](#fn-src-ui-native_chat-rs-nativechatpane-open_find_bar-1654), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951)

<a id="fn-src-ui-native_chat-rs-nativechatpane-step_find_match-1762"></a>

#### `NativeChatPane::step_find_match` — `private` ([L1762–L1781](../../../../src/hyprpilot/ui/native_chat.rs.html#1762))

```rust,ignore
fn step_find_match(&self, delta: isize)
```

- **What it does**: Executes `step find match` on `NativeChatPane`; calls `NativeChatPane::highlight_and_scroll_find_match`.
- **Calls**: [`NativeChatPane::highlight_and_scroll_find_match`](#fn-src-ui-native_chat-rs-nativechatpane-highlight_and_scroll_find_match-1783)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181)

<a id="fn-src-ui-native_chat-rs-nativechatpane-highlight_and_scroll_find_match-1783"></a>

#### `NativeChatPane::highlight_and_scroll_find_match` — `private` ([L1783–L1814](../../../../src/hyprpilot/ui/native_chat.rs.html#1783))

```rust,ignore
fn highlight_and_scroll_find_match(&self)
```

- **What it does**: Executes `highlight and scroll find match` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::run_find_in_thread`](#fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1717), [`NativeChatPane::step_find_match`](#fn-src-ui-native_chat-rs-nativechatpane-step_find_match-1762)

<a id="fn-src-ui-native_chat-rs-nativechatpane-clear_input-1816"></a>

#### `NativeChatPane::clear_input` — `pub` ([L1816–L1825](../../../../src/hyprpilot/ui/native_chat.rs.html#1816))

```rust,ignore
pub fn clear_input(&self)
```

- **What it does**: Executes `clear input` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402)

<a id="fn-src-ui-native_chat-rs-nativechatpane-copy_last_reply-1827"></a>

#### `NativeChatPane::copy_last_reply` — `pub` ([L1827–L1862](../../../../src/hyprpilot/ui/native_chat.rs.html#1827))

```rust,ignore
pub fn copy_last_reply(&self)
```

- **What it does**: Executes `copy last reply` on `NativeChatPane`; calls `copy_to_clipboard`.
- **Calls**: [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1864"></a>

#### `NativeChatPane::regenerate_last_reply` — `pub` ([L1864–L1866](../../../../src/hyprpilot/ui/native_chat.rs.html#1864))

```rust,ignore
pub fn regenerate_last_reply(&self)
```

- **What it does**: Executes `regenerate last reply` on `NativeChatPane`; calls `NativeChatPane::regenerate_last`.
- **Calls**: [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2867)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-3267)

<a id="fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1868"></a>

#### `NativeChatPane::edit_last_prompt` — `pub` ([L1868–L1886](../../../../src/hyprpilot/ui/native_chat.rs.html#1868))

```rust,ignore
pub fn edit_last_prompt(&self)
```

- **What it does**: Executes `edit last prompt` on `NativeChatPane`; calls `NativeChatPane::set_branch_target`, `NativeChatPane::load_into_composer`.
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3482), [`NativeChatPane::load_into_composer`](#fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-3488)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-recall_prompt_history-1888"></a>

#### `NativeChatPane::recall_prompt_history` — `private` ([L1888–L1920](../../../../src/hyprpilot/ui/native_chat.rs.html#1888))

```rust,ignore
fn recall_prompt_history(&self, delta: isize) -> bool
```

- **What it does**: Executes `recall prompt history` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402)

<a id="fn-src-ui-native_chat-rs-nativechatpane-active_conversation_id-1922"></a>

#### `NativeChatPane::active_conversation_id` — `pub` ([L1922–L1924](../../../../src/hyprpilot/ui/native_chat.rs.html#1922))

```rust,ignore
pub fn active_conversation_id(&self) -> Option<i64>
```

- **What it does**: Executes `active conversation id` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-select_conversation_by_id-1926"></a>

#### `NativeChatPane::select_conversation_by_id` — `pub` ([L1926–L1931](../../../../src/hyprpilot/ui/native_chat.rs.html#1926))

```rust,ignore
pub fn select_conversation_by_id(&self, cid: i64)
```

- **What it does**: Executes `select conversation by id` on `NativeChatPane`; calls `NativeChatPane::send_daemon_cmd`.
- **Calls**: [`NativeChatPane::send_daemon_cmd`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon_cmd-1368)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-show_status_banner-1933"></a>

#### `NativeChatPane::show_status_banner` — `pub` ([L1933–L1937](../../../../src/hyprpilot/ui/native_chat.rs.html#1933))

```rust,ignore
pub fn show_status_banner(&self, text: &str)
```

- **What it does**: Executes `show status banner` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_open_settings-1939"></a>

#### `NativeChatPane::set_on_open_settings` — `pub` ([L1939–L1941](../../../../src/hyprpilot/ui/native_chat.rs.html#1939))

```rust,ignore
pub fn set_on_open_settings<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on open settings` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_on_open_guide-1943"></a>

#### `NativeChatPane::set_on_open_guide` — `pub` ([L1943–L1945](../../../../src/hyprpilot/ui/native_chat.rs.html#1943))

```rust,ignore
pub fn set_on_open_guide<F: Fn() + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on open guide` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-1947"></a>

#### `NativeChatPane::refresh_onboarding_cta` — `pub` ([L1947–L1952](../../../../src/hyprpilot/ui/native_chat.rs.html#1947))

```rust,ignore
pub fn refresh_onboarding_cta(&self)
```

- **What it does**: Rebuilds/refreshes `refresh onboarding cta` on `NativeChatPane`; calls `AuthMode::requires_token`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1954), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2037)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1954"></a>

#### `NativeChatPane::sync_providers_from_config` — `pub` ([L1954–L1993](../../../../src/hyprpilot/ui/native_chat.rs.html#1954))

```rust,ignore
pub fn sync_providers_from_config(&self)
```

- **What it does**: Synchronizes state for `sync providers from config` on `NativeChatPane`; calls `NativeChatPane::refresh_onboarding_cta`, `NativeChatPane::sync_models_from_active_provider`.
- **Calls**: [`NativeChatPane::refresh_onboarding_cta`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-1947), [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-1995)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145), [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-3516)

<a id="fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-1995"></a>

#### `NativeChatPane::sync_models_from_active_provider` — `private` ([L1995–L2011](../../../../src/hyprpilot/ui/native_chat.rs.html#1995))

```rust,ignore
fn sync_models_from_active_provider(&self)
```

- **What it does**: Synchronizes state for `sync models from active provider` on `NativeChatPane`; calls `AppConfig::active_provider`, `NativeChatPane::apply_model_list`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-2013)
- **Called by**: [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1954)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-2013"></a>

#### `NativeChatPane::apply_model_list` — `private` ([L2013–L2035](../../../../src/hyprpilot/ui/native_chat.rs.html#2013))

```rust,ignore
fn apply_model_list(&self, models: Vec<String>, active_model: &str)
```

- **What it does**: Executes `apply model list` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::sync_models_from_active_provider`](#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-1995), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2037)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2037"></a>

#### `NativeChatPane::apply_global_state` — `private` ([L2037–L2183](../../../../src/hyprpilot/ui/native_chat.rs.html#2037))

```rust,ignore
fn apply_global_state(&self, gs: GlobalState)
```

- **What it does**: Executes `apply global state` on `NativeChatPane`; calls `NativeChatPane::refresh_onboarding_cta`, `AppConfig::active_provider`, `ProviderProfile::is_configured`, `NativeChatPane::apply_model_list`.
- **Calls**: [`NativeChatPane::refresh_onboarding_cta`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-1947), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`NativeChatPane::apply_model_list`](#fn-src-ui-native_chat-rs-nativechatpane-apply_model_list-2013), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233), [`settings_dialog_open`](#fn-src-ui-settings-rs-settings_dialog_open-38), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-459)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951)

<a id="fn-src-ui-native_chat-rs-nativechatpane-fetch_models_for_active-2185"></a>

#### `NativeChatPane::fetch_models_for_active` — `pub` ([L2185–L2192](../../../../src/hyprpilot/ui/native_chat.rs.html#2185))

```rust,ignore
pub fn fetch_models_for_active(&self)
```

- **What it does**: Asynchronously fetches `fetch models for active` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-native_chat-rs-nativechatpane-new_chat-2194"></a>

#### `NativeChatPane::new_chat` — `pub` ([L2194–L2222](../../../../src/hyprpilot/ui/native_chat.rs.html#2194))

```rust,ignore
pub fn new_chat(&self)
```

- **What it does**: Constructs a new instance `new chat` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::emit_conversation_opened`, `NativeChatPane::send_daemon`, `NativeChatPane::refresh_history`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1395), [`NativeChatPane::emit_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-1352), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1597), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-3550)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-3516)

<a id="fn-src-ui-native_chat-rs-nativechatpane-stop_streaming-2224"></a>

#### `NativeChatPane::stop_streaming` — `pub` ([L2224–L2231](../../../../src/hyprpilot/ui/native_chat.rs.html#2224))

```rust,ignore
pub fn stop_streaming(&self)
```

- **What it does**: Executes `stop streaming` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233"></a>

#### `NativeChatPane::refresh_history` — `private` ([L2233–L2533](../../../../src/hyprpilot/ui/native_chat.rs.html#2233))

```rust,ignore
fn refresh_history(&self)
```

- **What it does**: Rebuilds/refreshes `refresh history` on `NativeChatPane`; calls `NativeChatPane::refresh_welcome_recents`, `HistoryDb::list_conversations_paged`, `NativeChatPane::emit_bg_activity`, `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2535), [`HistoryDb::list_conversations_paged`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations_paged-244), [`NativeChatPane::emit_bg_activity`](#fn-src-ui-native_chat-rs-nativechatpane-emit_bg_activity-1382), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376), [`NativeChatPane::rename_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-2663), [`NativeChatPane::delete_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-2698), [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402), [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2037), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2194), [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2615), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2535"></a>

#### `NativeChatPane::refresh_welcome_recents` — `private` ([L2535–L2613](../../../../src/hyprpilot/ui/native_chat.rs.html#2535))

```rust,ignore
fn refresh_welcome_recents( &self, container: &gtk4::Box, flow: &gtk4::FlowBox, history: &[WireConversation], active_streams: &[ActiveStreamSummary], today: chrono::NaiveDate, )
```

- **What it does**: Rebuilds/refreshes `refresh welcome recents` on `NativeChatPane`; calls `NativeChatPane::load_conversation`, `short_timestamp`.
- **Calls**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2615), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2615"></a>

#### `NativeChatPane::load_conversation` — `private` ([L2615–L2640](../../../../src/hyprpilot/ui/native_chat.rs.html#2615))

```rust,ignore
fn load_conversation(&self, id: i64, title: &str)
```

- **What it does**: Loads persisted data for `load conversation` on `NativeChatPane`; calls `NativeChatPane::emit_title`, `NativeChatPane::emit_conversation_opened`, `NativeChatPane::send_daemon`, `NativeChatPane::conversation_view_from_local_db`.
- **Calls**: [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1395), [`NativeChatPane::emit_conversation_opened`](#fn-src-ui-native_chat-rs-nativechatpane-emit_conversation_opened-1352), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376), [`NativeChatPane::conversation_view_from_local_db`](#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2643), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883), [`NativeChatPane::connect_daemon_in_background`](#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1250), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233), [`NativeChatPane::focus_input`](#fn-src-ui-native_chat-rs-nativechatpane-focus_input-1597)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`NativeChatPane::refresh_welcome_recents`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_welcome_recents-2535)

<a id="fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2643"></a>

#### `NativeChatPane::conversation_view_from_local_db` — `private` ([L2643–L2661](../../../../src/hyprpilot/ui/native_chat.rs.html#2643))

```rust,ignore
fn conversation_view_from_local_db(&self, id: i64, title: &str) -> Option<ConversationView>
```

- **What it does**: Builds a read-only conversation view from the local history database.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-288), [`wire_messages_from_db`](../daemon/index.html#fn-src-daemon-rs-wire_messages_from_db-77)
- **Called by**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2615)

<a id="fn-src-ui-native_chat-rs-nativechatpane-rename_conversation-2663"></a>

#### `NativeChatPane::rename_conversation` — `private` ([L2663–L2696](../../../../src/hyprpilot/ui/native_chat.rs.html#2663))

```rust,ignore
fn rename_conversation(&self, id: i64, current_title: &str)
```

- **What it does**: Executes `rename conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233)

<a id="fn-src-ui-native_chat-rs-nativechatpane-delete_conversation-2698"></a>

#### `NativeChatPane::delete_conversation` — `private` ([L2698–L2718](../../../../src/hyprpilot/ui/native_chat.rs.html#2698))

```rust,ignore
fn delete_conversation(&self, id: i64, title: &str)
```

- **What it does**: Deletes persisted record for `delete conversation` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376)
- **Called by**: [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233)

<a id="fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2720"></a>

#### `NativeChatPane::attach_file_path` — `pub` ([L2720–L2736](../../../../src/hyprpilot/ui/native_chat.rs.html#2720))

```rust,ignore
pub fn attach_file_path(&self, path: &std::path::Path)
```

- **What it does**: Executes `attach file path` on `NativeChatPane`; calls `NativeChatPane::refresh_attachment_chips`.
- **Calls**: [`NativeChatPane::refresh_attachment_chips`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_attachment_chips-2738)
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402)

<a id="fn-src-ui-native_chat-rs-nativechatpane-refresh_attachment_chips-2738"></a>

#### `NativeChatPane::refresh_attachment_chips` — `private` ([L2738–L2793](../../../../src/hyprpilot/ui/native_chat.rs.html#2738))

```rust,ignore
fn refresh_attachment_chips(&self)
```

- **What it does**: Rebuilds/refreshes `refresh attachment chips` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::attach_file_path`](#fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2720), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2795), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2795"></a>

#### `NativeChatPane::send_current_prompt` — `private` ([L2795–L2825](../../../../src/hyprpilot/ui/native_chat.rs.html#2795))

```rust,ignore
fn send_current_prompt(&self)
```

- **What it does**: Serializes and transmits `send current prompt` on `NativeChatPane`; calls `NativeChatPane::refresh_attachment_chips`, `NativeChatPane::send_prompt_text`.
- **Calls**: [`NativeChatPane::refresh_attachment_chips`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_attachment_chips-2738), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2827)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402)

<a id="fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2827"></a>

#### `NativeChatPane::send_prompt_text` — `private` ([L2827–L2865](../../../../src/hyprpilot/ui/native_chat.rs.html#2827))

```rust,ignore
fn send_prompt_text(&self, text: &str)
```

- **What it does**: Serializes and transmits `send prompt text` on `NativeChatPane`; calls `NativeChatPane::set_branch_target`, `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3482), [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376)
- **Called by**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402), [`NativeChatPane::send_current_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-send_current_prompt-2795)

<a id="fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2867"></a>

#### `NativeChatPane::regenerate_last` — `private` ([L2867–L2880](../../../../src/hyprpilot/ui/native_chat.rs.html#2867))

```rust,ignore
fn regenerate_last(&self)
```

- **What it does**: Executes `regenerate last` on `NativeChatPane`; calls `NativeChatPane::send_daemon`.
- **Calls**: [`NativeChatPane::send_daemon`](#fn-src-ui-native_chat-rs-nativechatpane-send_daemon-1376)
- **Called by**: [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1864), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346)

<a id="fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883"></a>

#### `NativeChatPane::apply_conversation_view` — `private` ([L2883–L2949](../../../../src/hyprpilot/ui/native_chat.rs.html#2883))

```rust,ignore
fn apply_conversation_view(&self, cv: ConversationView)
```

- **What it does**: Replaces the visible thread with `cv` (daemon sync or local-DB fallback).
- **Calls**: [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3482), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1395), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-3184), [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-3234), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233), [`NativeChatPane::is_find_bar_visible`](#fn-src-ui-native_chat-rs-nativechatpane-is_find_bar_visible-1688), [`NativeChatPane::run_find_in_thread`](#fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1717), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-3496), [`clear_box`](#fn-src-ui-native_chat-rs-clear_box-3550)
- **Called by**: [`NativeChatPane::load_conversation`](#fn-src-ui-native_chat-rs-nativechatpane-load_conversation-2615), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951)

<a id="fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951"></a>

#### `NativeChatPane::handle_daemon_event` — `private` ([L2951–L3159](../../../../src/hyprpilot/ui/native_chat.rs.html#2951))

```rust,ignore
fn handle_daemon_event(&self, ev: DaemonEvent)
```

- **What it does**: Dispatches and processes `handle daemon event` on `NativeChatPane`; calls `NativeChatPane::apply_global_state`, `NativeChatPane::apply_conversation_view`, `NativeChatPane::refresh_history`, `NativeChatPane::emit_title`.
- **Calls**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2037), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883), [`NativeChatPane::refresh_history`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2233), [`NativeChatPane::emit_title`](#fn-src-ui-native_chat-rs-nativechatpane-emit_title-1395), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346), [`NativeChatPane::append_streaming_placeholder`](#fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-3184), [`NativeChatPane::scroll_to_bottom`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-3496), [`NativeChatPane::schedule_live_render`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-3218), [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-3267), [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-3504), [`NativeChatPane::is_find_bar_visible`](#fn-src-ui-native_chat-rs-nativechatpane-is_find_bar_visible-1688), [`NativeChatPane::run_find_in_thread`](#fn-src-ui-native_chat-rs-nativechatpane-run_find_in_thread-1717)
- **Called by**: [`NativeChatPane::attach_daemon_receiver`](#fn-src-ui-native_chat-rs-nativechatpane-attach_daemon_receiver-1227)

<a id="fn-src-ui-native_chat-rs-nativechatpane-assistant_header-3162"></a>

#### `NativeChatPane::assistant_header` — `private` ([L3162–L3182](../../../../src/hyprpilot/ui/native_chat.rs.html#3162))

```rust,ignore
fn assistant_header(model: Option<&str>) -> gtk4::Box
```

- **What it does**: Avatar + name + model chip row shown above every assistant reply.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_streaming_placeholder-3184"></a>

#### `NativeChatPane::append_streaming_placeholder` — `private` ([L3184–L3215](../../../../src/hyprpilot/ui/native_chat.rs.html#3184))

```rust,ignore
fn append_streaming_placeholder(&self, _provider_name: &str, model: &str) -> gtk4::Label
```

- **What it does**: Appends rendered widget/element for `append streaming placeholder` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951)

<a id="fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-3218"></a>

#### `NativeChatPane::schedule_live_render` — `private` ([L3218–L3232](../../../../src/hyprpilot/ui/native_chat.rs.html#3218))

```rust,ignore
fn schedule_live_render(&self)
```

- **What it does**: Schedules a throttled live Markdown render of the streaming reply.
- **Calls**: [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-3234)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951)

<a id="fn-src-ui-native_chat-rs-nativechatpane-render_live_now-3234"></a>

#### `NativeChatPane::render_live_now` — `private` ([L3234–L3265](../../../../src/hyprpilot/ui/native_chat.rs.html#3234))

```rust,ignore
fn render_live_now(&self)
```

- **What it does**: Renders `render live now` on `NativeChatPane`; calls `NativeChatPane::scroll_to_bottom_if_following`, `render_markdown_widgets_with_preview`.
- **Calls**: [`NativeChatPane::scroll_to_bottom_if_following`](#fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-3504), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883), [`NativeChatPane::schedule_live_render`](#fn-src-ui-native_chat-rs-nativechatpane-schedule_live_render-3218)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-3267"></a>

#### `NativeChatPane::append_error_bubble` — `private` ([L3267–L3344](../../../../src/hyprpilot/ui/native_chat.rs.html#3267))

```rust,ignore
fn append_error_bubble(&self, msg: &str)
```

- **What it does**: Appends rendered widget/element for `append error bubble` on `NativeChatPane`; calls `NativeChatPane::open_model_picker`, `NativeChatPane::regenerate_last_reply`, `classify_friendly_error`.
- **Calls**: [`NativeChatPane::open_model_picker`](#fn-src-ui-native_chat-rs-nativechatpane-open_model_picker-1625), [`NativeChatPane::regenerate_last_reply`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last_reply-1864), [`classify_friendly_error`](../ai_and_preview/index.html#fn-src-ai-mod-rs-classify_friendly_error-195)
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346)

<a id="fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346"></a>

#### `NativeChatPane::append_rendered_message` — `private` ([L3346–L3455](../../../../src/hyprpilot/ui/native_chat.rs.html#3346))

```rust,ignore
fn append_rendered_message( &self, role: &str, content: &str, model_badge: Option<&str>, stats: Option<&ResponseStats>, is_latest_reply: bool, msg_index: Option<usize>, )
```

- **What it does**: Appends rendered widget/element for `append rendered message` on `NativeChatPane`; calls `NativeChatPane::append_error_bubble`, `NativeChatPane::set_branch_target`, `NativeChatPane::refresh_attachment_chips`, `NativeChatPane::load_into_composer`.
- **Calls**: [`NativeChatPane::append_error_bubble`](#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-3267), [`NativeChatPane::set_branch_target`](#fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3482), [`NativeChatPane::refresh_attachment_chips`](#fn-src-ui-native_chat-rs-nativechatpane-refresh_attachment_chips-2738), [`NativeChatPane::load_into_composer`](#fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-3488), [`NativeChatPane::demote_previous_latest_reply`](#fn-src-ui-native_chat-rs-nativechatpane-demote_previous_latest_reply-3458), [`NativeChatPane::regenerate_last`](#fn-src-ui-native_chat-rs-nativechatpane-regenerate_last-2867), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-604), [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951), [`NativeChatPane::self_test_render_and_reset`](#fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-3516)

<a id="fn-src-ui-native_chat-rs-nativechatpane-demote_previous_latest_reply-3458"></a>

#### `NativeChatPane::demote_previous_latest_reply` — `private` ([L3458–L3478](../../../../src/hyprpilot/ui/native_chat.rs.html#3458))

```rust,ignore
fn demote_previous_latest_reply(&self)
```

- **What it does**: Only the newest reply keeps its Regenerate button and always-visible action bar.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346)

<a id="fn-src-ui-native_chat-rs-nativechatpane-set_branch_target-3482"></a>

#### `NativeChatPane::set_branch_target` — `private` ([L3482–L3486](../../../../src/hyprpilot/ui/native_chat.rs.html#3482))

```rust,ignore
fn set_branch_target(&self, target: Option<(i64, usize)>)
```

- **What it does**: Puts an earlier prompt back into the composer so it can be edited and re-sent. Arms (or clears) "edit earlier message" mode and its banner above the composer.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-181), [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1868), [`NativeChatPane::send_prompt_text`](#fn-src-ui-native_chat-rs-nativechatpane-send_prompt_text-2827), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346)

<a id="fn-src-ui-native_chat-rs-nativechatpane-load_into_composer-3488"></a>

#### `NativeChatPane::load_into_composer` — `private` ([L3488–L3494](../../../../src/hyprpilot/ui/native_chat.rs.html#3488))

```rust,ignore
fn load_into_composer(&self, text: &str)
```

- **What it does**: Loads persisted data for `load into composer` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::edit_last_prompt`](#fn-src-ui-native_chat-rs-nativechatpane-edit_last_prompt-1868), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom-3496"></a>

#### `NativeChatPane::scroll_to_bottom` — `pub` ([L3496–L3502](../../../../src/hyprpilot/ui/native_chat.rs.html#3496))

```rust,ignore
pub fn scroll_to_bottom(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883), [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951)

<a id="fn-src-ui-native_chat-rs-nativechatpane-scroll_to_bottom_if_following-3504"></a>

#### `NativeChatPane::scroll_to_bottom_if_following` — `pub` ([L3504–L3514](../../../../src/hyprpilot/ui/native_chat.rs.html#3504))

```rust,ignore
pub fn scroll_to_bottom_if_following(&self)
```

- **What it does**: Updates scroll offset for `scroll to bottom if following` on `NativeChatPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::handle_daemon_event`](#fn-src-ui-native_chat-rs-nativechatpane-handle_daemon_event-2951), [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-3234)

<a id="fn-src-ui-native_chat-rs-nativechatpane-self_test_render_and_reset-3516"></a>

#### `NativeChatPane::self_test_render_and_reset` — `pub` ([L3516–L3547](../../../../src/hyprpilot/ui/native_chat.rs.html#3516))

```rust,ignore
pub fn self_test_render_and_reset(&self)
```

- **What it does**: Executes `self test render and reset` on `NativeChatPane`; calls `NativeChatPane::append_rendered_message`, `NativeChatPane::sync_providers_from_config`, `NativeChatPane::new_chat`.
- **Calls**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346), [`NativeChatPane::sync_providers_from_config`](#fn-src-ui-native_chat-rs-nativechatpane-sync_providers_from_config-1954), [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2194)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145)

<a id="fn-src-ui-native_chat-rs-clear_box-3550"></a>

#### `clear_box` — `private` ([L3550–L3554](../../../../src/hyprpilot/ui/native_chat.rs.html#3550))

```rust,ignore
fn clear_box(container: &gtk4::Box)
```

- **What it does**: Executes `clear box`.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_chat`](#fn-src-ui-native_chat-rs-nativechatpane-new_chat-2194), [`NativeChatPane::apply_conversation_view`](#fn-src-ui-native_chat-rs-nativechatpane-apply_conversation_view-2883)

### Unit / Integration Tests

<a id="fn-src-ui-native_chat-rs-rfc3339_local-3561"></a>
- **`rfc3339_local`** ([L3561–L3567](../../../../src/hyprpilot/ui/native_chat.rs.html#3561)) — Automated test verifying: rfc3339 local. Exercises: *self-contained*
<a id="fn-src-ui-native_chat-rs-recency_groups_follow_local_calendar_days-3570"></a>
- **`recency_groups_follow_local_calendar_days`** ([L3570–L3587](../../../../src/hyprpilot/ui/native_chat.rs.html#3570)) — Automated test verifying: recency groups follow local calendar days. Exercises: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49)
<a id="fn-src-ui-native_chat-rs-thread_column_scales_with_window_within_readable_bounds-3590"></a>
- **`thread_column_scales_with_window_within_readable_bounds`** ([L3590–L3596](../../../../src/hyprpilot/ui/native_chat.rs.html#3590)) — Automated test verifying: thread column scales with window within readable bounds. Exercises: [`thread_column_width`](#fn-src-ui-native_chat-rs-thread_column_width-89)
<a id="fn-src-ui-native_chat-rs-missing_or_bad_timestamps_are_grouped_as_older-3599"></a>
- **`missing_or_bad_timestamps_are_grouped_as_older`** ([L3599–L3604](../../../../src/hyprpilot/ui/native_chat.rs.html#3599)) — Automated test verifying: missing or bad timestamps are grouped as older. Exercises: [`recency_group`](#fn-src-ui-native_chat-rs-recency_group-49), [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)
<a id="fn-src-ui-native_chat-rs-short_timestamps_use_time_today_and_dates_later-3607"></a>
- **`short_timestamps_use_time_today_and_dates_later`** ([L3607–L3621](../../../../src/hyprpilot/ui/native_chat.rs.html#3607)) — Automated test verifying: short timestamps use time today and dates later. Exercises: [`short_timestamp`](#fn-src-ui-native_chat-rs-short_timestamp-64)

<a id="file-src-ui-markdown_gtk-rs"></a>

## File: `src/ui/markdown_gtk.rs` (1267 lines) — [View Full Source](../../../../src/hyprpilot/ui/markdown_gtk.rs.html)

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
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485), [`[test] parses_headings_lists_code_quotes_tables_and_escapes_xml`](#fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-1223), [`[test] coalesces_claude_style_tool_cards`](#fn-src-ui-markdown_gtk-rs-coalesces_claude_style_tool_cards-1236), [`[test] chat_history_regenerate_and_markdown_pipeline`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-225)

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
- **Called by**: [`show_whats_new_dialog`](#fn-src-ui-window-rs-show_whats_new_dialog-2044), [`build_inline_preview`](#fn-src-ui-markdown_gtk-rs-build_inline_preview-1023), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-676)

<a id="fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485"></a>

#### `render_markdown_widgets_with_preview` — `pub` ([L485–L592](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#485))

```rust,ignore
pub fn render_markdown_widgets_with_preview( container: &gtk4::Box, content: &str, on_expand: Option<PreviewCallback>, live_artifacts: bool, )
```

- **What it does**: Renders Markdown into GTK widgets. With `on_expand`, fenced `html`, `svg` and `markdown` blocks become inline **artifact cards** with Preview / Code tabs and an Expand button that opens the full preview viewer. `live_artifacts` makes those cards open on the Preview tab immediately (used for the newest reply); older replies start on the Code tab so long histories do not spawn a web view per artifact until the user asks for one.
- **Calls**: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-45), [`preview_kind_for_lang`](#fn-src-ui-markdown_gtk-rs-preview_kind_for_lang-594), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-907), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-658), [`build_tool_card`](#fn-src-ui-markdown_gtk-rs-build_tool_card-678), [`build_table_card`](#fn-src-ui-markdown_gtk-rs-build_table_card-1173)
- **Called by**: [`NativeChatPane::render_live_now`](#fn-src-ui-native_chat-rs-nativechatpane-render_live_now-3234), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-474)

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
- **Called by**: [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-907)

<a id="fn-src-ui-markdown_gtk-rs-copy_button-615"></a>

#### `copy_button` — `pub` ([L615–L641](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#615))

```rust,ignore
pub fn copy_button(text: &str, tooltip: &str, with_label: bool) -> gtk4::Button
```

- **What it does**: Copy button that shows a check mark for a moment after copying `text`.
- **Calls**: [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-604), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86)
- **Called by**: [`show_onboarding_dialog`](#fn-src-ui-window-rs-show_onboarding_dialog-1575), [`show_bug_report_dialog`](#fn-src-ui-window-rs-show_bug_report_dialog-1683), [`NativeChatPane::append_rendered_message`](#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3346), [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-658), [`build_tool_card`](#fn-src-ui-markdown_gtk-rs-build_tool_card-678), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-907)

<a id="fn-src-ui-markdown_gtk-rs-code_scroller-643"></a>

#### `code_scroller` — `private` ([L643–L656](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#643))

```rust,ignore
fn code_scroller(code: &str) -> gtk4::ScrolledWindow
```

- **What it does**: Executes `code scroller`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_code_card`](#fn-src-ui-markdown_gtk-rs-build_code_card-658), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-907)

<a id="fn-src-ui-markdown_gtk-rs-build_code_card-658"></a>

#### `build_code_card` — `private` ([L658–L675](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#658))

```rust,ignore
fn build_code_card(lang: &str, code: &str) -> gtk4::Box
```

- **What it does**: Constructs and wires `build code card`; calls `copy_button`, `code_scroller`.
- **Calls**: [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`code_scroller`](#fn-src-ui-markdown_gtk-rs-code_scroller-643)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)

<a id="fn-src-ui-markdown_gtk-rs-build_tool_card-678"></a>

#### `build_tool_card` — `private` ([L678–L824](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#678))

```rust,ignore
fn build_tool_card( status: ToolCardStatus, verb: &str, summary: &str, lang: &str, output: Option<&str>, ) -> gtk4::Box
```

- **What it does**: Builds a compact, Claude-style collapsible tool execution card for System Agent turns.
- **Calls**: [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`render_diff_pango`](#fn-src-ui-markdown_gtk-rs-render_diff_pango-826)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)

<a id="fn-src-ui-markdown_gtk-rs-render_diff_pango-826"></a>

#### `render_diff_pango` — `private` ([L826–L856](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#826))

```rust,ignore
fn render_diff_pango(diff: &str) -> String
```

- **What it does**: Renders `render diff pango`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_tool_card`](#fn-src-ui-markdown_gtk-rs-build_tool_card-678)

<a id="fn-src-ui-markdown_gtk-rs-artifact_title-858"></a>

#### `artifact_title` — `private` ([L858–L867](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#858))

```rust,ignore
fn artifact_title(kind: PreviewKind) -> (&'static str, &'static str)
```

- **What it does**: Executes `artifact title`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_artifact_title`](#fn-src-ui-markdown_gtk-rs-extract_artifact_title-869), [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-907)

<a id="fn-src-ui-markdown_gtk-rs-extract_artifact_title-869"></a>

#### `extract_artifact_title` — `private` ([L869–L903](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#869))

```rust,ignore
fn extract_artifact_title(kind: PreviewKind, code: &str) -> String
```

- **What it does**: Extracts structured items from `extract artifact title`; calls `artifact_title`.
- **Calls**: [`artifact_title`](#fn-src-ui-markdown_gtk-rs-artifact_title-858)
- **Called by**: [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-907)

<a id="fn-src-ui-markdown_gtk-rs-build_artifact_card-907"></a>

#### `build_artifact_card` — `private` ([L907–L1020](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#907))

```rust,ignore
fn build_artifact_card( kind: PreviewKind, lang: &str, code: &str, on_expand: PreviewCallback, live: bool, ) -> gtk4::Box
```

- **What it does**: Claude-style inline artifact: a live preview of HTML / SVG / Markdown inside the message, with Preview / Code tabs, Copy, and Expand (opens the full in-window preview viewer).
- **Calls**: [`artifact_title`](#fn-src-ui-markdown_gtk-rs-artifact_title-858), [`extract_artifact_title`](#fn-src-ui-markdown_gtk-rs-extract_artifact_title-869), [`icon_action_button`](#fn-src-ui-markdown_gtk-rs-icon_action_button-604), [`copy_button`](#fn-src-ui-markdown_gtk-rs-copy_button-615), [`code_scroller`](#fn-src-ui-markdown_gtk-rs-code_scroller-643), [`build_inline_preview`](#fn-src-ui-markdown_gtk-rs-build_inline_preview-1023)
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)

<a id="fn-src-ui-markdown_gtk-rs-build_inline_preview-1023"></a>

#### `build_inline_preview` — `private` ([L1023–L1056](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1023))

```rust,ignore
fn build_inline_preview(kind: PreviewKind, code: &str, on_expand: &PreviewCallback) -> gtk4::Widget
```

- **What it does**: Builds the live preview body of an artifact card.
- **Calls**: [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-202), [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-474)
- **Called by**: [`build_artifact_card`](#fn-src-ui-markdown_gtk-rs-build_artifact_card-907)

<a id="fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-1064"></a>

#### `sandboxed_preview_webview` — `pub` ([L1064–L1110](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1064))

```rust,ignore
pub fn sandboxed_preview_webview() -> webkit6::WebView
```

- **What it does**: A WebView for untrusted (usually model-generated) pages. JavaScript stays on so interactive artifacts work, but the page is contained: - an ephemeral network session (no cookies/storage/cache shared with Web Portals); - no automatic popups and no cross-file reads from `file://` pages; - clicked links open in the user's browser instead of navigating the preview away.
- **Calls**: [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`inline_web_preview`](#fn-src-ui-markdown_gtk-rs-inline_web_preview-1124), [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-711)

<a id="fn-src-ui-markdown_gtk-rs-inline_web_preview-1113"></a>

#### `inline_web_preview` — `private` ([L1113–L1121](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1113))

```rust,ignore
fn inline_web_preview(html: &str, _on_expand: &PreviewCallback) -> gtk4::Widget
```

- **What it does**: Executes `inline web preview`; calls `sandboxed_preview_webview`.
- **Calls**: [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-1064)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-markdown_gtk-rs-inline_web_preview-1124"></a>

#### `inline_web_preview` — `private` ([L1124–L1171](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1124))

```rust,ignore
fn inline_web_preview(html: &str, on_expand: &PreviewCallback) -> gtk4::Widget
```

- **What it does**: Executes `inline web preview`; calls `open_html_in_browser`.
- **Calls**: [`open_html_in_browser`](#fn-src-ui-mod-rs-open_html_in_browser-63)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-markdown_gtk-rs-build_table_card-1173"></a>

#### `build_table_card` — `private` ([L1173–L1216](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1173))

```rust,ignore
fn build_table_card(headers: &[String], rows: &[Vec<String>]) -> gtk4::Frame
```

- **What it does**: Constructs and wires `build table card`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_widgets_with_preview`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets_with_preview-485)

### Unit / Integration Tests

<a id="fn-src-ui-markdown_gtk-rs-parses_headings_lists_code_quotes_tables_and_escapes_xml-1223"></a>
- **`parses_headings_lists_code_quotes_tables_and_escapes_xml`** ([L1223–L1233](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1223)) — Automated test verifying: parses headings lists code quotes tables and escapes xml. Exercises: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-45)
<a id="fn-src-ui-markdown_gtk-rs-coalesces_claude_style_tool_cards-1236"></a>
- **`coalesces_claude_style_tool_cards`** ([L1236–L1266](../../../../src/hyprpilot/ui/markdown_gtk.rs.html#1236)) — Automated test verifying: coalesces claude style tool cards. Exercises: [`parse_markdown_blocks`](#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-45)

<a id="file-src-ui-preview-rs"></a>

## File: `src/ui/preview.rs` (837 lines) — [View Full Source](../../../../src/hyprpilot/ui/preview.rs.html)

### Data Structures, Enums & Constants

- **`struct PreviewPane`** (`pub`, [L17–L20](../../../../src/hyprpilot/ui/preview.rs.html#17))
  - *Fields*: `root: gtk4::Box`, `state: Rc<RefCell<PreviewState>>`
- **`struct PreviewState`** (`private`, [L22–L49](../../../../src/hyprpilot/ui/preview.rs.html#22))
  - *Fields*: `open_btn: gtk4::Button`, `path_entry: gtk4::Entry`, `mode_badge: gtk4::Label`, `stack: gtk4::Stack`, `pdf_bar: gtk4::Box`, `pdf_prev_btn: gtk4::Button`, `pdf_page_lbl: gtk4::Label`, `pdf_next_btn: gtk4::Button`, `pdf_text_btn: gtk4::ToggleButton`, `picture: gtk4::Picture`, `md_box: gtk4::Box`, `text_view: gtk4::TextView`, `status_lbl: gtk4::Label`, `web_container: gtk4::Box`, `webview: Option<webkit6::WebView>`, `win_webview: Option<crate::ui::win_webview::WinWebViewHost>`, `current_pdf: Option<PathBuf>`, `pdf_page: u32`, `pdf_total: u32`, `pdf_dpi: u32`, `render_gen: u64`, `copy_text_btn: gtk4::Button`, `on_close: Option<Box<dyn Fn()>>`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-preview-rs-set_mode_badge-51"></a>

#### `set_mode_badge` — `private` ([L51–L57](../../../../src/hyprpilot/ui/preview.rs.html#51))

```rust,ignore
fn set_mode_badge(badge: &gtk4::Label, text: &str, state_cls: &str)
```

- **What it does**: Executes `set mode badge`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-563)

<a id="fn-src-ui-preview-rs-previewpane-new-60"></a>

#### `PreviewPane::new` — `pub` ([L60–L326](../../../../src/hyprpilot/ui/preview.rs.html#60))

```rust,ignore
pub fn new(parent_window: Option<gtk4::Window>) -> Self
```

- **What it does**: Constructs a new instance `new` on `PreviewPane`; calls `NativeChatPane::wire_signals`.
- **Calls**: [`NativeChatPane::wire_signals`](#fn-src-ui-native_chat-rs-nativechatpane-wire_signals-1402)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145)

<a id="fn-src-ui-preview-rs-previewpane-set_on_close-328"></a>

#### `PreviewPane::set_on_close` — `pub` ([L328–L330](../../../../src/hyprpilot/ui/preview.rs.html#328))

```rust,ignore
pub fn set_on_close(&self, cb: impl Fn() + 'static)
```

- **What it does**: Executes `set on close` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-preview-rs-previewpane-prompt_open_file-333"></a>

#### `PreviewPane::prompt_open_file` — `pub` ([L333–L336](../../../../src/hyprpilot/ui/preview.rs.html#333))

```rust,ignore
pub fn prompt_open_file(&self)
```

- **What it does**: Opens the native file chooser dialog for loading a local file into the preview sheet.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-preview-rs-previewpane-wire_signals-339"></a>

#### `PreviewPane::wire_signals` — `private` ([L339–L432](../../../../src/hyprpilot/ui/preview.rs.html#339))

```rust,ignore
fn wire_signals( &self, parent_window: Option<gtk4::Window>, open_btn: gtk4::Button, path_entry: gtk4::Entry, go_btn: gtk4::Button, close_btn: gtk4::Button, pdf_prev_btn: gtk4::Button, pdf_next_btn: gtk4::Button, pdf_zoom_out: gtk4::Button, pdf_zoom_in: gtk4::Button, pdf_text_btn: gtk4::ToggleButton, copy_text_btn: gtk4::Button, )
```

- **What it does**: Executes `wire signals` on `PreviewPane`; calls `PreviewPane::open_file`, `PreviewPane::step_pdf_page`, `PreviewPane::adjust_pdf_dpi`, `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-589), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-601), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-609), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-preview-rs-previewpane-next_gen-434"></a>

#### `PreviewPane::next_gen` — `private` ([L434–L439](../../../../src/hyprpilot/ui/preview.rs.html#434))

```rust,ignore
fn next_gen(&self) -> u64
```

- **What it does**: Executes `next gen` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-563), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-609)

<a id="fn-src-ui-preview-rs-previewpane-open_file-441"></a>

#### `PreviewPane::open_file` — `pub` ([L441–L561](../../../../src/hyprpilot/ui/preview.rs.html#441))

```rust,ignore
pub fn open_file(&self, path: &Path)
```

- **What it does**: Opens modal/resource for `open file` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::show_error`, `PreviewPane::load_web_uri`, `PreviewPane::show_info`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-434), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-702), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-740), [`PreviewPane::show_info`](#fn-src-ui-preview-rs-previewpane-show_info-694), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-764), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-676), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-688), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-609), [`set_mode_badge`](#fn-src-ui-preview-rs-set_mode_badge-51), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-202), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`start_ipc_server`](#fn-src-ui-window-rs-start_ipc_server-1383), [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-339)

<a id="fn-src-ui-preview-rs-previewpane-preview_inline-563"></a>

#### `PreviewPane::preview_inline` — `pub` ([L563–L587](../../../../src/hyprpilot/ui/preview.rs.html#563))

```rust,ignore
pub fn preview_inline(&self, kind: PreviewKind, title: &str, content: &str)
```

- **What it does**: Executes `preview inline` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::load_web_html`, `PreviewPane::render_markdown`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-434), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-764), [`PreviewPane::render_markdown`](#fn-src-ui-preview-rs-previewpane-render_markdown-676), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-688), [`set_mode_badge`](#fn-src-ui-preview-rs-set_mode_badge-51), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-202)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`PreviewPane::self_test_preview`](#fn-src-ui-preview-rs-previewpane-self_test_preview-804)

<a id="fn-src-ui-preview-rs-previewpane-step_pdf_page-589"></a>

#### `PreviewPane::step_pdf_page` — `private` ([L589–L599](../../../../src/hyprpilot/ui/preview.rs.html#589))

```rust,ignore
fn step_pdf_page(&self, delta: i32)
```

- **What it does**: Executes `step pdf page` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-609)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-339)

<a id="fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-601"></a>

#### `PreviewPane::adjust_pdf_dpi` — `private` ([L601–L607](../../../../src/hyprpilot/ui/preview.rs.html#601))

```rust,ignore
fn adjust_pdf_dpi(&self, delta: i32)
```

- **What it does**: Executes `adjust pdf dpi` on `PreviewPane`; calls `PreviewPane::refresh_current_pdf`.
- **Calls**: [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-609)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-339)

<a id="fn-src-ui-preview-rs-previewpane-refresh_current_pdf-609"></a>

#### `PreviewPane::refresh_current_pdf` — `private` ([L609–L674](../../../../src/hyprpilot/ui/preview.rs.html#609))

```rust,ignore
fn refresh_current_pdf(&self)
```

- **What it does**: Rebuilds/refreshes `refresh current pdf` on `PreviewPane`; calls `PreviewPane::next_gen`, `PreviewPane::show_info`, `PreviewPane::render_plain_text`, `PreviewPane::show_error`.
- **Calls**: [`PreviewPane::next_gen`](#fn-src-ui-preview-rs-previewpane-next_gen-434), [`PreviewPane::show_info`](#fn-src-ui-preview-rs-previewpane-show_info-694), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-688), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-702), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-165), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-309), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-86)
- **Called by**: [`PreviewPane::wire_signals`](#fn-src-ui-preview-rs-previewpane-wire_signals-339), [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441), [`PreviewPane::step_pdf_page`](#fn-src-ui-preview-rs-previewpane-step_pdf_page-589), [`PreviewPane::adjust_pdf_dpi`](#fn-src-ui-preview-rs-previewpane-adjust_pdf_dpi-601)

<a id="fn-src-ui-preview-rs-previewpane-render_markdown-676"></a>

#### `PreviewPane::render_markdown` — `private` ([L676–L686](../../../../src/hyprpilot/ui/preview.rs.html#676))

```rust,ignore
fn render_markdown(&self, md: &str)
```

- **What it does**: Renders `render markdown` on `PreviewPane`; calls `render_markdown_widgets`.
- **Calls**: [`render_markdown_widgets`](#fn-src-ui-markdown_gtk-rs-render_markdown_widgets-474)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-563)

<a id="fn-src-ui-preview-rs-previewpane-render_plain_text-688"></a>

#### `PreviewPane::render_plain_text` — `private` ([L688–L692](../../../../src/hyprpilot/ui/preview.rs.html#688))

```rust,ignore
fn render_plain_text(&self, txt: &str)
```

- **What it does**: Renders `render plain text` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-563), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-609), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-764)

<a id="fn-src-ui-preview-rs-previewpane-show_info-694"></a>

#### `PreviewPane::show_info` — `private` ([L694–L700](../../../../src/hyprpilot/ui/preview.rs.html#694))

```rust,ignore
fn show_info(&self, msg: &str)
```

- **What it does**: Executes `show info` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-609)

<a id="fn-src-ui-preview-rs-previewpane-show_error-702"></a>

#### `PreviewPane::show_error` — `private` ([L702–L708](../../../../src/hyprpilot/ui/preview.rs.html#702))

```rust,ignore
fn show_error(&self, msg: &str)
```

- **What it does**: Executes `show error` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441), [`PreviewPane::refresh_current_pdf`](#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-609), [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-740), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-764)

<a id="fn-src-ui-preview-rs-previewpane-ensure_webview-711"></a>

#### `PreviewPane::ensure_webview` — `private` ([L711–L725](../../../../src/hyprpilot/ui/preview.rs.html#711))

```rust,ignore
fn ensure_webview(&self) -> webkit6::WebView
```

- **What it does**: Executes `ensure webview` on `PreviewPane`; calls `sandboxed_preview_webview`.
- **Calls**: [`sandboxed_preview_webview`](#fn-src-ui-markdown_gtk-rs-sandboxed_preview_webview-1064)
- **Called by**: [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-740), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-764)

<a id="fn-src-ui-preview-rs-previewpane-ensure_win_webview-728"></a>

#### `PreviewPane::ensure_win_webview` — `private` ([L728–L738](../../../../src/hyprpilot/ui/preview.rs.html#728))

```rust,ignore
fn ensure_win_webview(&self) -> crate::ui::win_webview::WinWebViewHost
```

- **What it does**: Executes `ensure win webview` on `PreviewPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::load_web_uri`](#fn-src-ui-preview-rs-previewpane-load_web_uri-740), [`PreviewPane::load_web_html`](#fn-src-ui-preview-rs-previewpane-load_web_html-764)

<a id="fn-src-ui-preview-rs-previewpane-load_web_uri-740"></a>

#### `PreviewPane::load_web_uri` — `private` ([L740–L762](../../../../src/hyprpilot/ui/preview.rs.html#740))

```rust,ignore
fn load_web_uri(&self, uri: &str)
```

- **What it does**: Loads persisted data for `load web uri` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::ensure_win_webview`, `PreviewPane::show_error`, `open_uri_external`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-711), [`PreviewPane::ensure_win_webview`](#fn-src-ui-preview-rs-previewpane-ensure_win_webview-728), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-702), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441)

<a id="fn-src-ui-preview-rs-previewpane-load_web_html-764"></a>

#### `PreviewPane::load_web_html` — `private` ([L764–L785](../../../../src/hyprpilot/ui/preview.rs.html#764))

```rust,ignore
fn load_web_html(&self, html: &str)
```

- **What it does**: Loads persisted data for `load web html` on `PreviewPane`; calls `PreviewPane::ensure_webview`, `PreviewPane::ensure_win_webview`, `PreviewPane::show_error`, `PreviewPane::render_plain_text`.
- **Calls**: [`PreviewPane::ensure_webview`](#fn-src-ui-preview-rs-previewpane-ensure_webview-711), [`PreviewPane::ensure_win_webview`](#fn-src-ui-preview-rs-previewpane-ensure_win_webview-728), [`PreviewPane::show_error`](#fn-src-ui-preview-rs-previewpane-show_error-702), [`PreviewPane::render_plain_text`](#fn-src-ui-preview-rs-previewpane-render_plain_text-688)
- **Called by**: [`PreviewPane::open_file`](#fn-src-ui-preview-rs-previewpane-open_file-441), [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-563)

<a id="fn-src-ui-preview-rs-previewpane-set_native_overlays_visible-788"></a>

#### `PreviewPane::set_native_overlays_visible` — `pub` ([L788–L802](../../../../src/hyprpilot/ui/preview.rs.html#788))

```rust,ignore
pub fn set_native_overlays_visible(&self, visible: bool)
```

- **What it does**: Shows or hides the Windows child WebView2 preview surface beneath modal dialogs/popovers.
- **Calls**: *none (leaf)*
- **Called by**: [`OverlayGuard::push`](#fn-src-ui-window-rs-overlayguard-push-38), [`OverlayGuard::pop`](#fn-src-ui-window-rs-overlayguard-pop-47)

<a id="fn-src-ui-preview-rs-previewpane-self_test_preview-804"></a>

#### `PreviewPane::self_test_preview` — `pub` ([L804–L836](../../../../src/hyprpilot/ui/preview.rs.html#804))

```rust,ignore
pub fn self_test_preview(&self)
```

- **What it does**: Executes `self test preview` on `PreviewPane`; calls `PreviewPane::preview_inline`.
- **Calls**: [`PreviewPane::preview_inline`](#fn-src-ui-preview-rs-previewpane-preview_inline-563)
- **Called by**: [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145)

<a id="file-src-ui-web_portal-rs"></a>

## File: `src/ui/web_portal.rs` (855 lines) — [View Full Source](../../../../src/hyprpilot/ui/web_portal.rs.html)

### Data Structures, Enums & Constants

- **`struct WebPortalPane`** (`pub`, [L9–L18](../../../../src/hyprpilot/ui/web_portal.rs.html#9))
  - *Fields*: `root: gtk4::Box`, `config: Rc<RefCell<AppConfig>>`, `inner: Rc<RefCell<PortalState>>`, `win_inner: Rc<RefCell<WinPortalState>>`, `on_portal_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>`
- **`struct WinPortalState`** (`private`, [L21–L33](../../../../src/hyprpilot/ui/web_portal.rs.html#21))
  - *Fields*: `data_dir: std::path::PathBuf`, `stack: gtk4::Stack`, `views: HashMap<String, crate::ui::win_webview::WinWebViewHost>`, `urls: HashMap<String, String>`, `buttons: HashMap<String, gtk4::ToggleButton>`, `tab_bar: gtk4::Box`, `active_id: String`, `url_label: gtk4::Label`, `syncing: bool`, `overlay_suppressed: bool`, `copied_flash: bool`
- **`struct PortalState`** (`private`, [L36–L49](../../../../src/hyprpilot/ui/web_portal.rs.html#36))
  - *Fields*: `session: webkit6::NetworkSession`, `stack: gtk4::Stack`, `views: HashMap<String, webkit6::WebView>`, `urls: HashMap<String, String>`, `buttons: HashMap<String, gtk4::ToggleButton>`, `tab_bar: gtk4::Box`, `active_id: String`, `url_label: gtk4::Label`, `load_spinner: gtk4::Spinner`, `back_btn: gtk4::Button`, `fwd_btn: gtk4::Button`, `syncing: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-ui-web_portal-rs-webportalpane-new-52"></a>

#### `WebPortalPane::new` — `pub` ([L52–L491](../../../../src/hyprpilot/ui/web_portal.rs.html#52))

```rust,ignore
pub fn new(config: Rc<RefCell<AppConfig>>) -> Self
```

- **What it does**: Constructs a new instance `new` on `WebPortalPane`; calls `WebPortalPane::rebuild_tabs`, `data_dir`, `copy_to_clipboard`, `open_uri_external`.
- **Calls**: [`WebPortalPane::rebuild_tabs`](#fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-517), [`data_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-data_dir-303), [`copy_to_clipboard`](#fn-src-ui-mod-rs-copy_to_clipboard-86), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145)

<a id="fn-src-ui-web_portal-rs-webportalpane-set_on_portal_change-493"></a>

#### `WebPortalPane::set_on_portal_change` — `pub` ([L493–L502](../../../../src/hyprpilot/ui/web_portal.rs.html#493))

```rust,ignore
pub fn set_on_portal_change<F: Fn(&str) + 'static>(&self, cb: F)
```

- **What it does**: Executes `set on portal change` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-web_portal-rs-webportalpane-ensure_active_loaded-504"></a>

#### `WebPortalPane::ensure_active_loaded` — `pub` ([L504–L515](../../../../src/hyprpilot/ui/web_portal.rs.html#504))

```rust,ignore
pub fn ensure_active_loaded(&self)
```

- **What it does**: Executes `ensure active loaded` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102)

<a id="fn-src-ui-web_portal-rs-webportalpane-rebuild_tabs-517"></a>

#### `WebPortalPane::rebuild_tabs` — `pub` ([L517–L649](../../../../src/hyprpilot/ui/web_portal.rs.html#517))

```rust,ignore
pub fn rebuild_tabs(&self)
```

- **What it does**: Executes `rebuild tabs` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145), [`WebPortalPane::new`](#fn-src-ui-web_portal-rs-webportalpane-new-52)

<a id="fn-src-ui-web_portal-rs-webportalpane-activate_portal-652"></a>

#### `WebPortalPane::activate_portal` — `private` ([L652–L766](../../../../src/hyprpilot/ui/web_portal.rs.html#652))

```rust,ignore
fn activate_portal( inner: &Rc<RefCell<PortalState>>, config: &Rc<RefCell<AppConfig>>, on_portal_change: &Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>, id: &str, )
```

- **What it does**: Executes `activate portal` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-webportalpane-activate_win_portal-769"></a>

#### `WebPortalPane::activate_win_portal` — `private` ([L769–L826](../../../../src/hyprpilot/ui/web_portal.rs.html#769))

```rust,ignore
fn activate_win_portal( inner: &Rc<RefCell<WinPortalState>>, config: &Rc<RefCell<AppConfig>>, on_portal_change: &Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>, id: &str, )
```

- **What it does**: Executes `activate win portal` on `WebPortalPane`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-webportalpane-set_native_overlays_visible-829"></a>

#### `WebPortalPane::set_native_overlays_visible` — `pub` ([L829–L844](../../../../src/hyprpilot/ui/web_portal.rs.html#829))

```rust,ignore
pub fn set_native_overlays_visible(&self, visible: bool)
```

- **What it does**: Shows or hides native child WebView2 surfaces so GTK popovers/dialogs are never occluded.
- **Calls**: *none (leaf)*
- **Called by**: [`OverlayGuard::push`](#fn-src-ui-window-rs-overlayguard-push-38), [`OverlayGuard::pop`](#fn-src-ui-window-rs-overlayguard-pop-47)

<a id="fn-src-ui-web_portal-rs-portalstate-current_view-849"></a>

#### `PortalState::current_view` — `private` ([L849–L851](../../../../src/hyprpilot/ui/web_portal.rs.html#849))

```rust,ignore
fn current_view(&self) -> Option<&webkit6::WebView>
```

- **What it does**: Executes `current view` on `PortalState`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ui-web_portal-rs-_keep_portal_entry_used-855"></a>

#### `_keep_portal_entry_used` — `private` ([L855–L855](../../../../src/hyprpilot/ui/web_portal.rs.html#855))

```rust,ignore
fn _keep_portal_entry_used(_: PortalEntry)
```

- **What it does**: Executes ` keep portal entry used`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="file-src-ui-settings-rs"></a>

## File: `src/ui/settings.rs` (1836 lines) — [View Full Source](../../../../src/hyprpilot/ui/settings.rs.html)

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
- **Called by**: [`NativeChatPane::apply_global_state`](#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2037)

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
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-510), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-459), [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-177), [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-833), [`build_portals_page`](#fn-src-ui-settings-rs-build_portals_page-1557), [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1752)
- **Called by**: [`build_main_window_inner`](#fn-src-ui-window-rs-build_main_window_inner-102), [`run_gui_self_test`](#fn-src-ui-window-rs-run_gui_self_test-2145)

<a id="fn-src-ui-settings-rs-build_general_page-177"></a>

#### `build_general_page` — `private` ([L177–L831](../../../../src/hyprpilot/ui/settings.rs.html#177))

```rust,ignore
fn build_general_page( config: Rc<RefCell<AppConfig>>, recording: Rc<Cell<RecordTarget>>, app: Option<gtk4::Application>, ) -> (adw::PreferencesPage, RecordedCb)
```

- **What it does**: Constructs and wires `build general page`; calls `AppConfig::ensure_telemetry_install_id`, `build_hotkey_selector_row`, `format_hyprland_hotkey`, `update_hotkey_row_widgets`.
- **Calls**: [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-530), [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-1715), [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-621), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-1743), [`sync_hyprland_in_background`](#fn-src-ui-settings-rs-sync_hyprland_in_background-51), [`apply_theme_mode`](#fn-src-ui-mod-rs-apply_theme_mode-21), [`stop_running_daemon_for_upgrade`](../daemon/index.html#fn-src-daemon-rs-stop_running_daemon_for_upgrade-2648), [`socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-socket_path-315)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-build_providers_page-833"></a>

#### `build_providers_page` — `private` ([L833–L1555](../../../../src/hyprpilot/ui/settings.rs.html#833))

```rust,ignore
fn build_providers_page( config: Rc<RefCell<AppConfig>>, runtime: Rc<Runtime>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> (adw::PreferencesPage, Rc<dyn Fn()>)
```

- **What it does**: Constructs and wires `build providers page`; calls `AppConfig::save`, `AuthMode::requires_token`, `open_uri_external`, `auth_to_idx`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-510), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`open_uri_external`](#fn-src-ui-mod-rs-open_uri_external-54), [`auth_to_idx`](#fn-src-ui-settings-rs-auth_to_idx-1683), [`idx_to_auth`](#fn-src-ui-settings-rs-idx_to_auth-1692), [`parse_headers`](#fn-src-ui-settings-rs-parse_headers-1701), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-build_portals_page-1557"></a>

#### `build_portals_page` — `private` ([L1557–L1681](../../../../src/hyprpilot/ui/settings.rs.html#1557))

```rust,ignore
fn build_portals_page( config: Rc<RefCell<AppConfig>>, on_saved: Rc<dyn Fn(&AppConfig)>, ) -> adw::PreferencesPage
```

- **What it does**: Constructs and wires `build portals page`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-510)
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66)

<a id="fn-src-ui-settings-rs-auth_to_idx-1683"></a>

#### `auth_to_idx` — `private` ([L1683–L1690](../../../../src/hyprpilot/ui/settings.rs.html#1683))

```rust,ignore
fn auth_to_idx(mode: &AuthMode) -> u32
```

- **What it does**: Executes `auth to idx`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-833)

<a id="fn-src-ui-settings-rs-idx_to_auth-1692"></a>

#### `idx_to_auth` — `private` ([L1692–L1699](../../../../src/hyprpilot/ui/settings.rs.html#1692))

```rust,ignore
fn idx_to_auth(idx: u32) -> AuthMode
```

- **What it does**: Executes `idx to auth`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-833)

<a id="fn-src-ui-settings-rs-parse_headers-1701"></a>

#### `parse_headers` — `private` ([L1701–L1713](../../../../src/hyprpilot/ui/settings.rs.html#1701))

```rust,ignore
fn parse_headers(raw: &str) -> BTreeMap<String, String>
```

- **What it does**: Parses input into structured types for `parse headers`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_providers_page`](#fn-src-ui-settings-rs-build_providers_page-833)

<a id="fn-src-ui-settings-rs-build_hotkey_selector_row-1715"></a>

#### `build_hotkey_selector_row` — `private` ([L1715–L1741](../../../../src/hyprpilot/ui/settings.rs.html#1715))

```rust,ignore
fn build_hotkey_selector_row( title: &str, initial_hotkey: &str, ) -> (adw::ActionRow, gtk4::DropDown, gtk4::ToggleButton)
```

- **What it does**: Constructs and wires `build hotkey selector row`; calls `format_hyprland_hotkey`, `update_hotkey_row_widgets`.
- **Calls**: [`format_hyprland_hotkey`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-format_hyprland_hotkey-621), [`update_hotkey_row_widgets`](#fn-src-ui-settings-rs-update_hotkey_row_widgets-1743)
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-177)

<a id="fn-src-ui-settings-rs-update_hotkey_row_widgets-1743"></a>

#### `update_hotkey_row_widgets` — `private` ([L1743–L1750](../../../../src/hyprpilot/ui/settings.rs.html#1743))

```rust,ignore
fn update_hotkey_row_widgets(row: &adw::ActionRow, dd: &gtk4::DropDown, norm_hotkey: &str)
```

- **What it does**: Executes `update hotkey row widgets`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_general_page`](#fn-src-ui-settings-rs-build_general_page-177), [`build_hotkey_selector_row`](#fn-src-ui-settings-rs-build_hotkey_selector_row-1715)

<a id="fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1752"></a>

#### `gdk_event_to_hyprland_combo` — `private` ([L1752–L1811](../../../../src/hyprpilot/ui/settings.rs.html#1752))

```rust,ignore
fn gdk_event_to_hyprland_combo( key: gtk4::gdk::Key, mods: gtk4::gdk::ModifierType, ) -> Option<String>
```

- **What it does**: Executes `gdk event to hyprland combo`.
- **Calls**: *none (leaf)*
- **Called by**: [`show_settings_dialog`](#fn-src-ui-settings-rs-show_settings_dialog-66), [`[test] converts_gdk_combo_to_hyprland_format`](#fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1819)

### Unit / Integration Tests

<a id="fn-src-ui-settings-rs-converts_gdk_combo_to_hyprland_format-1819"></a>
- **`converts_gdk_combo_to_hyprland_format`** ([L1819–L1835](../../../../src/hyprpilot/ui/settings.rs.html#1819)) — Automated test verifying: converts gdk combo to hyprland format. Exercises: [`gdk_event_to_hyprland_combo`](#fn-src-ui-settings-rs-gdk_event_to_hyprland_combo-1752)

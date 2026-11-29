# Code Reference: Storage, Config, Hyprland Integration & Tests

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/lib.rs`](#file-src-lib-rs) ([src](../../../../src/hyprpilot/lib.rs.html)) | 30 | 4 | 0 | 0 |
| [`src/storage/mod.rs`](#file-src-storage-mod-rs) ([src](../../../../src/hyprpilot/storage/mod.rs.html)) | 4 | 0 | 0 | 0 |
| [`src/storage/config.rs`](#file-src-storage-config-rs) ([src](../../../../src/hyprpilot/storage/config.rs.html)) | 602 | 10 | 25 | 2 |
| [`src/storage/db.rs`](#file-src-storage-db-rs) ([src](../../../../src/hyprpilot/storage/db.rs.html)) | 336 | 3 | 17 | 1 |
| [`src/hyprland/mod.rs`](#file-src-hyprland-mod-rs) ([src](../../../../src/hyprpilot/hyprland/mod.rs.html)) | 777 | 5 | 40 | 4 |
| [`src/bin/hyprpilot-toggle.rs`](#file-src-bin-hyprpilot-toggle-rs) ([src](../../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html)) | 15 | 0 | 1 | 0 |
| [`tests/behavior_integration.rs`](#file-tests-behavior_integration-rs) ([src](../../../../src/hyprpilot_tests/behavior_integration.rs.html)) | 307 | 0 | 2 | 5 |

<a id="file-src-lib-rs"></a>

## File: `src/lib.rs` (30 lines) — [View Full Source](../../../../src/hyprpilot/lib.rs.html)

> # HyprPilot (`hyprpilot`) A dual-frontend (GTK4/Libadwaita GUI + Ratatui TUI) AI assistant and multi-format preview engine built for Arch Linux and Hyprland around a shared multi-chat session daemon (`daemon`). - **Start with the Maintainer Manual**: see `manual` (compiled from `docs/manual/*.md`) for C4 architecture diagrams, sequence diagrams, ADRs, wire protocol schemas, and runbooks. - **Core Subsystems**: - `daemon`: Unified background session hub (`hyprpilotd`), concurrent per-chat streams, `BUILD_ID` handshake - `ai`: OpenAI-compatible, Anthropic, and Gemini SSE streaming clients + token/latency telemetry - `storage`: SQLite WAL chat persistence (`HistoryDb`) and XDG config (`AppConfig`, `TuiConfig`) - `hyprland`: Hyprland Lua/`.conf` sync, multi-monitor geometry clamping, Kitty font-zoom preservation - `ui`: GTK4/Libadwaita window shell, `NativeChatPane`, `PreviewPane`, `WebPortalPane`, `settings` - `preview` & `markdown`: Format detection, Poppler PDF helpers, HTML/SVG helpers, Ratatui/ANSI Markdown

### Data Structures, Enums & Constants

- **`const APP_ID`** (`pub`, [L27–L27](../../../../src/hyprpilot/lib.rs.html#27))
- **`const TUI_APP_ID`** (`pub`, [L28–L28](../../../../src/hyprpilot/lib.rs.html#28))
- **`const APP_NAME`** (`pub`, [L29–L29](../../../../src/hyprpilot/lib.rs.html#29))
- **`const APP_VERSION`** (`pub`, [L30–L30](../../../../src/hyprpilot/lib.rs.html#30))

<a id="file-src-storage-mod-rs"></a>

## File: `src/storage/mod.rs` (4 lines) — [View Full Source](../../../../src/hyprpilot/storage/mod.rs.html)

> Persistent storage: XDG config files (`config.toml`, `tui.toml`) and SQLite WAL history (`history.db`).

<a id="file-src-storage-config-rs"></a>

## File: `src/storage/config.rs` (602 lines) — [View Full Source](../../../../src/hyprpilot/storage/config.rs.html)

### Data Structures, Enums & Constants

- **`const DEFAULT_TOGGLE_HOTKEY`** (`pub`, [L10–L10](../../../../src/hyprpilot/storage/config.rs.html#10))
- **`const DEFAULT_TUI_TOGGLE_HOTKEY`** (`pub`, [L11–L11](../../../../src/hyprpilot/storage/config.rs.html#11))
- **`const LINUX_QUICK_SYSTEM_PROMPT`** (`pub`, [L13–L13](../../../../src/hyprpilot/storage/config.rs.html#13))
- **`enum ProviderKind`** (`pub`, [L20–L24](../../../../src/hyprpilot/storage/config.rs.html#20))
  - *Variants*: `OpenAiCompatible`, `Anthropic`, `Gemini`
- **`enum AuthMode`** (`pub`, [L28–L33](../../../../src/hyprpilot/storage/config.rs.html#28))
  - *Variants*: `ApiKey`, `BearerToken`, `CustomHeaders`, `None`
- **`struct ProviderProfile`** (`pub`, [L36–L49](../../../../src/hyprpilot/storage/config.rs.html#36))
  - *Fields*: `id: String`, `name: String`, `kind: ProviderKind`, `auth_mode: AuthMode`, `base_url: String`, `model: String`, `available_models: Vec<String>`, `token: String`, `extra_headers: BTreeMap<String, String>`
- **`struct PortalEntry`** (`pub`, [L52–L56](../../../../src/hyprpilot/storage/config.rs.html#52))
  - *Fields*: `id: String`, `name: String`, `url: String`
- **`struct TuiKeybinds`** (`pub`, [L60–L70](../../../../src/hyprpilot/storage/config.rs.html#60))
  - *Fields*: `toggle_preview: String`, `swap_side: String`, `copy_section: String`, `search: String`, `command: String`, `help: String`, `focus_left: String`, `focus_right: String`, `new_chat: String`
- **`struct AppConfig`** (`pub`, [L90–L105](../../../../src/hyprpilot/storage/config.rs.html#90))
  - *Fields*: `toggle_hotkey: String`, `tui_toggle_hotkey: String`, `default_view: String`, `active_provider_id: String`, `active_portal_id: String`, `linux_quick_mode: bool`, `hide_on_escape: bool`, `theme_mode: String`, `tui_preview_side: String`, `tui_pane_ratios: [u16; 3]`, `tui_keybinds: TuiKeybinds`, `custom_system_prompt: String`, `providers: Vec<ProviderProfile>`, `portals: Vec<PortalEntry>`
- **`struct TuiConfig`** (`pub`, [L289–L297](../../../../src/hyprpilot/storage/config.rs.html#289))
  - *Fields*: `preview_side: String`, `auto_preview_md: bool`, `zen_mode: bool`, `pane_ratios: [u16; 3]`, `start_mode: String`, `show_tips: bool`, `keybinds: TuiKeybinds`

### Functions & Methods (with Call Graph)

<a id="fn-src-storage-config-rs-tuikeybinds-default-73"></a>

#### `TuiKeybinds::default` — `private` ([L73–L85](../../../../src/hyprpilot/storage/config.rs.html#73))

```rust,ignore
fn default() -> Self
```

- **What it does**: Executes `default` on `TuiKeybinds`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-appconfig-default-108"></a>

#### `AppConfig::default` — `private` ([L108–L125](../../../../src/hyprpilot/storage/config.rs.html#108))

```rust,ignore
fn default() -> Self
```

- **What it does**: Executes `default` on `AppConfig`; calls `default_providers`, `default_portals`.
- **Calls**: [`default_providers`](#fn-src-storage-config-rs-default_providers-128), [`default_portals`](#fn-src-storage-config-rs-default_portals-213)
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-default_providers-128"></a>

#### `default_providers` — `pub` ([L128–L211](../../../../src/hyprpilot/storage/config.rs.html#128))

```rust,ignore
pub fn default_providers() -> Vec<ProviderProfile>
```

- **What it does**: Executes `default providers`.
- **Calls**: *none (leaf)*
- **Called by**: [`AppConfig::default`](#fn-src-storage-config-rs-appconfig-default-108), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-361)

<a id="fn-src-storage-config-rs-default_portals-213"></a>

#### `default_portals` — `pub` ([L213–L241](../../../../src/hyprpilot/storage/config.rs.html#213))

```rust,ignore
pub fn default_portals() -> Vec<PortalEntry>
```

- **What it does**: Executes `default portals`.
- **Calls**: *none (leaf)*
- **Called by**: [`AppConfig::default`](#fn-src-storage-config-rs-appconfig-default-108), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-361)

<a id="fn-src-storage-config-rs-config_dir-243"></a>

#### `config_dir` — `pub` ([L243–L247](../../../../src/hyprpilot/storage/config.rs.html#243))

```rust,ignore
pub fn config_dir() -> PathBuf
```

- **What it does**: Executes `config dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`config_path`](#fn-src-storage-config-rs-config_path-279), [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-283), [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-412), [`default_kitty_font_size`](#fn-src-hyprland-mod-rs-default_kitty_font_size-455), [`hypr_config_dir`](#fn-src-hyprland-mod-rs-hypr_config_dir-564)

<a id="fn-src-storage-config-rs-data_dir-249"></a>

#### `data_dir` — `pub` ([L249–L253](../../../../src/hyprpilot/storage/config.rs.html#249))

```rust,ignore
pub fn data_dir() -> PathBuf
```

- **What it does**: Executes `data dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`WebPortalPane::new`](../gui/index.html#fn-src-ui-web_portal-rs-webportalpane-new-33), [`HistoryDb::open_default`](#fn-src-storage-db-rs-historydb-open_default-34), [`HistoryDb::db_path`](#fn-src-storage-db-rs-historydb-db_path-51)

<a id="fn-src-storage-config-rs-state_dir-255"></a>

#### `state_dir` — `pub` ([L255–L259](../../../../src/hyprpilot/storage/config.rs.html#255))

```rust,ignore
pub fn state_dir() -> PathBuf
```

- **What it does**: Executes `state dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::refresh_current_pdf`](../gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-6479), [`geometry_path`](#fn-src-hyprland-mod-rs-geometry_path-56)

<a id="fn-src-storage-config-rs-socket_path-261"></a>

#### `socket_path` — `pub` ([L261–L265](../../../../src/hyprpilot/storage/config.rs.html#261))

```rust,ignore
pub fn socket_path() -> PathBuf
```

- **What it does**: Executes `socket path`.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_app`](../gui/index.html#fn-src-ui-window-rs-quit_app-530), [`start_ipc_server`](../gui/index.html#fn-src-ui-window-rs-start_ipc_server-535), [`send_ipc_command`](#fn-src-hyprland-mod-rs-send_ipc_command-257)

<a id="fn-src-storage-config-rs-tui_socket_path-267"></a>

#### `tui_socket_path` — `pub` ([L267–L271](../../../../src/hyprpilot/storage/config.rs.html#267))

```rust,ignore
pub fn tui_socket_path() -> PathBuf
```

- **What it does**: Executes `tui socket path`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-daemon_socket_path-273"></a>

#### `daemon_socket_path` — `pub` ([L273–L277](../../../../src/hyprpilot/storage/config.rs.html#273))

```rust,ignore
pub fn daemon_socket_path() -> PathBuf
```

- **What it does**: Executes `daemon socket path`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-514), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1350), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-6600)

<a id="fn-src-storage-config-rs-config_path-279"></a>

#### `config_path` — `pub` ([L279–L281](../../../../src/hyprpilot/storage/config.rs.html#279))

```rust,ignore
pub fn config_path() -> PathBuf
```

- **What it does**: Executes `config path`; calls `config_dir`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-243)
- **Called by**: [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-361), [`AppConfig::load_or_recover`](#fn-src-storage-config-rs-appconfig-load_or_recover-402), [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-412)

<a id="fn-src-storage-config-rs-tui_config_path-283"></a>

#### `tui_config_path` — `pub` ([L283–L285](../../../../src/hyprpilot/storage/config.rs.html#283))

```rust,ignore
pub fn tui_config_path() -> PathBuf
```

- **What it does**: Executes `tui config path`; calls `config_dir`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-243)
- **Called by**: [`TuiClient::execute_vim_command`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2442), [`TuiClient::handle_modal_key`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2644), [`TuiClient::render_active_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4758), [`TuiConfig::load`](#fn-src-storage-config-rs-tuiconfig-load-314), [`TuiConfig::load_or_recover`](#fn-src-storage-config-rs-tuiconfig-load_or_recover-340), [`TuiConfig::save`](#fn-src-storage-config-rs-tuiconfig-save-350)

<a id="fn-src-storage-config-rs-tuiconfig-default-300"></a>

#### `TuiConfig::default` — `private` ([L300–L310](../../../../src/hyprpilot/storage/config.rs.html#300))

```rust,ignore
fn default() -> Self
```

- **What it does**: Executes `default` on `TuiConfig`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-tuiconfig-load-314"></a>

#### `TuiConfig::load` — `pub` ([L314–L335](../../../../src/hyprpilot/storage/config.rs.html#314))

```rust,ignore
pub fn load() -> Result<Self>
```

- **What it does**: Loads persisted data for `load` on `TuiConfig`; calls `AppConfig::save`, `tui_config_path`, `AppConfig::load`.
- **Calls**: [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-412), [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-283), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-361)
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-tuiconfig-load_or_recover-340"></a>

#### `TuiConfig::load_or_recover` — `pub` ([L340–L348](../../../../src/hyprpilot/storage/config.rs.html#340))

```rust,ignore
pub fn load_or_recover() -> Self
```

- **What it does**: Loads `tui.toml`, or falls back to defaults after backing up an unreadable file. See `AppConfig::load_or_recover` for why the broken file is preserved.
- **Calls**: [`backup_unloadable_config`](#fn-src-storage-config-rs-backup_unloadable_config-441), [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-283)
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-514)

<a id="fn-src-storage-config-rs-tuiconfig-save-350"></a>

#### `TuiConfig::save` — `pub` ([L350–L357](../../../../src/hyprpilot/storage/config.rs.html#350))

```rust,ignore
pub fn save(&self) -> Result<()>
```

- **What it does**: Persists configuration/state for `save` on `TuiConfig`; calls `tui_config_path`, `write_atomic_file`.
- **Calls**: [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-283), [`write_atomic_file`](#fn-src-storage-config-rs-write_atomic_file-475)
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-739)

<a id="fn-src-storage-config-rs-appconfig-load-361"></a>

#### `AppConfig::load` — `pub` ([L361–L394](../../../../src/hyprpilot/storage/config.rs.html#361))

```rust,ignore
pub fn load() -> Result<Self>
```

- **What it does**: Loads persisted data for `load` on `AppConfig`; calls `AppConfig::save`, `config_path`, `default_providers`, `default_portals`.
- **Calls**: [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-412), [`config_path`](#fn-src-storage-config-rs-config_path-279), [`default_providers`](#fn-src-storage-config-rs-default_providers-128), [`default_portals`](#fn-src-storage-config-rs-default_portals-213)
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-739), [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1004), [`regenerate_in_daemon`](../daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-1133), [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-19), [`NativeChatPane::apply_global_state`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-928), [`show_settings_dialog`](../gui/index.html#fn-src-ui-settings-rs-show_settings_dialog-49), [`TuiConfig::load`](#fn-src-storage-config-rs-tuiconfig-load-314)

<a id="fn-src-storage-config-rs-appconfig-load_or_recover-402"></a>

#### `AppConfig::load_or_recover` — `pub` ([L402–L410](../../../../src/hyprpilot/storage/config.rs.html#402))

```rust,ignore
pub fn load_or_recover() -> Self
```

- **What it does**: Loads `config.toml`, or falls back to defaults after backing up an unreadable file. A plain `load().unwrap_or_default()` is dangerous: the next `save()` (model switch, portal switch, quick-mode toggle) would overwrite the user's providers and API tokens with defaults. This copies the broken file to `config.toml.broken-<unix-secs>` (mode `0o600`) first, so nothing is lost and the user can fix and restore it.
- **Calls**: [`backup_unloadable_config`](#fn-src-storage-config-rs-backup_unloadable_config-441), [`config_path`](#fn-src-storage-config-rs-config_path-279)
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-514), [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](../gui/index.html#fn-src-ui-window-rs-run_gui_self_test-604), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-6344)

<a id="fn-src-storage-config-rs-appconfig-save-412"></a>

#### `AppConfig::save` — `pub` ([L412–L418](../../../../src/hyprpilot/storage/config.rs.html#412))

```rust,ignore
pub fn save(&self) -> Result<()>
```

- **What it does**: Persists configuration/state for `save` on `AppConfig`; calls `config_dir`, `config_path`, `write_private_file`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-243), [`config_path`](#fn-src-storage-config-rs-config_path-279), [`write_private_file`](#fn-src-storage-config-rs-write_private_file-518)
- **Called by**: [`spawn_daemon_fetch`](../daemon/index.html#fn-src-daemon-rs-spawn_daemon_fetch-688), [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-739), [`show_settings_dialog`](../gui/index.html#fn-src-ui-settings-rs-show_settings_dialog-49), [`build_providers_page`](../gui/index.html#fn-src-ui-settings-rs-build_providers_page-483), [`build_portals_page`](../gui/index.html#fn-src-ui-settings-rs-build_portals_page-994), [`TuiConfig::load`](#fn-src-storage-config-rs-tuiconfig-load-314), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-361)

<a id="fn-src-storage-config-rs-appconfig-active_provider-420"></a>

#### `AppConfig::active_provider` — `pub` ([L420–L425](../../../../src/hyprpilot/storage/config.rs.html#420))

```rust,ignore
pub fn active_provider(&self) -> Option<&ProviderProfile>
```

- **What it does**: Executes `active provider` on `AppConfig`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::global_state`](../daemon/index.html#fn-src-daemon-rs-daemoncore-global_state-258), [`maybe_trigger_daemon_fetch`](../daemon/index.html#fn-src-daemon-rs-maybe_trigger_daemon_fetch-667), [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-739), [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1004), [`regenerate_in_daemon`](../daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-1133), [`NativeChatPane::sync_models_from_active_provider`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-886), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-6344)

<a id="fn-src-storage-config-rs-appconfig-effective_system_prompt-427"></a>

#### `AppConfig::effective_system_prompt` — `pub` ([L427–L436](../../../../src/hyprpilot/storage/config.rs.html#427))

```rust,ignore
pub fn effective_system_prompt(&self) -> Option<String>
```

- **What it does**: Executes `effective system prompt` on `AppConfig`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1004), [`regenerate_in_daemon`](../daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-1133), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-6344)

<a id="fn-src-storage-config-rs-backup_unloadable_config-441"></a>

#### `backup_unloadable_config` — `private` ([L441–L473](../../../../src/hyprpilot/storage/config.rs.html#441))

```rust,ignore
fn backup_unloadable_config(path: &Path, err: &anyhow::Error)
```

- **What it does**: Copies a config file that failed to load to `<name>.broken-<unix-secs>` before defaults are used, so a later save cannot destroy the only copy of the user's settings.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiConfig::load_or_recover`](#fn-src-storage-config-rs-tuiconfig-load_or_recover-340), [`AppConfig::load_or_recover`](#fn-src-storage-config-rs-appconfig-load_or_recover-402), [`[test] unloadable_config_is_backed_up_privately_before_defaults_are_used`](#fn-src-storage-config-rs-unloadable_config_is_backed_up_privately_before_defaults_are_used-572)

<a id="fn-src-storage-config-rs-write_atomic_file-475"></a>

#### `write_atomic_file` — `private` ([L475–L516](../../../../src/hyprpilot/storage/config.rs.html#475))

```rust,ignore
fn write_atomic_file(path: &Path, contents: &str, private: bool) -> Result<()>
```

- **What it does**: Executes `write atomic file`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiConfig::save`](#fn-src-storage-config-rs-tuiconfig-save-350), [`write_private_file`](#fn-src-storage-config-rs-write_private_file-518)

<a id="fn-src-storage-config-rs-write_private_file-518"></a>

#### `write_private_file` — `pub` ([L518–L520](../../../../src/hyprpilot/storage/config.rs.html#518))

```rust,ignore
pub fn write_private_file(path: &Path, contents: &str) -> Result<()>
```

- **What it does**: Executes `write private file`; calls `write_atomic_file`.
- **Calls**: [`write_atomic_file`](#fn-src-storage-config-rs-write_atomic_file-475)
- **Called by**: [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-412)

<a id="fn-src-storage-config-rs-format_hyprland_hotkey-524"></a>

#### `format_hyprland_hotkey` — `pub` ([L524–L545](../../../../src/hyprpilot/storage/config.rs.html#524))

```rust,ignore
pub fn format_hyprland_hotkey(raw: &str) -> (String, String)
```

- **What it does**: Normalizes a user hotkey like "Alt + Space" or "SUPER+SHIFT+A" into (ML4W Lua format, standard Hyprland conf format).
- **Calls**: *none (leaf)*
- **Called by**: [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-141), [`build_hotkey_selector_row`](../gui/index.html#fn-src-ui-settings-rs-build_hotkey_selector_row-1150), [`[test] hotkey_formatting_handles_common_variants`](#fn-src-storage-config-rs-hotkey_formatting_handles_common_variants-552), [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-570), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-594)

### Unit / Integration Tests

<a id="fn-src-storage-config-rs-hotkey_formatting_handles_common_variants-552"></a>
- **`hotkey_formatting_handles_common_variants`** ([L552–L569](../../../../src/hyprpilot/storage/config.rs.html#552)) — Automated test verifying: hotkey formatting handles common variants. Exercises: [`format_hyprland_hotkey`](#fn-src-storage-config-rs-format_hyprland_hotkey-524)
<a id="fn-src-storage-config-rs-unloadable_config_is_backed_up_privately_before_defaults_are_used-572"></a>
- **`unloadable_config_is_backed_up_privately_before_defaults_are_used`** ([L572–L601](../../../../src/hyprpilot/storage/config.rs.html#572)) — Automated test verifying: unloadable config is backed up privately before defaults are used. Exercises: [`backup_unloadable_config`](#fn-src-storage-config-rs-backup_unloadable_config-441)

<a id="file-src-storage-db-rs"></a>

## File: `src/storage/db.rs` (336 lines) — [View Full Source](../../../../src/hyprpilot/storage/db.rs.html)

### Data Structures, Enums & Constants

- **`struct ConversationSummary`** (`pub`, [L10–L16](../../../../src/hyprpilot/storage/db.rs.html#10))
  - *Fields*: `id: i64`, `title: String`, `provider_id: String`, `model: String`, `updated_at: String`
- **`struct ChatMessage`** (`pub`, [L19–L27](../../../../src/hyprpilot/storage/db.rs.html#19))
  - *Fields*: `id: i64`, `conversation_id: i64`, `role: String`, `content: String`, `model: Option<String>`, `stats_json: Option<String>`, `created_at: String`
- **`struct HistoryDb`** (`pub`, [L29–L31](../../../../src/hyprpilot/storage/db.rs.html#29))
  - *Fields*: `conn: Connection`

### Functions & Methods (with Call Graph)

<a id="fn-src-storage-db-rs-historydb-open_default-34"></a>

#### `HistoryDb::open_default` — `pub` ([L34–L38](../../../../src/hyprpilot/storage/db.rs.html#34))

```rust,ignore
pub fn open_default() -> Result<Self>
```

- **What it does**: Opens modal/resource for `open default` on `HistoryDb`; calls `data_dir`.
- **Calls**: [`data_dir`](#fn-src-storage-config-rs-data_dir-249)
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-514), [`NativeChatPane::new_with_sync`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-146), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-6344)

<a id="fn-src-storage-db-rs-historydb-open-40"></a>

#### `HistoryDb::open` — `pub` ([L40–L49](../../../../src/hyprpilot/storage/db.rs.html#40))

```rust,ignore
pub fn open(path: &Path) -> Result<Self>
```

- **What it does**: Opens modal/resource for `open` on `HistoryDb`; calls `HistoryDb::init_schema`.
- **Calls**: [`HistoryDb::init_schema`](#fn-src-storage-db-rs-historydb-init_schema-55)
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-historydb-db_path-51"></a>

#### `HistoryDb::db_path` — `pub` ([L51–L53](../../../../src/hyprpilot/storage/db.rs.html#51))

```rust,ignore
pub fn db_path() -> PathBuf
```

- **What it does**: Executes `db path` on `HistoryDb`; calls `data_dir`.
- **Calls**: [`data_dir`](#fn-src-storage-config-rs-data_dir-249)
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-historydb-init_schema-55"></a>

#### `HistoryDb::init_schema` — `private` ([L55–L101](../../../../src/hyprpilot/storage/db.rs.html#55))

```rust,ignore
fn init_schema(&self) -> Result<()>
```

- **What it does**: Executes `init schema` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`HistoryDb::open`](#fn-src-storage-db-rs-historydb-open-40)

<a id="fn-src-storage-db-rs-historydb-checkpoint_wal-103"></a>

#### `HistoryDb::checkpoint_wal` — `pub` ([L103–L105](../../../../src/hyprpilot/storage/db.rs.html#103))

```rust,ignore
pub fn checkpoint_wal(&self)
```

- **What it does**: Executes `checkpoint wal` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`trigger_daemon_shutdown`](../daemon/index.html#fn-src-daemon-rs-trigger_daemon_shutdown-486), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-514)

<a id="fn-src-storage-db-rs-historydb-create_conversation-107"></a>

#### `HistoryDb::create_conversation` — `pub` ([L107–L120](../../../../src/hyprpilot/storage/db.rs.html#107))

```rust,ignore
pub fn create_conversation( &self, title: &str, provider_id: &str, model: &str, ) -> Result<i64>
```

- **What it does**: Executes `create conversation` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1004), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-6344), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-303), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-221)

<a id="fn-src-storage-db-rs-historydb-get_conversation-122"></a>

#### `HistoryDb::get_conversation` — `pub` ([L122–L128](../../../../src/hyprpilot/storage/db.rs.html#122))

```rust,ignore
pub fn get_conversation(&self, id: i64) -> Result<Option<ConversationSummary>>
```

- **What it does**: Executes `get conversation` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::conversation_view`](../daemon/index.html#fn-src-daemon-rs-daemoncore-conversation_view-336), [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1004), [`regenerate_in_daemon`](../daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-1133), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-1221)

<a id="fn-src-storage-db-rs-historydb-update_conversation_meta-130"></a>

#### `HistoryDb::update_conversation_meta` — `pub` ([L130–L150](../../../../src/hyprpilot/storage/db.rs.html#130))

```rust,ignore
pub fn update_conversation_meta( &self, id: i64, title: Option<&str>, provider_id: &str, model: &str, ) -> Result<()>
```

- **What it does**: Executes `update conversation meta` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1004)

<a id="fn-src-storage-db-rs-historydb-add_message-152"></a>

#### `HistoryDb::add_message` — `pub` ([L152–L154](../../../../src/hyprpilot/storage/db.rs.html#152))

```rust,ignore
pub fn add_message(&self, conversation_id: i64, role: &str, content: &str) -> Result<i64>
```

- **What it does**: Executes `add message` on `HistoryDb`; calls `HistoryDb::add_message_with_meta`.
- **Calls**: [`HistoryDb::add_message_with_meta`](#fn-src-storage-db-rs-historydb-add_message_with_meta-156)
- **Called by**: [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-6344), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-303), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-221)

<a id="fn-src-storage-db-rs-historydb-add_message_with_meta-156"></a>

#### `HistoryDb::add_message_with_meta` — `pub` ([L156–L176](../../../../src/hyprpilot/storage/db.rs.html#156))

```rust,ignore
pub fn add_message_with_meta( &self, conversation_id: i64, role: &str, content: &str, model: Option<&str>, stats_json: Option<&str>, ) -> Result<i64>
```

- **What it does**: Executes `add message with meta` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1004), [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-1210), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-152), [`HistoryDb::upsert_regenerated_assistant`](#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-178)

<a id="fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-178"></a>

#### `HistoryDb::upsert_regenerated_assistant` — `pub` ([L178–L187](../../../../src/hyprpilot/storage/db.rs.html#178))

```rust,ignore
pub fn upsert_regenerated_assistant( &self, conversation_id: i64, content: &str, model: Option<&str>, stats_json: Option<&str>, ) -> Result<i64>
```

- **What it does**: Executes `upsert regenerated assistant` on `HistoryDb`; calls `HistoryDb::delete_last_message_if_role`, `HistoryDb::add_message_with_meta`.
- **Calls**: [`HistoryDb::delete_last_message_if_role`](#fn-src-storage-db-rs-historydb-delete_last_message_if_role-252), [`HistoryDb::add_message_with_meta`](#fn-src-storage-db-rs-historydb-add_message_with_meta-156)
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-1210)

<a id="fn-src-storage-db-rs-historydb-list_conversations-189"></a>

#### `HistoryDb::list_conversations` — `pub` ([L189–L219](../../../../src/hyprpilot/storage/db.rs.html#189))

```rust,ignore
pub fn list_conversations(&self, query: &str) -> Result<Vec<ConversationSummary>>
```

- **What it does**: Executes `list conversations` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::global_state`](../daemon/index.html#fn-src-daemon-rs-daemoncore-global_state-258), [`NativeChatPane::refresh_history`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1044), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-303)

<a id="fn-src-storage-db-rs-historydb-get_messages-221"></a>

#### `HistoryDb::get_messages` — `pub` ([L221–L244](../../../../src/hyprpilot/storage/db.rs.html#221))

```rust,ignore
pub fn get_messages(&self, conversation_id: i64) -> Result<Vec<ChatMessage>>
```

- **What it does**: Executes `get messages` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::conversation_view`](../daemon/index.html#fn-src-daemon-rs-daemoncore-conversation_view-336), [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1004), [`regenerate_in_daemon`](../daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-1133), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-1221), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-303), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-221)

<a id="fn-src-storage-db-rs-historydb-delete_conversation-246"></a>

#### `HistoryDb::delete_conversation` — `pub` ([L246–L250](../../../../src/hyprpilot/storage/db.rs.html#246))

```rust,ignore
pub fn delete_conversation(&self, id: i64) -> Result<()>
```

- **What it does**: Deletes persisted record for `delete conversation` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-739), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-303)

<a id="fn-src-storage-db-rs-historydb-delete_last_message_if_role-252"></a>

#### `HistoryDb::delete_last_message_if_role` — `pub` ([L252–L269](../../../../src/hyprpilot/storage/db.rs.html#252))

```rust,ignore
pub fn delete_last_message_if_role(&self, conversation_id: i64, role: &str) -> Result<bool>
```

- **What it does**: Deletes persisted record for `delete last message if role` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`HistoryDb::upsert_regenerated_assistant`](#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-178), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-303), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-221)

<a id="fn-src-storage-db-rs-map_summary-272"></a>

#### `map_summary` — `private` ([L272–L280](../../../../src/hyprpilot/storage/db.rs.html#272))

```rust,ignore
fn map_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<ConversationSummary>
```

- **What it does**: Executes `map summary`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-derive_title_from_prompt-282"></a>

#### `derive_title_from_prompt` — `pub` ([L282–L296](../../../../src/hyprpilot/storage/db.rs.html#282))

```rust,ignore
pub fn derive_title_from_prompt(prompt: &str) -> String
```

- **What it does**: Executes `derive title from prompt`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1004), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-6344)

### Unit / Integration Tests

<a id="fn-src-storage-db-rs-crud_and_search_work-303"></a>
- **`crud_and_search_work`** ([L303–L335](../../../../src/hyprpilot/storage/db.rs.html#303)) — Automated test verifying: crud and search work. Exercises: [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-107), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-152), [`HistoryDb::list_conversations`](#fn-src-storage-db-rs-historydb-list_conversations-189), [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-221), [`HistoryDb::delete_last_message_if_role`](#fn-src-storage-db-rs-historydb-delete_last_message_if_role-252), [`HistoryDb::delete_conversation`](#fn-src-storage-db-rs-historydb-delete_conversation-246)

<a id="file-src-hyprland-mod-rs"></a>

## File: `src/hyprland/mod.rs` (777 lines) — [View Full Source](../../../../src/hyprpilot/hyprland/mod.rs.html)

> Hyprland compositor integration, multi-monitor geometry clamping, and Kitty font-zoom preservation.

### Data Structures, Enums & Constants

- **`struct SavedGeometry`** (`pub`, [L17–L28](../../../../src/hyprpilot/hyprland/mod.rs.html#17))
  - *Fields*: `x: i32`, `y: i32`, `width: i32`, `height: i32`, `fullscreen: bool`, `font_size: Option<f64>`, `cell_height_px: Option<f64>`
- **`struct HyprClient`** (`private`, [L31–L45](../../../../src/hyprpilot/hyprland/mod.rs.html#31))
  - *Fields*: `address: String`, `class: String`, `initial_class: String`, `title: String`, `at: [i32; 2]`, `size: [i32; 2]`, `fullscreen: i32`, `workspace: HyprWorkspaceRef`
- **`struct HyprWorkspaceRef`** (`private`, [L48–L54](../../../../src/hyprpilot/hyprland/mod.rs.html#48))
  - *Fields*: `id: i64`, `name: String`
- **`struct HyprMonitor`** (`private`, [L158–L165](../../../../src/hyprpilot/hyprland/mod.rs.html#158))
  - *Fields*: `x: i32`, `y: i32`, `width: i32`, `height: i32`, `focused: bool`
- **`struct HyprClientSnapshot`** (`pub`, [L278–L281](../../../../src/hyprpilot/hyprland/mod.rs.html#278))
  - *Fields*: `address: String`, `fullscreen: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-hyprland-mod-rs-geometry_path-56"></a>

#### `geometry_path` — `private` ([L56–L58](../../../../src/hyprpilot/hyprland/mod.rs.html#56))

```rust,ignore
fn geometry_path(filename: &str) -> PathBuf
```

- **What it does**: Executes `geometry path`; calls `state_dir`.
- **Calls**: [`state_dir`](#fn-src-storage-config-rs-state_dir-255)
- **Called by**: [`load_geometry_file`](#fn-src-hyprland-mod-rs-load_geometry_file-64), [`save_geometry_file`](#fn-src-hyprland-mod-rs-save_geometry_file-73)

<a id="fn-src-hyprland-mod-rs-load_geometry-60"></a>

#### `load_geometry` — `pub` ([L60–L62](../../../../src/hyprpilot/hyprland/mod.rs.html#60))

```rust,ignore
pub fn load_geometry() -> Option<SavedGeometry>
```

- **What it does**: Loads persisted data for `load geometry`; calls `load_geometry_file`.
- **Calls**: [`load_geometry_file`](#fn-src-hyprland-mod-rs-load_geometry_file-64)
- **Called by**: [`snapshot_client_geometry`](#fn-src-hyprland-mod-rs-snapshot_client_geometry-237)

<a id="fn-src-hyprland-mod-rs-load_geometry_file-64"></a>

#### `load_geometry_file` — `pub` ([L64–L67](../../../../src/hyprpilot/hyprland/mod.rs.html#64))

```rust,ignore
pub fn load_geometry_file(filename: &str) -> Option<SavedGeometry>
```

- **What it does**: Loads persisted data for `load geometry file`; calls `geometry_path`.
- **Calls**: [`geometry_path`](#fn-src-hyprland-mod-rs-geometry_path-56)
- **Called by**: [`load_geometry`](#fn-src-hyprland-mod-rs-load_geometry-60), [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-314), [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364), [`launch_tui_terminal_detached`](#fn-src-hyprland-mod-rs-launch_tui_terminal_detached-512)

<a id="fn-src-hyprland-mod-rs-save_geometry-69"></a>

#### `save_geometry` — `pub` ([L69–L71](../../../../src/hyprpilot/hyprland/mod.rs.html#69))

```rust,ignore
pub fn save_geometry(geom: &SavedGeometry) -> Result<()>
```

- **What it does**: Persists configuration/state for `save geometry`; calls `save_geometry_file`.
- **Calls**: [`save_geometry_file`](#fn-src-hyprland-mod-rs-save_geometry_file-73)
- **Called by**: [`snapshot_and_save_geometry`](#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-266)

<a id="fn-src-hyprland-mod-rs-save_geometry_file-73"></a>

#### `save_geometry_file` — `pub` ([L73–L80](../../../../src/hyprpilot/hyprland/mod.rs.html#73))

```rust,ignore
pub fn save_geometry_file(filename: &str, geom: &SavedGeometry) -> Result<()>
```

- **What it does**: Persists configuration/state for `save geometry file`; calls `geometry_path`.
- **Calls**: [`geometry_path`](#fn-src-hyprland-mod-rs-geometry_path-56)
- **Called by**: [`save_geometry`](#fn-src-hyprland-mod-rs-save_geometry-69), [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364)

<a id="fn-src-hyprland-mod-rs-run_hyprctl-82"></a>

#### `run_hyprctl` — `private` ([L82–L101](../../../../src/hyprpilot/hyprland/mod.rs.html#82))

```rust,ignore
fn run_hyprctl(args: &[&str]) -> Result<String>
```

- **What it does**: Executes `run hyprctl`.
- **Calls**: *none (leaf)*
- **Called by**: [`dispatch_focus_address`](#fn-src-hyprland-mod-rs-dispatch_focus_address-107), [`dispatch_toggle_fullscreen`](#fn-src-hyprland-mod-rs-dispatch_toggle_fullscreen-117), [`dispatch_close_address`](#fn-src-hyprland-mod-rs-dispatch_close_address-128), [`find_client_by_class`](#fn-src-hyprland-mod-rs-find_client_by_class-138), [`fetch_monitors`](#fn-src-hyprland-mod-rs-fetch_monitors-167), [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-212), [`fetch_active_workspace_id`](#fn-src-hyprland-mod-rs-fetch_active_workspace_id-295), [`dispatch_move_to_workspace`](#fn-src-hyprland-mod-rs-dispatch_move_to_workspace-301), [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-624)

<a id="fn-src-hyprland-mod-rs-is_lua_config-103"></a>

#### `is_lua_config` — `private` ([L103–L105](../../../../src/hyprpilot/hyprland/mod.rs.html#103))

```rust,ignore
fn is_lua_config() -> bool
```

- **What it does**: Executes `is lua config`; calls `hypr_config_dir`.
- **Calls**: [`hypr_config_dir`](#fn-src-hyprland-mod-rs-hypr_config_dir-564)
- **Called by**: [`dispatch_focus_address`](#fn-src-hyprland-mod-rs-dispatch_focus_address-107), [`dispatch_toggle_fullscreen`](#fn-src-hyprland-mod-rs-dispatch_toggle_fullscreen-117), [`dispatch_close_address`](#fn-src-hyprland-mod-rs-dispatch_close_address-128), [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-212), [`dispatch_move_to_workspace`](#fn-src-hyprland-mod-rs-dispatch_move_to_workspace-301)

<a id="fn-src-hyprland-mod-rs-dispatch_focus_address-107"></a>

#### `dispatch_focus_address` — `private` ([L107–L115](../../../../src/hyprpilot/hyprland/mod.rs.html#107))

```rust,ignore
fn dispatch_focus_address(address: &str)
```

- **What it does**: Executes `dispatch focus address`; calls `is_lua_config`, `run_hyprctl`.
- **Calls**: [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-103), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-82)
- **Called by**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-314)

<a id="fn-src-hyprland-mod-rs-dispatch_toggle_fullscreen-117"></a>

#### `dispatch_toggle_fullscreen` — `private` ([L117–L126](../../../../src/hyprpilot/hyprland/mod.rs.html#117))

```rust,ignore
fn dispatch_toggle_fullscreen()
```

- **What it does**: Executes `dispatch toggle fullscreen`; calls `is_lua_config`, `run_hyprctl`.
- **Calls**: [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-103), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-82)
- **Called by**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-314)

<a id="fn-src-hyprland-mod-rs-dispatch_close_address-128"></a>

#### `dispatch_close_address` — `private` ([L128–L136](../../../../src/hyprpilot/hyprland/mod.rs.html#128))

```rust,ignore
fn dispatch_close_address(address: &str)
```

- **What it does**: Executes `dispatch close address`; calls `is_lua_config`, `run_hyprctl`.
- **Calls**: [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-103), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-82)
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364)

<a id="fn-src-hyprland-mod-rs-find_client_by_class-138"></a>

#### `find_client_by_class` — `private` ([L138–L151](../../../../src/hyprpilot/hyprland/mod.rs.html#138))

```rust,ignore
fn find_client_by_class(class_id: &str, preferred_title: Option<&str>) -> Result<Option<HyprClient>>
```

- **What it does**: Executes `find client by class`; calls `run_hyprctl`.
- **Calls**: [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-82)
- **Called by**: [`find_hyprpilot_client`](#fn-src-hyprland-mod-rs-find_hyprpilot_client-153), [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-314), [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364)

<a id="fn-src-hyprland-mod-rs-find_hyprpilot_client-153"></a>

#### `find_hyprpilot_client` — `private` ([L153–L155](../../../../src/hyprpilot/hyprland/mod.rs.html#153))

```rust,ignore
fn find_hyprpilot_client() -> Result<Option<HyprClient>>
```

- **What it does**: Executes `find hyprpilot client`; calls `find_client_by_class`.
- **Calls**: [`find_client_by_class`](#fn-src-hyprland-mod-rs-find_client_by_class-138)
- **Called by**: [`snapshot_and_save_geometry`](#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-266), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-348)

<a id="fn-src-hyprland-mod-rs-fetch_monitors-167"></a>

#### `fetch_monitors` — `private` ([L167–L172](../../../../src/hyprpilot/hyprland/mod.rs.html#167))

```rust,ignore
fn fetch_monitors() -> Vec<HyprMonitor>
```

- **What it does**: Asynchronously fetches `fetch monitors`; calls `run_hyprctl`.
- **Calls**: [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-82)
- **Called by**: [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-212)

<a id="fn-src-hyprland-mod-rs-clamp_geometry_to_monitor_bounds-174"></a>

#### `clamp_geometry_to_monitor_bounds` — `pub` ([L174–L210](../../../../src/hyprpilot/hyprland/mod.rs.html#174))

```rust,ignore
pub fn clamp_geometry_to_monitor_bounds( geom: &SavedGeometry, monitors: &[(i32, i32, i32, i32, bool)], ) -> SavedGeometry
```

- **What it does**: Clamps bounds for `clamp geometry to monitor bounds`.
- **Calls**: *none (leaf)*
- **Called by**: [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-212), [`[test] clamps_offscreen_geometry_to_focused_monitor`](#fn-src-hyprland-mod-rs-clamps_offscreen_geometry_to_focused_monitor-760)

<a id="fn-src-hyprland-mod-rs-apply_geometry_to_address-212"></a>

#### `apply_geometry_to_address` — `private` ([L212–L235](../../../../src/hyprpilot/hyprland/mod.rs.html#212))

```rust,ignore
fn apply_geometry_to_address(address: &str, geom: &SavedGeometry)
```

- **What it does**: Executes `apply geometry to address`; calls `fetch_monitors`, `clamp_geometry_to_monitor_bounds`, `is_lua_config`, `run_hyprctl`.
- **Calls**: [`fetch_monitors`](#fn-src-hyprland-mod-rs-fetch_monitors-167), [`clamp_geometry_to_monitor_bounds`](#fn-src-hyprland-mod-rs-clamp_geometry_to_monitor_bounds-174), [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-103), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-82)
- **Called by**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-314)

<a id="fn-src-hyprland-mod-rs-snapshot_client_geometry-237"></a>

#### `snapshot_client_geometry` — `private` ([L237–L255](../../../../src/hyprpilot/hyprland/mod.rs.html#237))

```rust,ignore
fn snapshot_client_geometry(client: &HyprClient) -> SavedGeometry
```

- **What it does**: Executes `snapshot client geometry`; calls `load_geometry`.
- **Calls**: [`load_geometry`](#fn-src-hyprland-mod-rs-load_geometry-60)
- **Called by**: [`snapshot_and_save_geometry`](#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-266), [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364)

<a id="fn-src-hyprland-mod-rs-send_ipc_command-257"></a>

#### `send_ipc_command` — `pub` ([L257–L264](../../../../src/hyprpilot/hyprland/mod.rs.html#257))

```rust,ignore
pub fn send_ipc_command(cmd: &str) -> bool
```

- **What it does**: Serializes and transmits `send ipc command`; calls `socket_path`.
- **Calls**: [`socket_path`](#fn-src-storage-config-rs-socket_path-261)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-19), [`hide_window`](#fn-src-hyprland-mod-rs-hide_window-283), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-348)

<a id="fn-src-hyprland-mod-rs-snapshot_and_save_geometry-266"></a>

#### `snapshot_and_save_geometry` — `pub` ([L266–L276](../../../../src/hyprpilot/hyprland/mod.rs.html#266))

```rust,ignore
pub fn snapshot_and_save_geometry() -> Result<Option<HyprClientSnapshot>>
```

- **What it does**: Executes `snapshot and save geometry`; calls `find_hyprpilot_client`, `snapshot_client_geometry`, `save_geometry`.
- **Calls**: [`find_hyprpilot_client`](#fn-src-hyprland-mod-rs-find_hyprpilot_client-153), [`snapshot_client_geometry`](#fn-src-hyprland-mod-rs-snapshot_client_geometry-237), [`save_geometry`](#fn-src-hyprland-mod-rs-save_geometry-69)
- **Called by**: [`hide_to_background`](../gui/index.html#fn-src-ui-window-rs-hide_to_background-514), [`hide_window`](#fn-src-hyprland-mod-rs-hide_window-283), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-348)

<a id="fn-src-hyprland-mod-rs-hide_window-283"></a>

#### `hide_window` — `pub` ([L283–L289](../../../../src/hyprpilot/hyprland/mod.rs.html#283))

```rust,ignore
pub fn hide_window() -> Result<()>
```

- **What it does**: Executes `hide window`; calls `snapshot_and_save_geometry`, `send_ipc_command`.
- **Calls**: [`snapshot_and_save_geometry`](#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-266), [`send_ipc_command`](#fn-src-hyprland-mod-rs-send_ipc_command-257)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-19)

<a id="fn-src-hyprland-mod-rs-restore_geometry_when_mapped-291"></a>

#### `restore_geometry_when_mapped` — `pub` ([L291–L293](../../../../src/hyprpilot/hyprland/mod.rs.html#291))

```rust,ignore
pub fn restore_geometry_when_mapped()
```

- **What it does**: Executes `restore geometry when mapped`; calls `restore_geometry_for`.
- **Calls**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-314)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-19), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-348)

<a id="fn-src-hyprland-mod-rs-fetch_active_workspace_id-295"></a>

#### `fetch_active_workspace_id` — `private` ([L295–L299](../../../../src/hyprpilot/hyprland/mod.rs.html#295))

```rust,ignore
fn fetch_active_workspace_id() -> Option<i64>
```

- **What it does**: Asynchronously fetches `fetch active workspace id`; calls `run_hyprctl`.
- **Calls**: [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-82)
- **Called by**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-314)

<a id="fn-src-hyprland-mod-rs-dispatch_move_to_workspace-301"></a>

#### `dispatch_move_to_workspace` — `private` ([L301–L312](../../../../src/hyprpilot/hyprland/mod.rs.html#301))

```rust,ignore
fn dispatch_move_to_workspace(address: &str, ws_id: i64)
```

- **What it does**: Executes `dispatch move to workspace`; calls `is_lua_config`, `run_hyprctl`.
- **Calls**: [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-103), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-82)
- **Called by**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-314)

<a id="fn-src-hyprland-mod-rs-restore_geometry_for-314"></a>

#### `restore_geometry_for` — `private` ([L314–L346](../../../../src/hyprpilot/hyprland/mod.rs.html#314))

```rust,ignore
fn restore_geometry_for(class_id: &str, preferred_title: Option<&str>, geom_file: &str)
```

- **What it does**: Executes `restore geometry for`; calls `load_geometry_file`, `fetch_active_workspace_id`, `find_client_by_class`, `dispatch_move_to_workspace`.
- **Calls**: [`load_geometry_file`](#fn-src-hyprland-mod-rs-load_geometry_file-64), [`fetch_active_workspace_id`](#fn-src-hyprland-mod-rs-fetch_active_workspace_id-295), [`find_client_by_class`](#fn-src-hyprland-mod-rs-find_client_by_class-138), [`dispatch_move_to_workspace`](#fn-src-hyprland-mod-rs-dispatch_move_to_workspace-301), [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-212), [`dispatch_focus_address`](#fn-src-hyprland-mod-rs-dispatch_focus_address-107), [`dispatch_toggle_fullscreen`](#fn-src-hyprland-mod-rs-dispatch_toggle_fullscreen-117)
- **Called by**: [`restore_geometry_when_mapped`](#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-291), [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364)

<a id="fn-src-hyprland-mod-rs-toggle_or_launch-348"></a>

#### `toggle_or_launch` — `pub` ([L348–L362](../../../../src/hyprpilot/hyprland/mod.rs.html#348))

```rust,ignore
pub fn toggle_or_launch() -> Result<()>
```

- **What it does**: Toggles state for `toggle or launch`; calls `find_hyprpilot_client`, `snapshot_and_save_geometry`, `send_ipc_command`, `launch_hyprpilot_detached`.
- **Calls**: [`find_hyprpilot_client`](#fn-src-hyprland-mod-rs-find_hyprpilot_client-153), [`snapshot_and_save_geometry`](#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-266), [`send_ipc_command`](#fn-src-hyprland-mod-rs-send_ipc_command-257), [`launch_hyprpilot_detached`](#fn-src-hyprland-mod-rs-launch_hyprpilot_detached-487), [`restore_geometry_when_mapped`](#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-291)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-19)

<a id="fn-src-hyprland-mod-rs-toggle_tui_or_launch-364"></a>

#### `toggle_tui_or_launch` — `pub` ([L364–L421](../../../../src/hyprpilot/hyprland/mod.rs.html#364))

```rust,ignore
pub fn toggle_tui_or_launch() -> Result<()>
```

- **What it does**: Toggles state for `toggle tui or launch`; calls `find_client_by_class`, `snapshot_client_geometry`, `load_geometry_file`, `read_kitty_lines`.
- **Calls**: [`find_client_by_class`](#fn-src-hyprland-mod-rs-find_client_by_class-138), [`snapshot_client_geometry`](#fn-src-hyprland-mod-rs-snapshot_client_geometry-237), [`load_geometry_file`](#fn-src-hyprland-mod-rs-load_geometry_file-64), [`read_kitty_lines`](#fn-src-hyprland-mod-rs-read_kitty_lines-429), [`compute_zoomed_font_size`](#fn-src-hyprland-mod-rs-compute_zoomed_font_size-474), [`save_geometry_file`](#fn-src-hyprland-mod-rs-save_geometry_file-73), [`dispatch_close_address`](#fn-src-hyprland-mod-rs-dispatch_close_address-128), [`kitty_socket_path`](#fn-src-hyprland-mod-rs-kitty_socket_path-423), [`launch_tui_terminal_detached`](#fn-src-hyprland-mod-rs-launch_tui_terminal_detached-512), [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-314), [`default_kitty_font_size`](#fn-src-hyprland-mod-rs-default_kitty_font_size-455)
- **Called by**: [`src/bin/hyprpilot-toggle.rs::main`](#fn-src-bin-hyprpilot-toggle-rs-main-3)

<a id="fn-src-hyprland-mod-rs-kitty_socket_path-423"></a>

#### `kitty_socket_path` — `private` ([L423–L427](../../../../src/hyprpilot/hyprland/mod.rs.html#423))

```rust,ignore
fn kitty_socket_path() -> PathBuf
```

- **What it does**: Executes `kitty socket path`.
- **Calls**: *none (leaf)*
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364), [`read_kitty_lines`](#fn-src-hyprland-mod-rs-read_kitty_lines-429), [`launch_tui_terminal_detached`](#fn-src-hyprland-mod-rs-launch_tui_terminal_detached-512)

<a id="fn-src-hyprland-mod-rs-read_kitty_lines-429"></a>

#### `read_kitty_lines` — `private` ([L429–L453](../../../../src/hyprpilot/hyprland/mod.rs.html#429))

```rust,ignore
fn read_kitty_lines() -> Option<u32>
```

- **What it does**: Executes `read kitty lines`; calls `kitty_socket_path`.
- **Calls**: [`kitty_socket_path`](#fn-src-hyprland-mod-rs-kitty_socket_path-423)
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364)

<a id="fn-src-hyprland-mod-rs-default_kitty_font_size-455"></a>

#### `default_kitty_font_size` — `private` ([L455–L472](../../../../src/hyprpilot/hyprland/mod.rs.html#455))

```rust,ignore
fn default_kitty_font_size() -> f64
```

- **What it does**: Executes `default kitty font size`; calls `config_dir`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-243)
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364)

<a id="fn-src-hyprland-mod-rs-compute_zoomed_font_size-474"></a>

#### `compute_zoomed_font_size` — `pub` ([L474–L477](../../../../src/hyprpilot/hyprland/mod.rs.html#474))

```rust,ignore
pub fn compute_zoomed_font_size(prev_font: f64, prev_cell_h: f64, cur_cell_h: f64) -> f64
```

- **What it does**: Executes `compute zoomed font size`.
- **Calls**: *none (leaf)*
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364), [`[test] zoom_font_size_scales_and_rounds_cleanly`](#fn-src-hyprland-mod-rs-zoom_font_size_scales_and_rounds_cleanly-749)

<a id="fn-src-hyprland-mod-rs-resolve_sibling_bin-479"></a>

#### `resolve_sibling_bin` — `private` ([L479–L485](../../../../src/hyprpilot/hyprland/mod.rs.html#479))

```rust,ignore
fn resolve_sibling_bin(name: &str) -> PathBuf
```

- **What it does**: Executes `resolve sibling bin`.
- **Calls**: *none (leaf)*
- **Called by**: [`launch_hyprpilot_detached`](#fn-src-hyprland-mod-rs-launch_hyprpilot_detached-487), [`launch_tui_terminal_detached`](#fn-src-hyprland-mod-rs-launch_tui_terminal_detached-512), [`install_desktop_entries`](#fn-src-hyprland-mod-rs-install_desktop_entries-659)

<a id="fn-src-hyprland-mod-rs-launch_hyprpilot_detached-487"></a>

#### `launch_hyprpilot_detached` — `private` ([L487–L501](../../../../src/hyprpilot/hyprland/mod.rs.html#487))

```rust,ignore
fn launch_hyprpilot_detached() -> Result<()>
```

- **What it does**: Executes `launch hyprpilot detached`; calls `resolve_sibling_bin`.
- **Calls**: [`resolve_sibling_bin`](#fn-src-hyprland-mod-rs-resolve_sibling_bin-479)
- **Called by**: [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-348)

<a id="fn-src-hyprland-mod-rs-command_exists-503"></a>

#### `command_exists` — `private` ([L503–L510](../../../../src/hyprpilot/hyprland/mod.rs.html#503))

```rust,ignore
fn command_exists(bin: &str) -> bool
```

- **What it does**: Executes `command exists`.
- **Calls**: *none (leaf)*
- **Called by**: [`launch_tui_terminal_detached`](#fn-src-hyprland-mod-rs-launch_tui_terminal_detached-512)

<a id="fn-src-hyprland-mod-rs-launch_tui_terminal_detached-512"></a>

#### `launch_tui_terminal_detached` — `private` ([L512–L562](../../../../src/hyprpilot/hyprland/mod.rs.html#512))

```rust,ignore
fn launch_tui_terminal_detached() -> Result<()>
```

- **What it does**: Executes `launch tui terminal detached`; calls `resolve_sibling_bin`, `command_exists`, `kitty_socket_path`, `load_geometry_file`.
- **Calls**: [`resolve_sibling_bin`](#fn-src-hyprland-mod-rs-resolve_sibling_bin-479), [`command_exists`](#fn-src-hyprland-mod-rs-command_exists-503), [`kitty_socket_path`](#fn-src-hyprland-mod-rs-kitty_socket_path-423), [`load_geometry_file`](#fn-src-hyprland-mod-rs-load_geometry_file-64)
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364)

<a id="fn-src-hyprland-mod-rs-hypr_config_dir-564"></a>

#### `hypr_config_dir` — `pub` ([L564–L568](../../../../src/hyprpilot/hyprland/mod.rs.html#564))

```rust,ignore
pub fn hypr_config_dir() -> PathBuf
```

- **What it does**: Executes `hypr config dir`; calls `config_dir`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-243)
- **Called by**: [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-103), [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-624)

<a id="fn-src-hyprland-mod-rs-render_hyprland_lua-570"></a>

#### `render_hyprland_lua` — `pub` ([L570–L592](../../../../src/hyprpilot/hyprland/mod.rs.html#570))

```rust,ignore
pub fn render_hyprland_lua(toggle_hotkey: &str, tui_hotkey: &str, toggle_cmd: &str) -> String
```

- **What it does**: Renders `render hyprland lua`; calls `format_hyprland_hotkey`.
- **Calls**: [`format_hyprland_hotkey`](#fn-src-storage-config-rs-format_hyprland_hotkey-524)
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-624), [`[test] rendered_configs_use_custom_hotkey`](#fn-src-hyprland-mod-rs-rendered_configs_use_custom_hotkey-720), [`[test] swapped_hotkeys_render_distinct_gui_and_tui_binds`](#fn-tests-behavior_integration-rs-swapped_hotkeys_render_distinct_gui_and_tui_binds-299)

<a id="fn-src-hyprland-mod-rs-render_hyprland_conf-594"></a>

#### `render_hyprland_conf` — `pub` ([L594–L608](../../../../src/hyprpilot/hyprland/mod.rs.html#594))

```rust,ignore
pub fn render_hyprland_conf(toggle_hotkey: &str, tui_hotkey: &str, toggle_cmd: &str) -> String
```

- **What it does**: Renders `render hyprland conf`; calls `format_hyprland_hotkey`.
- **Calls**: [`format_hyprland_hotkey`](#fn-src-storage-config-rs-format_hyprland_hotkey-524)
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-624), [`[test] rendered_configs_use_custom_hotkey`](#fn-src-hyprland-mod-rs-rendered_configs_use_custom_hotkey-720), [`[test] swapped_hotkeys_render_distinct_gui_and_tui_binds`](#fn-tests-behavior_integration-rs-swapped_hotkeys_render_distinct_gui_and_tui_binds-299)

<a id="fn-src-hyprland-mod-rs-resolve_toggle_command-610"></a>

#### `resolve_toggle_command` — `private` ([L610–L620](../../../../src/hyprpilot/hyprland/mod.rs.html#610))

```rust,ignore
fn resolve_toggle_command() -> String
```

- **What it does**: Executes `resolve toggle command`.
- **Calls**: *none (leaf)*
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-624)

<a id="fn-src-hyprland-mod-rs-sync_hyprland_config-624"></a>

#### `sync_hyprland_config` — `pub` ([L624–L657](../../../../src/hyprpilot/hyprland/mod.rs.html#624))

```rust,ignore
pub fn sync_hyprland_config(cfg: &AppConfig, reload_hyprland: bool) -> Result<PathBuf>
```

- **What it does**: Writes ~/.config/hypr/hyprpilot.lua & hyprpilot.conf, ensures ML4W custom.lua (or hyprland.conf fallback) sources it, and optionally reloads Hyprland.
- **Calls**: [`hypr_config_dir`](#fn-src-hyprland-mod-rs-hypr_config_dir-564), [`resolve_toggle_command`](#fn-src-hyprland-mod-rs-resolve_toggle_command-610), [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-570), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-594), [`ensure_line_in_file`](#fn-src-hyprland-mod-rs-ensure_line_in_file-696), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-82), [`install_desktop_entries`](#fn-src-hyprland-mod-rs-install_desktop_entries-659)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-19), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-141)

<a id="fn-src-hyprland-mod-rs-install_desktop_entries-659"></a>

#### `install_desktop_entries` — `private` ([L659–L694](../../../../src/hyprpilot/hyprland/mod.rs.html#659))

```rust,ignore
fn install_desktop_entries() -> Result<()>
```

- **What it does**: Executes `install desktop entries`; calls `resolve_sibling_bin`.
- **Calls**: [`resolve_sibling_bin`](#fn-src-hyprland-mod-rs-resolve_sibling_bin-479)
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-624)

<a id="fn-src-hyprland-mod-rs-ensure_line_in_file-696"></a>

#### `ensure_line_in_file` — `private` ([L696–L713](../../../../src/hyprpilot/hyprland/mod.rs.html#696))

```rust,ignore
fn ensure_line_in_file(path: &Path, line: &str) -> Result<()>
```

- **What it does**: Executes `ensure line in file`.
- **Calls**: *none (leaf)*
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-624)

### Unit / Integration Tests

<a id="fn-src-hyprland-mod-rs-rendered_configs_use_custom_hotkey-720"></a>
- **`rendered_configs_use_custom_hotkey`** ([L720–L731](../../../../src/hyprpilot/hyprland/mod.rs.html#720)) — Automated test verifying: rendered configs use custom hotkey. Exercises: [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-570), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-594)
<a id="fn-src-hyprland-mod-rs-parses_special_workspace_without_id-734"></a>
- **`parses_special_workspace_without_id`** ([L734–L746](../../../../src/hyprpilot/hyprland/mod.rs.html#734)) — Automated test verifying: parses special workspace without id. Exercises: *self-contained*
<a id="fn-src-hyprland-mod-rs-zoom_font_size_scales_and_rounds_cleanly-749"></a>
- **`zoom_font_size_scales_and_rounds_cleanly`** ([L749–L757](../../../../src/hyprpilot/hyprland/mod.rs.html#749)) — Automated test verifying: zoom font size scales and rounds cleanly. Exercises: [`compute_zoomed_font_size`](#fn-src-hyprland-mod-rs-compute_zoomed_font_size-474)
<a id="fn-src-hyprland-mod-rs-clamps_offscreen_geometry_to_focused_monitor-760"></a>
- **`clamps_offscreen_geometry_to_focused_monitor`** ([L760–L776](../../../../src/hyprpilot/hyprland/mod.rs.html#760)) — Automated test verifying: clamps offscreen geometry to focused monitor. Exercises: [`clamp_geometry_to_monitor_bounds`](#fn-src-hyprland-mod-rs-clamp_geometry_to_monitor_bounds-174)

<a id="file-src-bin-hyprpilot-toggle-rs"></a>

## File: `src/bin/hyprpilot-toggle.rs` (15 lines) — [View Full Source](../../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-toggle-rs-main-3"></a>

#### `main` — `private` ([L3–L15](../../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `toggle_tui_or_launch`, `toggle_or_launch`.
- **Calls**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-348)
- **Called by**: *entry point / closure / external*

<a id="file-tests-behavior_integration-rs"></a>

## File: `tests/behavior_integration.rs` (307 lines) — [View Full Source](../../../../src/hyprpilot_tests/behavior_integration.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-tests-behavior_integration-rs-spawn_mock_server-15"></a>

#### `spawn_mock_server` — `private` ([L15–L51](../../../../src/hyprpilot_tests/behavior_integration.rs.html#15))

```rust,ignore
async fn spawn_mock_server(routes: Vec<(&'static str, &'static str, String)>) -> String
```

- **What it does**: Spawns background async/OS task for `spawn mock server`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] openai_models_discovery_and_sse_streaming_end_to_end`](#fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-54), [`[test] gemini_and_anthropic_sse_streaming_end_to_end`](#fn-tests-behavior_integration-rs-gemini_and_anthropic_sse_streaming_end_to_end-125)

<a id="fn-tests-behavior_integration-rs-strip_ansi-281"></a>

#### `strip_ansi` — `private` ([L281–L296](../../../../src/hyprpilot_tests/behavior_integration.rs.html#281))

```rust,ignore
fn strip_ansi(s: &str) -> String
```

- **What it does**: Executes `strip ansi`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-221), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250)

### Unit / Integration Tests

<a id="fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-54"></a>
- **`openai_models_discovery_and_sse_streaming_end_to_end`** ([L54–L122](../../../../src/hyprpilot_tests/behavior_integration.rs.html#54)) — Automated test verifying: openai models discovery and sse streaming end to end. Exercises: [`spawn_mock_server`](#fn-tests-behavior_integration-rs-spawn_mock_server-15), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-115)
<a id="fn-tests-behavior_integration-rs-gemini_and_anthropic_sse_streaming_end_to_end-125"></a>
- **`gemini_and_anthropic_sse_streaming_end_to_end`** ([L125–L218](../../../../src/hyprpilot_tests/behavior_integration.rs.html#125)) — Automated test verifying: gemini and anthropic sse streaming end to end. Exercises: [`spawn_mock_server`](#fn-tests-behavior_integration-rs-spawn_mock_server-15), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-115)
<a id="fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-221"></a>
- **`chat_history_regenerate_and_markdown_pipeline`** ([L221–L247](../../../../src/hyprpilot_tests/behavior_integration.rs.html#221)) — Automated test verifying: chat history regenerate and markdown pipeline. Exercises: [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-107), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-152), [`HistoryDb::delete_last_message_if_role`](#fn-src-storage-db-rs-historydb-delete_last_message_if_role-252), [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-221), [`parse_markdown_blocks`](../gui/index.html#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-30), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-68), [`strip_ansi`](#fn-tests-behavior_integration-rs-strip_ansi-281)
<a id="fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250"></a>
- **`preview_engine_detects_formats_and_renders_html_and_svg`** ([L250–L279](../../../../src/hyprpilot_tests/behavior_integration.rs.html#250)) — Automated test verifying: preview engine detects formats and renders html and svg. Exercises: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-173), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-184), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-68), [`strip_ansi`](#fn-tests-behavior_integration-rs-strip_ansi-281), [`parse_pdfinfo_output`](../ai_and_preview/index.html#fn-src-preview-rs-parse_pdfinfo_output-63)
<a id="fn-tests-behavior_integration-rs-swapped_hotkeys_render_distinct_gui_and_tui_binds-299"></a>
- **`swapped_hotkeys_render_distinct_gui_and_tui_binds`** ([L299–L307](../../../../src/hyprpilot_tests/behavior_integration.rs.html#299)) — Automated test verifying: swapped hotkeys render distinct gui and tui binds. Exercises: [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-570), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-594)

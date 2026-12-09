# Code Reference: Storage, Config, Hyprland Integration & Tests

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/lib.rs`](#file-src-lib-rs) ([src](../../../../src/hyprpilot/lib.rs.html)) | 32 | 4 | 0 | 0 |
| [`src/storage/mod.rs`](#file-src-storage-mod-rs) ([src](../../../../src/hyprpilot/storage/mod.rs.html)) | 4 | 0 | 0 | 0 |
| [`src/storage/config.rs`](#file-src-storage-config-rs) ([src](../../../../src/hyprpilot/storage/config.rs.html)) | 687 | 15 | 29 | 3 |
| [`src/storage/db.rs`](#file-src-storage-db-rs) ([src](../../../../src/hyprpilot/storage/db.rs.html)) | 460 | 3 | 20 | 2 |
| [`src/hyprland/mod.rs`](#file-src-hyprland-mod-rs) ([src](../../../../src/hyprpilot/hyprland/mod.rs.html)) | 859 | 6 | 43 | 5 |
| [`src/bin/hyprpilot-toggle.rs`](#file-src-bin-hyprpilot-toggle-rs) ([src](../../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html)) | 29 | 0 | 1 | 0 |
| [`tests/behavior_integration.rs`](#file-tests-behavior_integration-rs) ([src](../../../../src/hyprpilot_tests/behavior_integration.rs.html)) | 310 | 0 | 2 | 5 |

<a id="file-src-lib-rs"></a>

## File: `src/lib.rs` (32 lines) — [View Full Source](../../../../src/hyprpilot/lib.rs.html)

> # HyprPilot (`hyprpilot`) A dual-frontend (GTK4/Libadwaita GUI + Ratatui TUI) AI assistant and multi-format preview engine built for Arch Linux and Hyprland around a shared multi-chat session daemon (`daemon`). - **Start with the Maintainer Manual**: see `manual` (compiled from `docs/manual/*.md`) for C4 architecture diagrams, sequence diagrams, ADRs, wire protocol schemas, and runbooks. - **Core Subsystems**: - `daemon`: Unified background session hub (`hyprpilotd`), concurrent per-chat streams, `BUILD_ID` handshake - `ai`: OpenAI-compatible, Anthropic, and Gemini SSE streaming clients + token/latency telemetry - `storage`: SQLite WAL chat persistence (`HistoryDb`) and XDG config (`AppConfig`, `TuiConfig`) - `hyprland`: Hyprland Lua/`.conf` sync, multi-monitor geometry clamping, Kitty font-zoom preservation - `ui`: GTK4/Libadwaita window shell, `NativeChatPane`, `PreviewPane`, `WebPortalPane`, `settings` - `preview` & `markdown`: Format detection, Poppler PDF helpers, HTML/SVG helpers, Ratatui/ANSI Markdown

### Data Structures, Enums & Constants

- **`const APP_ID`** (`pub`, [L29–L29](../../../../src/hyprpilot/lib.rs.html#29))
- **`const TUI_APP_ID`** (`pub`, [L30–L30](../../../../src/hyprpilot/lib.rs.html#30))
- **`const APP_NAME`** (`pub`, [L31–L31](../../../../src/hyprpilot/lib.rs.html#31))
- **`const APP_VERSION`** (`pub`, [L32–L32](../../../../src/hyprpilot/lib.rs.html#32))

<a id="file-src-storage-mod-rs"></a>

## File: `src/storage/mod.rs` (4 lines) — [View Full Source](../../../../src/hyprpilot/storage/mod.rs.html)

> Persistent storage: XDG config files (`config.toml`, `tui.toml`) and SQLite WAL history (`history.db`).

<a id="file-src-storage-config-rs"></a>

## File: `src/storage/config.rs` (687 lines) — [View Full Source](../../../../src/hyprpilot/storage/config.rs.html)

### Data Structures, Enums & Constants

- **`const DEFAULT_TOGGLE_HOTKEY`** (`pub`, [L10–L10](../../../../src/hyprpilot/storage/config.rs.html#10))
- **`const DEFAULT_TUI_TOGGLE_HOTKEY`** (`pub`, [L11–L11](../../../../src/hyprpilot/storage/config.rs.html#11))
- **`const LINUX_QUICK_SYSTEM_PROMPT`** (`pub`, [L13–L13](../../../../src/hyprpilot/storage/config.rs.html#13))
- **`enum ProviderKind`** (`pub`, [L20–L24](../../../../src/hyprpilot/storage/config.rs.html#20))
  - *Variants*: `OpenAiCompatible`, `Anthropic`, `Gemini`
- **`enum AuthMode`** (`pub`, [L28–L33](../../../../src/hyprpilot/storage/config.rs.html#28))
  - *Variants*: `ApiKey`, `BearerToken`, `CustomHeaders`, `None`
- **`struct ProviderProfile`** (`pub`, [L44–L61](../../../../src/hyprpilot/storage/config.rs.html#44))
  - *Fields*: `id: String`, `name: String`, `kind: ProviderKind`, `auth_mode: AuthMode`, `base_url: String`, `model: String`, `available_models: Vec<String>`, `token: String`, `extra_headers: BTreeMap<String, String>`, `max_output_tokens: Option<u32>`
- **`const DEFAULT_MAX_OUTPUT_TOKENS`** (`pub`, [L64–L64](../../../../src/hyprpilot/storage/config.rs.html#64))
  - *Purpose*: Default output cap for providers that require `max_tokens` (Anthropic).
- **`struct PortalEntry`** (`pub`, [L67–L71](../../../../src/hyprpilot/storage/config.rs.html#67))
  - *Fields*: `id: String`, `name: String`, `url: String`
- **`struct TuiKeybinds`** (`pub`, [L75–L85](../../../../src/hyprpilot/storage/config.rs.html#75))
  - *Fields*: `toggle_preview: String`, `swap_side: String`, `copy_section: String`, `search: String`, `command: String`, `help: String`, `focus_left: String`, `focus_right: String`, `new_chat: String`
- **`struct AppConfig`** (`pub`, [L105–L120](../../../../src/hyprpilot/storage/config.rs.html#105))
  - *Fields*: `toggle_hotkey: String`, `tui_toggle_hotkey: String`, `default_view: String`, `active_provider_id: String`, `active_portal_id: String`, `linux_quick_mode: bool`, `hide_on_escape: bool`, `theme_mode: String`, `tui_preview_side: String`, `tui_pane_ratios: [u16; 3]`, `tui_keybinds: TuiKeybinds`, `custom_system_prompt: String`, `providers: Vec<ProviderProfile>`, `portals: Vec<PortalEntry>`
- **`const DEFAULT_ANTHROPIC_MODEL`** (`pub`, [L145–L145](../../../../src/hyprpilot/storage/config.rs.html#145))
  - *Purpose*: Fallback model IDs, used for the seeded providers and for a provider whose `model` is blank. "Fetch models" in Settings replaces them with the provider's live list.
- **`const DEFAULT_GEMINI_MODEL`** (`pub`, [L146–L146](../../../../src/hyprpilot/storage/config.rs.html#146))
- **`const DEFAULT_OPENAI_MODEL`** (`pub`, [L147–L147](../../../../src/hyprpilot/storage/config.rs.html#147))
- **`struct TuiConfig`** (`pub`, [L311–L322](../../../../src/hyprpilot/storage/config.rs.html#311))
  - *Fields*: `preview_side: String`, `auto_preview_md: bool`, `zen_mode: bool`, `pane_ratios: [u16; 3]`, `start_mode: String`, `show_tips: bool`, `keybinds: TuiKeybinds`, `layouts: BTreeMap<String, LayoutPreset>`
- **`struct LayoutPreset`** (`pub`, [L326–L330](../../../../src/hyprpilot/storage/config.rs.html#326))
  - *Purpose*: A saved TUI arrangement: pane split, preview side and Zen mode.
  - *Fields*: `pane_ratios: [u16; 3]`, `preview_side: String`, `zen_mode: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-storage-config-rs-authmode-requires_token-38"></a>

#### `AuthMode::requires_token` — `pub` ([L38–L40](../../../../src/hyprpilot/storage/config.rs.html#38))

```rust,ignore
pub fn requires_token(&self) -> bool
```

- **What it does**: `ApiKey` / `BearerToken` cannot work without a token; `CustomHeaders` carries its credentials in `extra_headers` and `None` needs none.
- **Calls**: *none (leaf)*
- **Called by**: [`maybe_trigger_daemon_fetch`](../daemon/index.html#fn-src-daemon-rs-maybe_trigger_daemon_fetch-783), [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-856), [`build_providers_page`](../gui/index.html#fn-src-ui-settings-rs-build_providers_page-711), [`stream`](../ai_and_preview/index.html#fn-src-ai-gemini-rs-stream-12)

<a id="fn-src-storage-config-rs-tuikeybinds-default-88"></a>

#### `TuiKeybinds::default` — `private` ([L88–L100](../../../../src/hyprpilot/storage/config.rs.html#88))

```rust,ignore
fn default() -> Self
```

- **What it does**: Executes `default` on `TuiKeybinds`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-appconfig-default-123"></a>

#### `AppConfig::default` — `private` ([L123–L140](../../../../src/hyprpilot/storage/config.rs.html#123))

```rust,ignore
fn default() -> Self
```

- **What it does**: Executes `default` on `AppConfig`; calls `default_providers`, `default_portals`.
- **Calls**: [`default_providers`](#fn-src-storage-config-rs-default_providers-149), [`default_portals`](#fn-src-storage-config-rs-default_portals-235)
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-default_providers-149"></a>

#### `default_providers` — `pub` ([L149–L233](../../../../src/hyprpilot/storage/config.rs.html#149))

```rust,ignore
pub fn default_providers() -> Vec<ProviderProfile>
```

- **What it does**: Executes `default providers`.
- **Calls**: *none (leaf)*
- **Called by**: [`AppConfig::default`](#fn-src-storage-config-rs-appconfig-default-123), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-427)

<a id="fn-src-storage-config-rs-default_portals-235"></a>

#### `default_portals` — `pub` ([L235–L263](../../../../src/hyprpilot/storage/config.rs.html#235))

```rust,ignore
pub fn default_portals() -> Vec<PortalEntry>
```

- **What it does**: Executes `default portals`.
- **Calls**: *none (leaf)*
- **Called by**: [`AppConfig::default`](#fn-src-storage-config-rs-appconfig-default-123), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-427)

<a id="fn-src-storage-config-rs-config_dir-265"></a>

#### `config_dir` — `pub` ([L265–L269](../../../../src/hyprpilot/storage/config.rs.html#265))

```rust,ignore
pub fn config_dir() -> PathBuf
```

- **What it does**: Executes `config dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`config_path`](#fn-src-storage-config-rs-config_path-301), [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-305), [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-478), [`default_kitty_font_size`](#fn-src-hyprland-mod-rs-default_kitty_font_size-455), [`hypr_config_dir`](#fn-src-hyprland-mod-rs-hypr_config_dir-564)

<a id="fn-src-storage-config-rs-data_dir-271"></a>

#### `data_dir` — `pub` ([L271–L275](../../../../src/hyprpilot/storage/config.rs.html#271))

```rust,ignore
pub fn data_dir() -> PathBuf
```

- **What it does**: Executes `data dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`WebPortalPane::new`](../gui/index.html#fn-src-ui-web_portal-rs-webportalpane-new-35), [`HistoryDb::open_default`](#fn-src-storage-db-rs-historydb-open_default-36), [`HistoryDb::db_path`](#fn-src-storage-db-rs-historydb-db_path-53)

<a id="fn-src-storage-config-rs-state_dir-277"></a>

#### `state_dir` — `pub` ([L277–L281](../../../../src/hyprpilot/storage/config.rs.html#277))

```rust,ignore
pub fn state_dir() -> PathBuf
```

- **What it does**: Executes `state dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::refresh_current_pdf`](../gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-576), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-7282), [`geometry_path`](#fn-src-hyprland-mod-rs-geometry_path-56)

<a id="fn-src-storage-config-rs-socket_path-283"></a>

#### `socket_path` — `pub` ([L283–L287](../../../../src/hyprpilot/storage/config.rs.html#283))

```rust,ignore
pub fn socket_path() -> PathBuf
```

- **What it does**: Executes `socket path`.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_app`](../gui/index.html#fn-src-ui-window-rs-quit_app-1054), [`start_ipc_server`](../gui/index.html#fn-src-ui-window-rs-start_ipc_server-1059), [`send_ipc_command`](#fn-src-hyprland-mod-rs-send_ipc_command-257)

<a id="fn-src-storage-config-rs-tui_socket_path-289"></a>

#### `tui_socket_path` — `pub` ([L289–L293](../../../../src/hyprpilot/storage/config.rs.html#289))

```rust,ignore
pub fn tui_socket_path() -> PathBuf
```

- **What it does**: Executes `tui socket path`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-daemon_socket_path-295"></a>

#### `daemon_socket_path` — `pub` ([L295–L299](../../../../src/hyprpilot/storage/config.rs.html#295))

```rust,ignore
pub fn daemon_socket_path() -> PathBuf
```

- **What it does**: Executes `daemon socket path`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-618), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1619), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-7404)

<a id="fn-src-storage-config-rs-config_path-301"></a>

#### `config_path` — `pub` ([L301–L303](../../../../src/hyprpilot/storage/config.rs.html#301))

```rust,ignore
pub fn config_path() -> PathBuf
```

- **What it does**: Executes `config path`; calls `config_dir`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-265)
- **Called by**: [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-427), [`AppConfig::load_or_recover`](#fn-src-storage-config-rs-appconfig-load_or_recover-468), [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-478)

<a id="fn-src-storage-config-rs-tui_config_path-305"></a>

#### `tui_config_path` — `pub` ([L305–L307](../../../../src/hyprpilot/storage/config.rs.html#305))

```rust,ignore
pub fn tui_config_path() -> PathBuf
```

- **What it does**: Executes `tui config path`; calls `config_dir`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-265)
- **Called by**: [`TuiClient::execute_vim_command`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2821), [`TuiClient::handle_modal_key`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3088), [`TuiClient::render_active_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5291), [`TuiConfig::load`](#fn-src-storage-config-rs-tuiconfig-load-380), [`TuiConfig::load_or_recover`](#fn-src-storage-config-rs-tuiconfig-load_or_recover-406), [`TuiConfig::save`](#fn-src-storage-config-rs-tuiconfig-save-416)

<a id="fn-src-storage-config-rs-tuiconfig-normalize_layout_name-334"></a>

#### `TuiConfig::normalize_layout_name` — `pub` ([L334–L340](../../../../src/hyprpilot/storage/config.rs.html#334))

```rust,ignore
pub fn normalize_layout_name(name: &str) -> Option<String>
```

- **What it does**: Lower-cased, trimmed preset name; `None` when empty or not `[a-z0-9_-]`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-856), [`[test] layout_presets_validate_names_and_ratios`](#fn-src-storage-config-rs-layout_presets_validate_names_and_ratios-618)

<a id="fn-src-storage-config-rs-tuiconfig-current_layout-342"></a>

#### `TuiConfig::current_layout` — `pub` ([L342–L348](../../../../src/hyprpilot/storage/config.rs.html#342))

```rust,ignore
pub fn current_layout(&self) -> LayoutPreset
```

- **What it does**: Executes `current layout` on `TuiConfig`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-856), [`[test] layout_presets_validate_names_and_ratios`](#fn-src-storage-config-rs-layout_presets_validate_names_and_ratios-618)

<a id="fn-src-storage-config-rs-tuiconfig-apply_layout-350"></a>

#### `TuiConfig::apply_layout` — `pub` ([L350–L361](../../../../src/hyprpilot/storage/config.rs.html#350))

```rust,ignore
pub fn apply_layout(&mut self, preset: &LayoutPreset)
```

- **What it does**: Executes `apply layout` on `TuiConfig`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-856), [`[test] layout_presets_validate_names_and_ratios`](#fn-src-storage-config-rs-layout_presets_validate_names_and_ratios-618)

<a id="fn-src-storage-config-rs-tuiconfig-default-365"></a>

#### `TuiConfig::default` — `private` ([L365–L376](../../../../src/hyprpilot/storage/config.rs.html#365))

```rust,ignore
fn default() -> Self
```

- **What it does**: Executes `default` on `TuiConfig`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-tuiconfig-load-380"></a>

#### `TuiConfig::load` — `pub` ([L380–L401](../../../../src/hyprpilot/storage/config.rs.html#380))

```rust,ignore
pub fn load() -> Result<Self>
```

- **What it does**: Loads persisted data for `load` on `TuiConfig`; calls `AppConfig::save`, `tui_config_path`, `AppConfig::load`.
- **Calls**: [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-478), [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-305), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-427)
- **Called by**: [`DaemonCore::refresh_configs_from_disk`](../daemon/index.html#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-313)

<a id="fn-src-storage-config-rs-tuiconfig-load_or_recover-406"></a>

#### `TuiConfig::load_or_recover` — `pub` ([L406–L414](../../../../src/hyprpilot/storage/config.rs.html#406))

```rust,ignore
pub fn load_or_recover() -> Self
```

- **What it does**: Loads `tui.toml`, or falls back to defaults after backing up an unreadable file. See `AppConfig::load_or_recover` for why the broken file is preserved.
- **Calls**: [`backup_unloadable_config`](#fn-src-storage-config-rs-backup_unloadable_config-507), [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-305)
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-618)

<a id="fn-src-storage-config-rs-tuiconfig-save-416"></a>

#### `TuiConfig::save` — `pub` ([L416–L423](../../../../src/hyprpilot/storage/config.rs.html#416))

```rust,ignore
pub fn save(&self) -> Result<()>
```

- **What it does**: Persists configuration/state for `save` on `TuiConfig`; calls `tui_config_path`, `write_atomic_file`.
- **Calls**: [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-305), [`write_atomic_file`](#fn-src-storage-config-rs-write_atomic_file-541)
- **Called by**: [`DaemonCore::save_tui_config`](../daemon/index.html#fn-src-daemon-rs-daemoncore-save_tui_config-331)

<a id="fn-src-storage-config-rs-appconfig-load-427"></a>

#### `AppConfig::load` — `pub` ([L427–L460](../../../../src/hyprpilot/storage/config.rs.html#427))

```rust,ignore
pub fn load() -> Result<Self>
```

- **What it does**: Loads persisted data for `load` on `AppConfig`; calls `AppConfig::save`, `config_path`, `default_providers`, `default_portals`.
- **Calls**: [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-478), [`config_path`](#fn-src-storage-config-rs-config_path-301), [`default_providers`](#fn-src-storage-config-rs-default_providers-149), [`default_portals`](#fn-src-storage-config-rs-default_portals-235)
- **Called by**: [`DaemonCore::refresh_configs_from_disk`](../daemon/index.html#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-313), [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-19), [`NativeChatPane::update_config_offline`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-778), [`NativeChatPane::apply_global_state`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-1233), [`show_settings_dialog`](../gui/index.html#fn-src-ui-settings-rs-show_settings_dialog-66), [`TuiConfig::load`](#fn-src-storage-config-rs-tuiconfig-load-380)

<a id="fn-src-storage-config-rs-appconfig-load_or_recover-468"></a>

#### `AppConfig::load_or_recover` — `pub` ([L468–L476](../../../../src/hyprpilot/storage/config.rs.html#468))

```rust,ignore
pub fn load_or_recover() -> Self
```

- **What it does**: Loads `config.toml`, or falls back to defaults after backing up an unreadable file. A plain `load().unwrap_or_default()` is dangerous: the next `save()` (model switch, portal switch, quick-mode toggle) would overwrite the user's providers and API tokens with defaults. This copies the broken file to `config.toml.broken-<unix-secs>` (mode `0o600`) first, so nothing is lost and the user can fix and restore it.
- **Calls**: [`backup_unloadable_config`](#fn-src-storage-config-rs-backup_unloadable_config-507), [`config_path`](#fn-src-storage-config-rs-config_path-301)
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-618), [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-32), [`run_gui_self_test`](../gui/index.html#fn-src-ui-window-rs-run_gui_self_test-1235), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-7147)

<a id="fn-src-storage-config-rs-appconfig-save-478"></a>

#### `AppConfig::save` — `pub` ([L478–L484](../../../../src/hyprpilot/storage/config.rs.html#478))

```rust,ignore
pub fn save(&self) -> Result<()>
```

- **What it does**: Persists configuration/state for `save` on `AppConfig`; calls `config_dir`, `config_path`, `write_private_file`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-265), [`config_path`](#fn-src-storage-config-rs-config_path-301), [`write_private_file`](#fn-src-storage-config-rs-write_private_file-584)
- **Called by**: [`DaemonCore::save_app_config`](../daemon/index.html#fn-src-daemon-rs-daemoncore-save_app_config-325), [`show_settings_dialog`](../gui/index.html#fn-src-ui-settings-rs-show_settings_dialog-66), [`build_providers_page`](../gui/index.html#fn-src-ui-settings-rs-build_providers_page-711), [`build_portals_page`](../gui/index.html#fn-src-ui-settings-rs-build_portals_page-1324), [`TuiConfig::load`](#fn-src-storage-config-rs-tuiconfig-load-380), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-427)

<a id="fn-src-storage-config-rs-appconfig-active_provider-486"></a>

#### `AppConfig::active_provider` — `pub` ([L486–L491](../../../../src/hyprpilot/storage/config.rs.html#486))

```rust,ignore
pub fn active_provider(&self) -> Option<&ProviderProfile>
```

- **What it does**: Executes `active provider` on `AppConfig`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::global_state`](../daemon/index.html#fn-src-daemon-rs-daemoncore-global_state-356), [`maybe_trigger_daemon_fetch`](../daemon/index.html#fn-src-daemon-rs-maybe_trigger_daemon_fetch-783), [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-856), [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1242), [`regenerate_in_daemon`](../daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-1365), [`NativeChatPane::sync_models_from_active_provider`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-1191), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-7147)

<a id="fn-src-storage-config-rs-appconfig-effective_system_prompt-493"></a>

#### `AppConfig::effective_system_prompt` — `pub` ([L493–L502](../../../../src/hyprpilot/storage/config.rs.html#493))

```rust,ignore
pub fn effective_system_prompt(&self) -> Option<String>
```

- **What it does**: Executes `effective system prompt` on `AppConfig`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1242), [`regenerate_in_daemon`](../daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-1365), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-7147)

<a id="fn-src-storage-config-rs-backup_unloadable_config-507"></a>

#### `backup_unloadable_config` — `private` ([L507–L539](../../../../src/hyprpilot/storage/config.rs.html#507))

```rust,ignore
fn backup_unloadable_config(path: &Path, err: &anyhow::Error)
```

- **What it does**: Copies a config file that failed to load to `<name>.broken-<unix-secs>` before defaults are used, so a later save cannot destroy the only copy of the user's settings.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiConfig::load_or_recover`](#fn-src-storage-config-rs-tuiconfig-load_or_recover-406), [`AppConfig::load_or_recover`](#fn-src-storage-config-rs-appconfig-load_or_recover-468), [`[test] unloadable_config_is_backed_up_privately_before_defaults_are_used`](#fn-src-storage-config-rs-unloadable_config_is_backed_up_privately_before_defaults_are_used-657)

<a id="fn-src-storage-config-rs-write_atomic_file-541"></a>

#### `write_atomic_file` — `private` ([L541–L582](../../../../src/hyprpilot/storage/config.rs.html#541))

```rust,ignore
fn write_atomic_file(path: &Path, contents: &str, private: bool) -> Result<()>
```

- **What it does**: Executes `write atomic file`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiConfig::save`](#fn-src-storage-config-rs-tuiconfig-save-416), [`write_private_file`](#fn-src-storage-config-rs-write_private_file-584)

<a id="fn-src-storage-config-rs-write_private_file-584"></a>

#### `write_private_file` — `pub` ([L584–L586](../../../../src/hyprpilot/storage/config.rs.html#584))

```rust,ignore
pub fn write_private_file(path: &Path, contents: &str) -> Result<()>
```

- **What it does**: Executes `write private file`; calls `write_atomic_file`.
- **Calls**: [`write_atomic_file`](#fn-src-storage-config-rs-write_atomic_file-541)
- **Called by**: [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-478)

<a id="fn-src-storage-config-rs-format_hyprland_hotkey-590"></a>

#### `format_hyprland_hotkey` — `pub` ([L590–L611](../../../../src/hyprpilot/storage/config.rs.html#590))

```rust,ignore
pub fn format_hyprland_hotkey(raw: &str) -> (String, String)
```

- **What it does**: Normalizes a user hotkey like "Alt + Space" or "SUPER+SHIFT+A" into (ML4W Lua format, standard Hyprland conf format).
- **Calls**: *none (leaf)*
- **Called by**: [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-164), [`build_hotkey_selector_row`](../gui/index.html#fn-src-ui-settings-rs-build_hotkey_selector_row-1482), [`[test] hotkey_formatting_handles_common_variants`](#fn-src-storage-config-rs-hotkey_formatting_handles_common_variants-637), [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-615), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-643)

### Unit / Integration Tests

<a id="fn-src-storage-config-rs-layout_presets_validate_names_and_ratios-618"></a>
- **`layout_presets_validate_names_and_ratios`** ([L618–L634](../../../../src/hyprpilot/storage/config.rs.html#618)) — Automated test verifying: layout presets validate names and ratios. Exercises: [`TuiConfig::current_layout`](#fn-src-storage-config-rs-tuiconfig-current_layout-342), [`TuiConfig::apply_layout`](#fn-src-storage-config-rs-tuiconfig-apply_layout-350), [`TuiConfig::normalize_layout_name`](#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-334)
<a id="fn-src-storage-config-rs-hotkey_formatting_handles_common_variants-637"></a>
- **`hotkey_formatting_handles_common_variants`** ([L637–L654](../../../../src/hyprpilot/storage/config.rs.html#637)) — Automated test verifying: hotkey formatting handles common variants. Exercises: [`format_hyprland_hotkey`](#fn-src-storage-config-rs-format_hyprland_hotkey-590)
<a id="fn-src-storage-config-rs-unloadable_config_is_backed_up_privately_before_defaults_are_used-657"></a>
- **`unloadable_config_is_backed_up_privately_before_defaults_are_used`** ([L657–L686](../../../../src/hyprpilot/storage/config.rs.html#657)) — Automated test verifying: unloadable config is backed up privately before defaults are used. Exercises: [`backup_unloadable_config`](#fn-src-storage-config-rs-backup_unloadable_config-507)

<a id="file-src-storage-db-rs"></a>

## File: `src/storage/db.rs` (460 lines) — [View Full Source](../../../../src/hyprpilot/storage/db.rs.html)

### Data Structures, Enums & Constants

- **`struct ConversationSummary`** (`pub`, [L10–L18](../../../../src/hyprpilot/storage/db.rs.html#10))
  - *Fields*: `id: i64`, `title: String`, `provider_id: String`, `model: String`, `updated_at: String`, `pinned: bool`, `parent_conversation_id: Option<i64>`
- **`struct ChatMessage`** (`pub`, [L21–L29](../../../../src/hyprpilot/storage/db.rs.html#21))
  - *Fields*: `id: i64`, `conversation_id: i64`, `role: String`, `content: String`, `model: Option<String>`, `stats_json: Option<String>`, `created_at: String`
- **`struct HistoryDb`** (`pub`, [L31–L33](../../../../src/hyprpilot/storage/db.rs.html#31))
  - *Fields*: `conn: Connection`

### Functions & Methods (with Call Graph)

<a id="fn-src-storage-db-rs-historydb-open_default-36"></a>

#### `HistoryDb::open_default` — `pub` ([L36–L40](../../../../src/hyprpilot/storage/db.rs.html#36))

```rust,ignore
pub fn open_default() -> Result<Self>
```

- **What it does**: Opens modal/resource for `open default` on `HistoryDb`; calls `data_dir`.
- **Calls**: [`data_dir`](#fn-src-storage-config-rs-data_dir-271)
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-618), [`NativeChatPane::new_with_sync`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-163), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-7147)

<a id="fn-src-storage-db-rs-historydb-open-42"></a>

#### `HistoryDb::open` — `pub` ([L42–L51](../../../../src/hyprpilot/storage/db.rs.html#42))

```rust,ignore
pub fn open(path: &Path) -> Result<Self>
```

- **What it does**: Opens modal/resource for `open` on `HistoryDb`; calls `HistoryDb::init_schema`.
- **Calls**: [`HistoryDb::init_schema`](#fn-src-storage-db-rs-historydb-init_schema-57)
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-historydb-db_path-53"></a>

#### `HistoryDb::db_path` — `pub` ([L53–L55](../../../../src/hyprpilot/storage/db.rs.html#53))

```rust,ignore
pub fn db_path() -> PathBuf
```

- **What it does**: Executes `db path` on `HistoryDb`; calls `data_dir`.
- **Calls**: [`data_dir`](#fn-src-storage-config-rs-data_dir-271)
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-historydb-init_schema-57"></a>

#### `HistoryDb::init_schema` — `private` ([L57–L128](../../../../src/hyprpilot/storage/db.rs.html#57))

```rust,ignore
fn init_schema(&self) -> Result<()>
```

- **What it does**: Executes `init schema` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`HistoryDb::open`](#fn-src-storage-db-rs-historydb-open-42)

<a id="fn-src-storage-db-rs-historydb-checkpoint_wal-130"></a>

#### `HistoryDb::checkpoint_wal` — `pub` ([L130–L132](../../../../src/hyprpilot/storage/db.rs.html#130))

```rust,ignore
pub fn checkpoint_wal(&self)
```

- **What it does**: Executes `checkpoint wal` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`trigger_daemon_shutdown`](../daemon/index.html#fn-src-daemon-rs-trigger_daemon_shutdown-590), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-618)

<a id="fn-src-storage-db-rs-historydb-create_conversation-134"></a>

#### `HistoryDb::create_conversation` — `pub` ([L134–L147](../../../../src/hyprpilot/storage/db.rs.html#134))

```rust,ignore
pub fn create_conversation( &self, title: &str, provider_id: &str, model: &str, ) -> Result<i64>
```

- **What it does**: Executes `create conversation` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1242), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-7147), [`HistoryDb::branch_conversation`](#fn-src-storage-db-rs-historydb-branch_conversation-297), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-393), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-428), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-224)

<a id="fn-src-storage-db-rs-historydb-get_conversation-149"></a>

#### `HistoryDb::get_conversation` — `pub` ([L149–L156](../../../../src/hyprpilot/storage/db.rs.html#149))

```rust,ignore
pub fn get_conversation(&self, id: i64) -> Result<Option<ConversationSummary>>
```

- **What it does**: Executes `get conversation` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::conversation_view`](../daemon/index.html#fn-src-daemon-rs-daemoncore-conversation_view-434), [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-856), [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1242), [`regenerate_in_daemon`](../daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-1365), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-1704), [`HistoryDb::branch_conversation`](#fn-src-storage-db-rs-historydb-branch_conversation-297), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-428)

<a id="fn-src-storage-db-rs-historydb-rename_conversation-158"></a>

#### `HistoryDb::rename_conversation` — `pub` ([L158–L168](../../../../src/hyprpilot/storage/db.rs.html#158))

```rust,ignore
pub fn rename_conversation(&self, id: i64, title: &str) -> Result<()>
```

- **What it does**: Executes `rename conversation` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-856), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-428)

<a id="fn-src-storage-db-rs-historydb-set_conversation_pinned-170"></a>

#### `HistoryDb::set_conversation_pinned` — `pub` ([L170–L176](../../../../src/hyprpilot/storage/db.rs.html#170))

```rust,ignore
pub fn set_conversation_pinned(&self, id: i64, pinned: bool) -> Result<()>
```

- **What it does**: Executes `set conversation pinned` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-856), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-428)

<a id="fn-src-storage-db-rs-historydb-update_conversation_meta-178"></a>

#### `HistoryDb::update_conversation_meta` — `pub` ([L178–L198](../../../../src/hyprpilot/storage/db.rs.html#178))

```rust,ignore
pub fn update_conversation_meta( &self, id: i64, title: Option<&str>, provider_id: &str, model: &str, ) -> Result<()>
```

- **What it does**: Executes `update conversation meta` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1242)

<a id="fn-src-storage-db-rs-historydb-add_message-200"></a>

#### `HistoryDb::add_message` — `pub` ([L200–L202](../../../../src/hyprpilot/storage/db.rs.html#200))

```rust,ignore
pub fn add_message(&self, conversation_id: i64, role: &str, content: &str) -> Result<i64>
```

- **What it does**: Executes `add message` on `HistoryDb`; calls `HistoryDb::add_message_with_meta`.
- **Calls**: [`HistoryDb::add_message_with_meta`](#fn-src-storage-db-rs-historydb-add_message_with_meta-204)
- **Called by**: [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-7147), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-393), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-428), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-224)

<a id="fn-src-storage-db-rs-historydb-add_message_with_meta-204"></a>

#### `HistoryDb::add_message_with_meta` — `pub` ([L204–L224](../../../../src/hyprpilot/storage/db.rs.html#204))

```rust,ignore
pub fn add_message_with_meta( &self, conversation_id: i64, role: &str, content: &str, model: Option<&str>, stats_json: Option<&str>, ) -> Result<i64>
```

- **What it does**: Executes `add message with meta` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1242), [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-1434), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-200), [`HistoryDb::upsert_regenerated_assistant`](#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-226), [`HistoryDb::branch_conversation`](#fn-src-storage-db-rs-historydb-branch_conversation-297), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-428)

<a id="fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-226"></a>

#### `HistoryDb::upsert_regenerated_assistant` — `pub` ([L226–L235](../../../../src/hyprpilot/storage/db.rs.html#226))

```rust,ignore
pub fn upsert_regenerated_assistant( &self, conversation_id: i64, content: &str, model: Option<&str>, stats_json: Option<&str>, ) -> Result<i64>
```

- **What it does**: Executes `upsert regenerated assistant` on `HistoryDb`; calls `HistoryDb::delete_last_message_if_role`, `HistoryDb::add_message_with_meta`.
- **Calls**: [`HistoryDb::delete_last_message_if_role`](#fn-src-storage-db-rs-historydb-delete_last_message_if_role-327), [`HistoryDb::add_message_with_meta`](#fn-src-storage-db-rs-historydb-add_message_with_meta-204)
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-1434)

<a id="fn-src-storage-db-rs-historydb-list_conversations-237"></a>

#### `HistoryDb::list_conversations` — `pub` ([L237–L267](../../../../src/hyprpilot/storage/db.rs.html#237))

```rust,ignore
pub fn list_conversations(&self, query: &str) -> Result<Vec<ConversationSummary>>
```

- **What it does**: Executes `list conversations` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::global_state`](../daemon/index.html#fn-src-daemon-rs-daemoncore-global_state-356), [`NativeChatPane::new_with_sync`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-163), [`NativeChatPane::refresh_history`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-1346), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-393), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-428)

<a id="fn-src-storage-db-rs-historydb-get_messages-269"></a>

#### `HistoryDb::get_messages` — `pub` ([L269–L292](../../../../src/hyprpilot/storage/db.rs.html#269))

```rust,ignore
pub fn get_messages(&self, conversation_id: i64) -> Result<Vec<ChatMessage>>
```

- **What it does**: Executes `get messages` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::conversation_view`](../daemon/index.html#fn-src-daemon-rs-daemoncore-conversation_view-434), [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1242), [`regenerate_in_daemon`](../daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-1365), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-1704), [`HistoryDb::branch_conversation`](#fn-src-storage-db-rs-historydb-branch_conversation-297), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-393), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-428), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-224)

<a id="fn-src-storage-db-rs-historydb-branch_conversation-297"></a>

#### `HistoryDb::branch_conversation` — `pub` ([L297–L319](../../../../src/hyprpilot/storage/db.rs.html#297))

```rust,ignore
pub fn branch_conversation(&self, source: i64, keep: usize, title: &str) -> Result<i64>
```

- **What it does**: Copies the first `keep` messages of `source` into a new conversation titled `title` (one transaction) and returns its id. The original chat is left untouched, so editing an earlier prompt never destroys the replies that followed it.
- **Calls**: [`HistoryDb::get_conversation`](#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-269), [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message_with_meta`](#fn-src-storage-db-rs-historydb-add_message_with_meta-204)
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-856), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-428)

<a id="fn-src-storage-db-rs-historydb-delete_conversation-321"></a>

#### `HistoryDb::delete_conversation` — `pub` ([L321–L325](../../../../src/hyprpilot/storage/db.rs.html#321))

```rust,ignore
pub fn delete_conversation(&self, id: i64) -> Result<()>
```

- **What it does**: Deletes persisted record for `delete conversation` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-856), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-393)

<a id="fn-src-storage-db-rs-historydb-delete_last_message_if_role-327"></a>

#### `HistoryDb::delete_last_message_if_role` — `pub` ([L327–L344](../../../../src/hyprpilot/storage/db.rs.html#327))

```rust,ignore
pub fn delete_last_message_if_role(&self, conversation_id: i64, role: &str) -> Result<bool>
```

- **What it does**: Deletes persisted record for `delete last message if role` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`HistoryDb::upsert_regenerated_assistant`](#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-226), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-393), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-224)

<a id="fn-src-storage-db-rs-map_summary-347"></a>

#### `map_summary` — `private` ([L347–L357](../../../../src/hyprpilot/storage/db.rs.html#347))

```rust,ignore
fn map_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<ConversationSummary>
```

- **What it does**: Executes `map summary`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-derive_title_from_prompt-359"></a>

#### `derive_title_from_prompt` — `pub` ([L359–L386](../../../../src/hyprpilot/storage/db.rs.html#359))

```rust,ignore
pub fn derive_title_from_prompt(prompt: &str) -> String
```

- **What it does**: Executes `derive title from prompt`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-1242), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-7147), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-428)

### Unit / Integration Tests

<a id="fn-src-storage-db-rs-crud_and_search_work-393"></a>
- **`crud_and_search_work`** ([L393–L425](../../../../src/hyprpilot/storage/db.rs.html#393)) — Automated test verifying: crud and search work. Exercises: [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-200), [`HistoryDb::list_conversations`](#fn-src-storage-db-rs-historydb-list_conversations-237), [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-269), [`HistoryDb::delete_last_message_if_role`](#fn-src-storage-db-rs-historydb-delete_last_message_if_role-327), [`HistoryDb::delete_conversation`](#fn-src-storage-db-rs-historydb-delete_conversation-321)
<a id="fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-428"></a>
- **`branching_copies_a_prefix_and_keeps_the_original`** ([L428–L459](../../../../src/hyprpilot/storage/db.rs.html#428)) — Automated test verifying: branching copies a prefix and keeps the original. Exercises: [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-200), [`HistoryDb::add_message_with_meta`](#fn-src-storage-db-rs-historydb-add_message_with_meta-204), [`HistoryDb::branch_conversation`](#fn-src-storage-db-rs-historydb-branch_conversation-297), [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-269), [`HistoryDb::get_conversation`](#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::rename_conversation`](#fn-src-storage-db-rs-historydb-rename_conversation-158), [`HistoryDb::set_conversation_pinned`](#fn-src-storage-db-rs-historydb-set_conversation_pinned-170), [`HistoryDb::list_conversations`](#fn-src-storage-db-rs-historydb-list_conversations-237), [`derive_title_from_prompt`](#fn-src-storage-db-rs-derive_title_from_prompt-359)

<a id="file-src-hyprland-mod-rs"></a>

## File: `src/hyprland/mod.rs` (859 lines) — [View Full Source](../../../../src/hyprpilot/hyprland/mod.rs.html)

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
- **`const APP_ICON_SVG`** (`private`, [L710–L710](../../../../src/hyprpilot/hyprland/mod.rs.html#710))
  - *Purpose*: Scalable application icon, installed into the user's `hicolor` theme.

### Functions & Methods (with Call Graph)

<a id="fn-src-hyprland-mod-rs-geometry_path-56"></a>

#### `geometry_path` — `private` ([L56–L58](../../../../src/hyprpilot/hyprland/mod.rs.html#56))

```rust,ignore
fn geometry_path(filename: &str) -> PathBuf
```

- **What it does**: Executes `geometry path`; calls `state_dir`.
- **Calls**: [`state_dir`](#fn-src-storage-config-rs-state_dir-277)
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
- **Called by**: [`dispatch_focus_address`](#fn-src-hyprland-mod-rs-dispatch_focus_address-107), [`dispatch_toggle_fullscreen`](#fn-src-hyprland-mod-rs-dispatch_toggle_fullscreen-117), [`dispatch_close_address`](#fn-src-hyprland-mod-rs-dispatch_close_address-128), [`find_client_by_class`](#fn-src-hyprland-mod-rs-find_client_by_class-138), [`fetch_monitors`](#fn-src-hyprland-mod-rs-fetch_monitors-167), [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-212), [`fetch_active_workspace_id`](#fn-src-hyprland-mod-rs-fetch_active_workspace_id-295), [`dispatch_move_to_workspace`](#fn-src-hyprland-mod-rs-dispatch_move_to_workspace-301), [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-674)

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
- **Called by**: [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-212), [`[test] clamps_offscreen_geometry_to_focused_monitor`](#fn-src-hyprland-mod-rs-clamps_offscreen_geometry_to_focused_monitor-842)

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
- **Calls**: [`socket_path`](#fn-src-storage-config-rs-socket_path-283)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-19), [`hide_window`](#fn-src-hyprland-mod-rs-hide_window-283), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-348)

<a id="fn-src-hyprland-mod-rs-snapshot_and_save_geometry-266"></a>

#### `snapshot_and_save_geometry` — `pub` ([L266–L276](../../../../src/hyprpilot/hyprland/mod.rs.html#266))

```rust,ignore
pub fn snapshot_and_save_geometry() -> Result<Option<HyprClientSnapshot>>
```

- **What it does**: Executes `snapshot and save geometry`; calls `find_hyprpilot_client`, `snapshot_client_geometry`, `save_geometry`.
- **Calls**: [`find_hyprpilot_client`](#fn-src-hyprland-mod-rs-find_hyprpilot_client-153), [`snapshot_client_geometry`](#fn-src-hyprland-mod-rs-snapshot_client_geometry-237), [`save_geometry`](#fn-src-hyprland-mod-rs-save_geometry-69)
- **Called by**: [`hide_to_background`](../gui/index.html#fn-src-ui-window-rs-hide_to_background-1038), [`hide_window`](#fn-src-hyprland-mod-rs-hide_window-283), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-348)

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
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-265)
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364)

<a id="fn-src-hyprland-mod-rs-compute_zoomed_font_size-474"></a>

#### `compute_zoomed_font_size` — `pub` ([L474–L477](../../../../src/hyprpilot/hyprland/mod.rs.html#474))

```rust,ignore
pub fn compute_zoomed_font_size(prev_font: f64, prev_cell_h: f64, cur_cell_h: f64) -> f64
```

- **What it does**: Executes `compute zoomed font size`.
- **Calls**: *none (leaf)*
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364), [`[test] zoom_font_size_scales_and_rounds_cleanly`](#fn-src-hyprland-mod-rs-zoom_font_size_scales_and_rounds_cleanly-831)

<a id="fn-src-hyprland-mod-rs-resolve_sibling_bin-479"></a>

#### `resolve_sibling_bin` — `private` ([L479–L485](../../../../src/hyprpilot/hyprland/mod.rs.html#479))

```rust,ignore
fn resolve_sibling_bin(name: &str) -> PathBuf
```

- **What it does**: Executes `resolve sibling bin`.
- **Calls**: *none (leaf)*
- **Called by**: [`launch_hyprpilot_detached`](#fn-src-hyprland-mod-rs-launch_hyprpilot_detached-487), [`launch_tui_terminal_detached`](#fn-src-hyprland-mod-rs-launch_tui_terminal_detached-512), [`install_desktop_entries`](#fn-src-hyprland-mod-rs-install_desktop_entries-714)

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
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-265)
- **Called by**: [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-103), [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-674)

<a id="fn-src-hyprland-mod-rs-shell_quote-572"></a>

#### `shell_quote` — `pub` ([L572–L581](../../../../src/hyprpilot/hyprland/mod.rs.html#572))

```rust,ignore
pub fn shell_quote(s: &str) -> String
```

- **What it does**: Quotes `s` for `sh -c` (Hyprland runs `exec` commands through the shell). Plain paths are left untouched so the generated config stays readable.
- **Calls**: *none (leaf)*
- **Called by**: [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-615), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-643), [`[test] toggle_command_is_quoted_for_shell_lua_and_desktop`](#fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-788)

<a id="fn-src-hyprland-mod-rs-desktop_exec_quote-585"></a>

#### `desktop_exec_quote` — `private` ([L585–L598](../../../../src/hyprpilot/hyprland/mod.rs.html#585))

```rust,ignore
fn desktop_exec_quote(s: &str) -> String
```

- **What it does**: Quotes one `Exec=` argument per the Desktop Entry spec (double quotes; `"`, `` ` ``, `$` and `\` backslash-escaped).
- **Calls**: *none (leaf)*
- **Called by**: [`install_desktop_entries`](#fn-src-hyprland-mod-rs-install_desktop_entries-714), [`[test] toggle_command_is_quoted_for_shell_lua_and_desktop`](#fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-788)

<a id="fn-src-hyprland-mod-rs-lua_escape-601"></a>

#### `lua_escape` — `private` ([L601–L613](../../../../src/hyprpilot/hyprland/mod.rs.html#601))

```rust,ignore
fn lua_escape(s: &str) -> String
```

- **What it does**: Escapes `s` for use inside a double-quoted Lua string literal.
- **Calls**: *none (leaf)*
- **Called by**: [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-615), [`[test] toggle_command_is_quoted_for_shell_lua_and_desktop`](#fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-788)

<a id="fn-src-hyprland-mod-rs-render_hyprland_lua-615"></a>

#### `render_hyprland_lua` — `pub` ([L615–L641](../../../../src/hyprpilot/hyprland/mod.rs.html#615))

```rust,ignore
pub fn render_hyprland_lua(toggle_hotkey: &str, tui_hotkey: &str, toggle_cmd: &str) -> String
```

- **What it does**: Renders `render hyprland lua`; calls `format_hyprland_hotkey`, `lua_escape`, `shell_quote`.
- **Calls**: [`format_hyprland_hotkey`](#fn-src-storage-config-rs-format_hyprland_hotkey-590), [`lua_escape`](#fn-src-hyprland-mod-rs-lua_escape-601), [`shell_quote`](#fn-src-hyprland-mod-rs-shell_quote-572)
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-674), [`[test] toggle_command_is_quoted_for_shell_lua_and_desktop`](#fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-788), [`[test] rendered_configs_use_custom_hotkey`](#fn-src-hyprland-mod-rs-rendered_configs_use_custom_hotkey-802), [`[test] swapped_hotkeys_render_distinct_gui_and_tui_binds`](#fn-tests-behavior_integration-rs-swapped_hotkeys_render_distinct_gui_and_tui_binds-302)

<a id="fn-src-hyprland-mod-rs-render_hyprland_conf-643"></a>

#### `render_hyprland_conf` — `pub` ([L643–L658](../../../../src/hyprpilot/hyprland/mod.rs.html#643))

```rust,ignore
pub fn render_hyprland_conf(toggle_hotkey: &str, tui_hotkey: &str, toggle_cmd: &str) -> String
```

- **What it does**: Renders `render hyprland conf`; calls `format_hyprland_hotkey`, `shell_quote`.
- **Calls**: [`format_hyprland_hotkey`](#fn-src-storage-config-rs-format_hyprland_hotkey-590), [`shell_quote`](#fn-src-hyprland-mod-rs-shell_quote-572)
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-674), [`[test] toggle_command_is_quoted_for_shell_lua_and_desktop`](#fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-788), [`[test] rendered_configs_use_custom_hotkey`](#fn-src-hyprland-mod-rs-rendered_configs_use_custom_hotkey-802), [`[test] swapped_hotkeys_render_distinct_gui_and_tui_binds`](#fn-tests-behavior_integration-rs-swapped_hotkeys_render_distinct_gui_and_tui_binds-302)

<a id="fn-src-hyprland-mod-rs-resolve_toggle_command-660"></a>

#### `resolve_toggle_command` — `private` ([L660–L670](../../../../src/hyprpilot/hyprland/mod.rs.html#660))

```rust,ignore
fn resolve_toggle_command() -> String
```

- **What it does**: Executes `resolve toggle command`.
- **Calls**: *none (leaf)*
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-674)

<a id="fn-src-hyprland-mod-rs-sync_hyprland_config-674"></a>

#### `sync_hyprland_config` — `pub` ([L674–L707](../../../../src/hyprpilot/hyprland/mod.rs.html#674))

```rust,ignore
pub fn sync_hyprland_config(cfg: &AppConfig, reload_hyprland: bool) -> Result<PathBuf>
```

- **What it does**: Writes ~/.config/hypr/hyprpilot.lua & hyprpilot.conf, ensures ML4W custom.lua (or hyprland.conf fallback) sources it, and optionally reloads Hyprland.
- **Calls**: [`hypr_config_dir`](#fn-src-hyprland-mod-rs-hypr_config_dir-564), [`resolve_toggle_command`](#fn-src-hyprland-mod-rs-resolve_toggle_command-660), [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-615), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-643), [`ensure_line_in_file`](#fn-src-hyprland-mod-rs-ensure_line_in_file-764), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-82), [`install_desktop_entries`](#fn-src-hyprland-mod-rs-install_desktop_entries-714)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-19), [`sync_hyprland_in_background`](../gui/index.html#fn-src-ui-settings-rs-sync_hyprland_in_background-51)

<a id="fn-src-hyprland-mod-rs-install_desktop_entries-714"></a>

#### `install_desktop_entries` — `private` ([L714–L762](../../../../src/hyprpilot/hyprland/mod.rs.html#714))

```rust,ignore
fn install_desktop_entries() -> Result<()>
```

- **What it does**: Installs launcher entries named after the Wayland app IDs (so docks and launchers match the running window to its entry) plus the scalable app icon. Replaces the pre-0.5 entries.
- **Calls**: [`resolve_sibling_bin`](#fn-src-hyprland-mod-rs-resolve_sibling_bin-479), [`desktop_exec_quote`](#fn-src-hyprland-mod-rs-desktop_exec_quote-585)
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-674)

<a id="fn-src-hyprland-mod-rs-ensure_line_in_file-764"></a>

#### `ensure_line_in_file` — `private` ([L764–L781](../../../../src/hyprpilot/hyprland/mod.rs.html#764))

```rust,ignore
fn ensure_line_in_file(path: &Path, line: &str) -> Result<()>
```

- **What it does**: Executes `ensure line in file`.
- **Calls**: *none (leaf)*
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-674)

### Unit / Integration Tests

<a id="fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-788"></a>
- **`toggle_command_is_quoted_for_shell_lua_and_desktop`** ([L788–L799](../../../../src/hyprpilot/hyprland/mod.rs.html#788)) — Automated test verifying: toggle command is quoted for shell lua and desktop. Exercises: [`shell_quote`](#fn-src-hyprland-mod-rs-shell_quote-572), [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-615), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-643), [`lua_escape`](#fn-src-hyprland-mod-rs-lua_escape-601), [`desktop_exec_quote`](#fn-src-hyprland-mod-rs-desktop_exec_quote-585)
<a id="fn-src-hyprland-mod-rs-rendered_configs_use_custom_hotkey-802"></a>
- **`rendered_configs_use_custom_hotkey`** ([L802–L813](../../../../src/hyprpilot/hyprland/mod.rs.html#802)) — Automated test verifying: rendered configs use custom hotkey. Exercises: [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-615), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-643)
<a id="fn-src-hyprland-mod-rs-parses_special_workspace_without_id-816"></a>
- **`parses_special_workspace_without_id`** ([L816–L828](../../../../src/hyprpilot/hyprland/mod.rs.html#816)) — Automated test verifying: parses special workspace without id. Exercises: *self-contained*
<a id="fn-src-hyprland-mod-rs-zoom_font_size_scales_and_rounds_cleanly-831"></a>
- **`zoom_font_size_scales_and_rounds_cleanly`** ([L831–L839](../../../../src/hyprpilot/hyprland/mod.rs.html#831)) — Automated test verifying: zoom font size scales and rounds cleanly. Exercises: [`compute_zoomed_font_size`](#fn-src-hyprland-mod-rs-compute_zoomed_font_size-474)
<a id="fn-src-hyprland-mod-rs-clamps_offscreen_geometry_to_focused_monitor-842"></a>
- **`clamps_offscreen_geometry_to_focused_monitor`** ([L842–L858](../../../../src/hyprpilot/hyprland/mod.rs.html#842)) — Automated test verifying: clamps offscreen geometry to focused monitor. Exercises: [`clamp_geometry_to_monitor_bounds`](#fn-src-hyprland-mod-rs-clamp_geometry_to_monitor_bounds-174)

<a id="file-src-bin-hyprpilot-toggle-rs"></a>

## File: `src/bin/hyprpilot-toggle.rs` (29 lines) — [View Full Source](../../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-toggle-rs-main-3"></a>

#### `main` — `private` ([L3–L29](../../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `toggle_tui_or_launch`, `toggle_or_launch`.
- **Calls**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-364), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-348)
- **Called by**: *entry point / closure / external*

<a id="file-tests-behavior_integration-rs"></a>

## File: `tests/behavior_integration.rs` (310 lines) — [View Full Source](../../../../src/hyprpilot_tests/behavior_integration.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-tests-behavior_integration-rs-spawn_mock_server-15"></a>

#### `spawn_mock_server` — `private` ([L15–L51](../../../../src/hyprpilot_tests/behavior_integration.rs.html#15))

```rust,ignore
async fn spawn_mock_server(routes: Vec<(&'static str, &'static str, String)>) -> String
```

- **What it does**: Spawns background async/OS task for `spawn mock server`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] openai_models_discovery_and_sse_streaming_end_to_end`](#fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-54), [`[test] gemini_and_anthropic_sse_streaming_end_to_end`](#fn-tests-behavior_integration-rs-gemini_and_anthropic_sse_streaming_end_to_end-126)

<a id="fn-tests-behavior_integration-rs-strip_ansi-284"></a>

#### `strip_ansi` — `private` ([L284–L299](../../../../src/hyprpilot_tests/behavior_integration.rs.html#284))

```rust,ignore
fn strip_ansi(s: &str) -> String
```

- **What it does**: Executes `strip ansi`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-224), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-253)

### Unit / Integration Tests

<a id="fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-54"></a>
- **`openai_models_discovery_and_sse_streaming_end_to_end`** ([L54–L123](../../../../src/hyprpilot_tests/behavior_integration.rs.html#54)) — Automated test verifying: openai models discovery and sse streaming end to end. Exercises: [`spawn_mock_server`](#fn-tests-behavior_integration-rs-spawn_mock_server-15), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117)
<a id="fn-tests-behavior_integration-rs-gemini_and_anthropic_sse_streaming_end_to_end-126"></a>
- **`gemini_and_anthropic_sse_streaming_end_to_end`** ([L126–L221](../../../../src/hyprpilot_tests/behavior_integration.rs.html#126)) — Automated test verifying: gemini and anthropic sse streaming end to end. Exercises: [`spawn_mock_server`](#fn-tests-behavior_integration-rs-spawn_mock_server-15), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117)
<a id="fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-224"></a>
- **`chat_history_regenerate_and_markdown_pipeline`** ([L224–L250](../../../../src/hyprpilot_tests/behavior_integration.rs.html#224)) — Automated test verifying: chat history regenerate and markdown pipeline. Exercises: [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-200), [`HistoryDb::delete_last_message_if_role`](#fn-src-storage-db-rs-historydb-delete_last_message_if_role-327), [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-269), [`parse_markdown_blocks`](../gui/index.html#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-30), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-105), [`strip_ansi`](#fn-tests-behavior_integration-rs-strip_ansi-284)
<a id="fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-253"></a>
- **`preview_engine_detects_formats_and_renders_html_and_svg`** ([L253–L282](../../../../src/hyprpilot_tests/behavior_integration.rs.html#253)) — Automated test verifying: preview engine detects formats and renders html and svg. Exercises: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-173), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-184), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-105), [`strip_ansi`](#fn-tests-behavior_integration-rs-strip_ansi-284), [`parse_pdfinfo_output`](../ai_and_preview/index.html#fn-src-preview-rs-parse_pdfinfo_output-63)
<a id="fn-tests-behavior_integration-rs-swapped_hotkeys_render_distinct_gui_and_tui_binds-302"></a>
- **`swapped_hotkeys_render_distinct_gui_and_tui_binds`** ([L302–L310](../../../../src/hyprpilot_tests/behavior_integration.rs.html#302)) — Automated test verifying: swapped hotkeys render distinct gui and tui binds. Exercises: [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-615), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-643)

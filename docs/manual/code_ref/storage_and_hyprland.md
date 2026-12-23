# Code Reference: Storage, Config, Hyprland Integration & Tests

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/lib.rs`](#file-src-lib-rs) ([src](../../../../src/hyprpilot/lib.rs.html)) | 45 | 4 | 0 | 0 |
| [`src/storage/mod.rs`](#file-src-storage-mod-rs) ([src](../../../../src/hyprpilot/storage/mod.rs.html)) | 4 | 0 | 0 | 0 |
| [`src/storage/config.rs`](#file-src-storage-config-rs) ([src](../../../../src/hyprpilot/storage/config.rs.html)) | 953 | 15 | 36 | 6 |
| [`src/storage/db.rs`](#file-src-storage-db-rs) ([src](../../../../src/hyprpilot/storage/db.rs.html)) | 805 | 5 | 27 | 4 |
| [`src/hyprland/mod.rs`](#file-src-hyprland-mod-rs) ([src](../../../../src/hyprpilot/hyprland/mod.rs.html)) | 935 | 6 | 46 | 6 |
| [`src/bin/hyprpilot-toggle.rs`](#file-src-bin-hyprpilot-toggle-rs) ([src](../../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html)) | 29 | 0 | 1 | 0 |
| [`tests/behavior_integration.rs`](#file-tests-behavior_integration-rs) ([src](../../../../src/hyprpilot_tests/behavior_integration.rs.html)) | 508 | 0 | 2 | 6 |

<a id="file-src-lib-rs"></a>

## File: `src/lib.rs` (45 lines) — [View Full Source](../../../../src/hyprpilot/lib.rs.html)

> # HyprPilot (`hyprpilot`) A dual-frontend (GTK4/Libadwaita GUI + Ratatui TUI) AI assistant and multi-format preview engine built for Arch Linux and Hyprland around a shared multi-chat session daemon (`daemon`). - **Start with the Maintainer Manual**: see `manual` (compiled from `docs/manual/*.md`) for C4 architecture diagrams, sequence diagrams, ADRs, wire protocol schemas, and runbooks. - **Core Subsystems**: - `daemon`: Unified background session hub (`hyprpilotd`), concurrent per-chat streams, `BUILD_ID` handshake - `ai`: OpenAI-compatible, Anthropic, and Gemini SSE streaming clients + token/latency telemetry - `storage`: SQLite WAL chat persistence (`HistoryDb`) and XDG config (`AppConfig`, `TuiConfig`) - `hyprland`: Hyprland Lua/`.conf` sync, multi-monitor geometry clamping, Kitty font-zoom preservation - `ui`: GTK4/Libadwaita window shell, `NativeChatPane`, `PreviewPane`, `WebPortalPane`, `settings` - `preview` & `markdown`: Format detection, Poppler PDF helpers, HTML/SVG helpers, Ratatui/ANSI Markdown

### Data Structures, Enums & Constants

- **`const APP_ID`** (`pub`, [L42–L42](../../../../src/hyprpilot/lib.rs.html#42))
- **`const TUI_APP_ID`** (`pub`, [L43–L43](../../../../src/hyprpilot/lib.rs.html#43))
- **`const APP_NAME`** (`pub`, [L44–L44](../../../../src/hyprpilot/lib.rs.html#44))
- **`const APP_VERSION`** (`pub`, [L45–L45](../../../../src/hyprpilot/lib.rs.html#45))

<a id="file-src-storage-mod-rs"></a>

## File: `src/storage/mod.rs` (4 lines) — [View Full Source](../../../../src/hyprpilot/storage/mod.rs.html)

> Persistent storage: XDG config files (`config.toml`, `tui.toml`) and SQLite WAL history (`history.db`).

<a id="file-src-storage-config-rs"></a>

## File: `src/storage/config.rs` (953 lines) — [View Full Source](../../../../src/hyprpilot/storage/config.rs.html)

### Data Structures, Enums & Constants

- **`const DEFAULT_TOGGLE_HOTKEY`** (`pub`, [L7–L7](../../../../src/hyprpilot/storage/config.rs.html#7))
- **`const DEFAULT_TUI_TOGGLE_HOTKEY`** (`pub`, [L8–L8](../../../../src/hyprpilot/storage/config.rs.html#8))
- **`const LINUX_QUICK_SYSTEM_PROMPT`** (`pub`, [L10–L10](../../../../src/hyprpilot/storage/config.rs.html#10))
- **`enum ProviderKind`** (`pub`, [L17–L21](../../../../src/hyprpilot/storage/config.rs.html#17))
  - *Variants*: `OpenAiCompatible`, `Anthropic`, `Gemini`
- **`enum AuthMode`** (`pub`, [L25–L30](../../../../src/hyprpilot/storage/config.rs.html#25))
  - *Variants*: `ApiKey`, `BearerToken`, `CustomHeaders`, `None`
- **`struct ProviderProfile`** (`pub`, [L41–L58](../../../../src/hyprpilot/storage/config.rs.html#41))
  - *Fields*: `id: String`, `name: String`, `kind: ProviderKind`, `auth_mode: AuthMode`, `base_url: String`, `model: String`, `available_models: Vec<String>`, `token: String`, `extra_headers: BTreeMap<String, String>`, `max_output_tokens: Option<u32>`
- **`const DEFAULT_MAX_OUTPUT_TOKENS`** (`pub`, [L61–L61](../../../../src/hyprpilot/storage/config.rs.html#61))
  - *Purpose*: Default output cap for providers that require `max_tokens` (Anthropic).
- **`struct PortalEntry`** (`pub`, [L100–L104](../../../../src/hyprpilot/storage/config.rs.html#100))
  - *Fields*: `id: String`, `name: String`, `url: String`
- **`struct TuiKeybinds`** (`pub`, [L108–L118](../../../../src/hyprpilot/storage/config.rs.html#108))
  - *Fields*: `toggle_preview: String`, `swap_side: String`, `copy_section: String`, `search: String`, `command: String`, `help: String`, `focus_left: String`, `focus_right: String`, `new_chat: String`
- **`struct AppConfig`** (`pub`, [L138–L178](../../../../src/hyprpilot/storage/config.rs.html#138))
  - *Fields*: `toggle_hotkey: String`, `tui_toggle_hotkey: String`, `default_view: String`, `active_provider_id: String`, `active_portal_id: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `web_search_enabled: bool`, `auto_failover: bool`, `failover_provider_order: Vec<String>`, `smart_context: bool`, `workspace_context: bool`, `adaptive_profile: bool`, `hide_on_escape: bool`, `theme_mode: String`, `gui_zoom_percent: u16`, `route_agent_tasks_to_local: bool`, `local_agent_provider_id: String`, `use_ocria_for_attachments: bool`, `use_os_keyring: bool`, `mcp_servers: Vec<crate::mcp::McpServerConfig>`, `tui_preview_side: String`, `tui_pane_ratios: [u16; 3]`, `tui_keybinds: TuiKeybinds`
- **`const DEFAULT_ANTHROPIC_MODEL`** (`pub`, [L227–L227](../../../../src/hyprpilot/storage/config.rs.html#227))
  - *Purpose*: Fallback model IDs, used for the seeded providers and for a provider whose `model` is blank. "Fetch models" in Settings replaces them with the provider's live list.
- **`const DEFAULT_GEMINI_MODEL`** (`pub`, [L228–L228](../../../../src/hyprpilot/storage/config.rs.html#228))
- **`const DEFAULT_OPENAI_MODEL`** (`pub`, [L229–L229](../../../../src/hyprpilot/storage/config.rs.html#229))
- **`struct TuiConfig`** (`pub`, [L414–L425](../../../../src/hyprpilot/storage/config.rs.html#414))
  - *Fields*: `preview_side: String`, `auto_preview_md: bool`, `zen_mode: bool`, `pane_ratios: [u16; 3]`, `start_mode: String`, `show_tips: bool`, `keybinds: TuiKeybinds`, `layouts: BTreeMap<String, LayoutPreset>`
- **`struct LayoutPreset`** (`pub`, [L429–L433](../../../../src/hyprpilot/storage/config.rs.html#429))
  - *Purpose*: A saved TUI arrangement: pane split, preview side and Zen mode.
  - *Fields*: `pane_ratios: [u16; 3]`, `preview_side: String`, `zen_mode: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-storage-config-rs-authmode-requires_token-35"></a>

#### `AuthMode::requires_token` — `pub` ([L35–L37](../../../../src/hyprpilot/storage/config.rs.html#35))

```rust,ignore
pub fn requires_token(&self) -> bool
```

- **What it does**: `ApiKey` / `BearerToken` cannot work without a token; `CustomHeaders` carries its credentials in `extra_headers` and `None` needs none.
- **Calls**: *none (leaf)*
- **Called by**: [`maybe_trigger_daemon_fetch`](../daemon/index.html#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1232), [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`NativeChatPane::new_with_sync`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-192), [`NativeChatPane::refresh_onboarding_cta`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-refresh_onboarding_cta-2100), [`build_providers_page`](../gui/index.html#fn-src-ui-settings-rs-build_providers_page-1435), [`TuiClient::open_api_keys_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-4086), [`stream_with_tools`](../ai_and_preview/index.html#fn-src-ai-gemini-rs-stream_with_tools-31), [`ProviderProfile::is_configured`](#fn-src-storage-config-rs-providerprofile-is_configured-66)

<a id="fn-src-storage-config-rs-providerprofile-is_configured-66"></a>

#### `ProviderProfile::is_configured` — `pub` ([L66–L68](../../../../src/hyprpilot/storage/config.rs.html#66))

```rust,ignore
pub fn is_configured(&self) -> bool
```

- **What it does**: Returns `true` when this provider is ready to send requests (either it does not require an API key, such as Ollama, or a non-empty token is configured).
- **Calls**: [`AuthMode::requires_token`](#fn-src-storage-config-rs-authmode-requires_token-35)
- **Called by**: [`resolve_profile_llm_provider`](../daemon/index.html#fn-src-daemon-rs-resolve_profile_llm_provider-2031), [`resolve_prompt_provider`](../daemon/index.html#fn-src-daemon-rs-resolve_prompt_provider-2185), [`build_failover_candidates`](../daemon/index.html#fn-src-daemon-rs-build_failover_candidates-2644), [`NativeChatPane::new_with_sync`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-192), [`NativeChatPane::apply_global_state`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2195), [`build_providers_page`](../gui/index.html#fn-src-ui-settings-rs-build_providers_page-1435), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-917), [`TuiClient::refresh_configured_providers`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-4067), [`TuiClient::handle_modal_key`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70"></a>

#### `ProviderProfile::is_loopback_endpoint` — `pub` ([L70–L81](../../../../src/hyprpilot/storage/config.rs.html#70))

```rust,ignore
pub fn is_loopback_endpoint(&self) -> bool
```

- **What it does**: Executes `is loopback endpoint` on `ProviderProfile`.
- **Calls**: *none (leaf)*
- **Called by**: [`resolve_profile_llm_provider`](../daemon/index.html#fn-src-daemon-rs-resolve_profile_llm_provider-2031), [`resolve_prompt_provider`](../daemon/index.html#fn-src-daemon-rs-resolve_prompt_provider-2185), [`build_failover_candidates`](../daemon/index.html#fn-src-daemon-rs-build_failover_candidates-2644), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`[test] local_provider_endpoint_must_be_loopback`](#fn-src-storage-config-rs-local_provider_endpoint_must_be_loopback-866)

<a id="fn-src-storage-config-rs-providerprofile-masked_token-84"></a>

#### `ProviderProfile::masked_token` — `pub` ([L84–L96](../../../../src/hyprpilot/storage/config.rs.html#84))

```rust,ignore
pub fn masked_token(&self) -> String
```

- **What it does**: Returns a safely masked preview of the stored API key for UI display.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_api_keys_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-4086), [`TuiClient::handle_modal_key`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-storage-config-rs-tuikeybinds-default-121"></a>

#### `TuiKeybinds::default` — `private` ([L121–L133](../../../../src/hyprpilot/storage/config.rs.html#121))

```rust,ignore
fn default() -> Self
```

- **What it does**: Executes `default` on `TuiKeybinds`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-appconfig-default-181"></a>

#### `AppConfig::default` — `private` ([L181–L222](../../../../src/hyprpilot/storage/config.rs.html#181))

```rust,ignore
fn default() -> Self
```

- **What it does**: Executes `default` on `AppConfig`; calls `default_providers`, `default_portals`.
- **Calls**: [`default_providers`](#fn-src-storage-config-rs-default_providers-231), [`default_portals`](#fn-src-storage-config-rs-default_portals-317)
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-default_providers-231"></a>

#### `default_providers` — `pub` ([L231–L315](../../../../src/hyprpilot/storage/config.rs.html#231))

```rust,ignore
pub fn default_providers() -> Vec<ProviderProfile>
```

- **What it does**: Executes `default providers`.
- **Calls**: *none (leaf)*
- **Called by**: [`AppConfig::default`](#fn-src-storage-config-rs-appconfig-default-181), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-531), [`[test] local_provider_endpoint_must_be_loopback`](#fn-src-storage-config-rs-local_provider_endpoint_must_be_loopback-866)

<a id="fn-src-storage-config-rs-default_portals-317"></a>

#### `default_portals` — `pub` ([L317–L345](../../../../src/hyprpilot/storage/config.rs.html#317))

```rust,ignore
pub fn default_portals() -> Vec<PortalEntry>
```

- **What it does**: Executes `default portals`.
- **Calls**: *none (leaf)*
- **Called by**: [`AppConfig::default`](#fn-src-storage-config-rs-appconfig-default-181), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-531)

<a id="fn-src-storage-config-rs-config_dir-347"></a>

#### `config_dir` — `pub` ([L347–L351](../../../../src/hyprpilot/storage/config.rs.html#347))

```rust,ignore
pub fn config_dir() -> PathBuf
```

- **What it does**: Executes `config dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`config_path`](#fn-src-storage-config-rs-config_path-404), [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-408), [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-662), [`default_kitty_font_size`](#fn-src-hyprland-mod-rs-default_kitty_font_size-482), [`hypr_config_dir`](#fn-src-hyprland-mod-rs-hypr_config_dir-624)

<a id="fn-src-storage-config-rs-data_dir-353"></a>

#### `data_dir` — `pub` ([L353–L357](../../../../src/hyprpilot/storage/config.rs.html#353))

```rust,ignore
pub fn data_dir() -> PathBuf
```

- **What it does**: Executes `data dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`WebPortalPane::new`](../gui/index.html#fn-src-ui-web_portal-rs-webportalpane-new-76), [`build_portals_page`](../gui/index.html#fn-src-ui-settings-rs-build_portals_page-2223), [`HistoryDb::open_default`](#fn-src-storage-db-rs-historydb-open_default-36), [`HistoryDb::db_path`](#fn-src-storage-db-rs-historydb-db_path-53)

<a id="fn-src-storage-config-rs-state_dir-359"></a>

#### `state_dir` — `pub` ([L359–L361](../../../../src/hyprpilot/storage/config.rs.html#359))

```rust,ignore
pub fn state_dir() -> PathBuf
```

- **What it does**: Executes `state dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`configure_windows_gtk_runtime`](../gui/index.html#fn-src-main-rs-configure_windows_gtk_runtime-132), [`PreviewPane::refresh_current_pdf`](../gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-10093), [`daemon_log_dir`](#fn-src-storage-config-rs-daemon_log_dir-364), [`geometry_path`](#fn-src-hyprland-mod-rs-geometry_path-57)

<a id="fn-src-storage-config-rs-daemon_log_dir-364"></a>

#### `daemon_log_dir` — `pub` ([L364–L384](../../../../src/hyprpilot/storage/config.rs.html#364))

```rust,ignore
pub fn daemon_log_dir() -> PathBuf
```

- **What it does**: Returns the OS-appropriate default directory for `hyprpilotd` rotating logs.
- **Calls**: [`state_dir`](#fn-src-storage-config-rs-state_dir-359)
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-908), [`daemon_log_stderr`](../daemon/index.html#fn-src-daemon-rs-daemon_log_stderr-4215)

<a id="fn-src-storage-config-rs-socket_path-386"></a>

#### `socket_path` — `pub` ([L386–L390](../../../../src/hyprpilot/storage/config.rs.html#386))

```rust,ignore
pub fn socket_path() -> PathBuf
```

- **What it does**: Executes `socket path`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-143), [`quit_app`](../gui/index.html#fn-src-ui-window-rs-quit_app-1585), [`start_ipc_server`](../gui/index.html#fn-src-ui-window-rs-start_ipc_server-1590), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`send_ipc_command`](#fn-src-hyprland-mod-rs-send_ipc_command-258)

<a id="fn-src-storage-config-rs-tui_socket_path-392"></a>

#### `tui_socket_path` — `pub` ([L392–L396](../../../../src/hyprpilot/storage/config.rs.html#392))

```rust,ignore
pub fn tui_socket_path() -> PathBuf
```

- **What it does**: Executes `tui socket path`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-daemon_socket_path-398"></a>

#### `daemon_socket_path` — `pub` ([L398–L402](../../../../src/hyprpilot/storage/config.rs.html#398))

```rust,ignore
pub fn daemon_socket_path() -> PathBuf
```

- **What it does**: Executes `daemon socket path`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-908), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-4035), [`stop_running_daemon_for_upgrade`](../daemon/index.html#fn-src-daemon-rs-stop_running_daemon_for_upgrade-4189), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-10215)

<a id="fn-src-storage-config-rs-config_path-404"></a>

#### `config_path` — `pub` ([L404–L406](../../../../src/hyprpilot/storage/config.rs.html#404))

```rust,ignore
pub fn config_path() -> PathBuf
```

- **What it does**: Executes `config path`; calls `config_dir`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-347)
- **Called by**: [`show_onboarding_dialog`](../gui/index.html#fn-src-ui-window-rs-show_onboarding_dialog-1796), [`TuiClient::execute_vim_command`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::render_active_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-531), [`AppConfig::load_or_recover`](#fn-src-storage-config-rs-appconfig-load_or_recover-652), [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-662)

<a id="fn-src-storage-config-rs-tui_config_path-408"></a>

#### `tui_config_path` — `pub` ([L408–L410](../../../../src/hyprpilot/storage/config.rs.html#408))

```rust,ignore
pub fn tui_config_path() -> PathBuf
```

- **What it does**: Executes `tui config path`; calls `config_dir`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-347)
- **Called by**: [`TuiClient::execute_vim_command`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::handle_modal_key`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266), [`TuiClient::render_active_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`TuiConfig::load`](#fn-src-storage-config-rs-tuiconfig-load-484), [`TuiConfig::load_or_recover`](#fn-src-storage-config-rs-tuiconfig-load_or_recover-510), [`TuiConfig::save`](#fn-src-storage-config-rs-tuiconfig-save-520)

<a id="fn-src-storage-config-rs-tuiconfig-normalize_layout_name-437"></a>

#### `TuiConfig::normalize_layout_name` — `pub` ([L437–L444](../../../../src/hyprpilot/storage/config.rs.html#437))

```rust,ignore
pub fn normalize_layout_name(name: &str) -> Option<String>
```

- **What it does**: Lower-cased, trimmed preset name; `None` when empty or not `[a-z0-9_-]`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`[test] layout_presets_validate_names_and_ratios`](#fn-src-storage-config-rs-layout_presets_validate_names_and_ratios-806)

<a id="fn-src-storage-config-rs-tuiconfig-current_layout-446"></a>

#### `TuiConfig::current_layout` — `pub` ([L446–L452](../../../../src/hyprpilot/storage/config.rs.html#446))

```rust,ignore
pub fn current_layout(&self) -> LayoutPreset
```

- **What it does**: Executes `current layout` on `TuiConfig`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`[test] layout_presets_validate_names_and_ratios`](#fn-src-storage-config-rs-layout_presets_validate_names_and_ratios-806)

<a id="fn-src-storage-config-rs-tuiconfig-apply_layout-454"></a>

#### `TuiConfig::apply_layout` — `pub` ([L454–L465](../../../../src/hyprpilot/storage/config.rs.html#454))

```rust,ignore
pub fn apply_layout(&mut self, preset: &LayoutPreset)
```

- **What it does**: Executes `apply layout` on `TuiConfig`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`[test] layout_presets_validate_names_and_ratios`](#fn-src-storage-config-rs-layout_presets_validate_names_and_ratios-806)

<a id="fn-src-storage-config-rs-tuiconfig-default-469"></a>

#### `TuiConfig::default` — `private` ([L469–L480](../../../../src/hyprpilot/storage/config.rs.html#469))

```rust,ignore
fn default() -> Self
```

- **What it does**: Executes `default` on `TuiConfig`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-config-rs-tuiconfig-load-484"></a>

#### `TuiConfig::load` — `pub` ([L484–L505](../../../../src/hyprpilot/storage/config.rs.html#484))

```rust,ignore
pub fn load() -> Result<Self>
```

- **What it does**: Loads persisted data for `load` on `TuiConfig`; calls `AppConfig::save`, `tui_config_path`, `AppConfig::load`.
- **Calls**: [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-662), [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-408), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-531)
- **Called by**: [`DaemonCore::refresh_configs_from_disk`](../daemon/index.html#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-487)

<a id="fn-src-storage-config-rs-tuiconfig-load_or_recover-510"></a>

#### `TuiConfig::load_or_recover` — `pub` ([L510–L518](../../../../src/hyprpilot/storage/config.rs.html#510))

```rust,ignore
pub fn load_or_recover() -> Self
```

- **What it does**: Loads `tui.toml`, or falls back to defaults after backing up an unreadable file. See `AppConfig::load_or_recover` for why the broken file is preserved.
- **Calls**: [`backup_unloadable_config`](#fn-src-storage-config-rs-backup_unloadable_config-697), [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-408)
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-908)

<a id="fn-src-storage-config-rs-tuiconfig-save-520"></a>

#### `TuiConfig::save` — `pub` ([L520–L527](../../../../src/hyprpilot/storage/config.rs.html#520))

```rust,ignore
pub fn save(&self) -> Result<()>
```

- **What it does**: Persists configuration/state for `save` on `TuiConfig`; calls `tui_config_path`, `write_atomic_file`.
- **Calls**: [`tui_config_path`](#fn-src-storage-config-rs-tui_config_path-408), [`write_atomic_file`](#fn-src-storage-config-rs-write_atomic_file-730)
- **Called by**: [`DaemonCore::save_tui_config`](../daemon/index.html#fn-src-daemon-rs-daemoncore-save_tui_config-506)

<a id="fn-src-storage-config-rs-appconfig-load-531"></a>

#### `AppConfig::load` — `pub` ([L531–L587](../../../../src/hyprpilot/storage/config.rs.html#531))

```rust,ignore
pub fn load() -> Result<Self>
```

- **What it does**: Loads persisted data for `load` on `AppConfig`; calls `AppConfig::save`, `AppConfig::ensure_telemetry_install_id`, `AppConfig::hydrate_secrets_with`, `config_path`.
- **Calls**: [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-662), [`AppConfig::ensure_telemetry_install_id`](#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-687), [`AppConfig::hydrate_secrets_with`](#fn-src-storage-config-rs-appconfig-hydrate_secrets_with-625), [`config_path`](#fn-src-storage-config-rs-config_path-404), [`default_providers`](#fn-src-storage-config-rs-default_providers-231), [`default_portals`](#fn-src-storage-config-rs-default_portals-317)
- **Called by**: [`DaemonCore::refresh_configs_from_disk`](../daemon/index.html#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-487), [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-21), [`persist_pending_zoom`](../gui/index.html#fn-src-ui-window-rs-persist_pending_zoom-22), [`NativeChatPane::update_config_offline`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-update_config_offline-1392), [`NativeChatPane::apply_global_state`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2195), [`NativeChatPane::attach_file_path`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-attach_file_path-2898), [`show_settings_dialog`](../gui/index.html#fn-src-ui-settings-rs-show_settings_dialog-66), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-917), [`TuiClient::execute_vim_command`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::refresh_configured_providers`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-4067), [`TuiClient::open_api_keys_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-4086), [`TuiClient::handle_modal_key`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266), [`TuiConfig::load`](#fn-src-storage-config-rs-tuiconfig-load-484)

<a id="fn-src-storage-config-rs-appconfig-dehydrate_secrets_with-592"></a>

#### `AppConfig::dehydrate_secrets_with` — `pub` ([L592–L622](../../../../src/hyprpilot/storage/config.rs.html#592))

```rust,ignore
pub fn dehydrate_secrets_with<F>(&self, mut store: F) -> AppConfig where F: FnMut(&str, &str) -> Result<()>,
```

- **What it does**: Returns a copy of `self` with secrets moved to `store` and replaced by `@keyring` when `use_os_keyring` is enabled. Any secret whose `store` call fails stays intact in the returned copy so credentials are never lost.
- **Calls**: *none (leaf)*
- **Called by**: [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-662), [`[test] keyring_dehydrate_and_hydrate_preserve_secrets_safely`](#fn-src-storage-config-rs-keyring_dehydrate_and_hydrate_preserve_secrets_safely-916)

<a id="fn-src-storage-config-rs-appconfig-hydrate_secrets_with-625"></a>

#### `AppConfig::hydrate_secrets_with` — `pub` ([L625–L644](../../../../src/hyprpilot/storage/config.rs.html#625))

```rust,ignore
pub fn hydrate_secrets_with<F>(&mut self, mut load: F) where F: FnMut(&str) -> Result<Option<String>>,
```

- **What it does**: Restores any `@keyring` sentinel fields from `load`, clearing unresolved sentinels to `""`.
- **Calls**: *none (leaf)*
- **Called by**: [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-531), [`[test] keyring_dehydrate_and_hydrate_preserve_secrets_safely`](#fn-src-storage-config-rs-keyring_dehydrate_and_hydrate_preserve_secrets_safely-916)

<a id="fn-src-storage-config-rs-appconfig-load_or_recover-652"></a>

#### `AppConfig::load_or_recover` — `pub` ([L652–L660](../../../../src/hyprpilot/storage/config.rs.html#652))

```rust,ignore
pub fn load_or_recover() -> Self
```

- **What it does**: Loads `config.toml`, or falls back to defaults after backing up an unreadable file. A plain `load().unwrap_or_default()` is dangerous: the next `save()` (model switch, portal switch, quick-mode toggle) would overwrite the user's providers and API tokens with defaults. This copies the broken file to `config.toml.broken-<unix-secs>` (mode `0o600`) first, so nothing is lost and the user can fix and restore it.
- **Calls**: [`backup_unloadable_config`](#fn-src-storage-config-rs-backup_unloadable_config-697), [`config_path`](#fn-src-storage-config-rs-config_path-404)
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-908), [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-143), [`run_gui_self_test`](../gui/index.html#fn-src-ui-window-rs-run_gui_self_test-2366), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-9936)

<a id="fn-src-storage-config-rs-appconfig-save-662"></a>

#### `AppConfig::save` — `pub` ([L662–L673](../../../../src/hyprpilot/storage/config.rs.html#662))

```rust,ignore
pub fn save(&self) -> Result<()>
```

- **What it does**: Persists configuration/state for `save` on `AppConfig`; calls `AppConfig::dehydrate_secrets_with`, `config_dir`, `config_path`, `write_private_file`.
- **Calls**: [`AppConfig::dehydrate_secrets_with`](#fn-src-storage-config-rs-appconfig-dehydrate_secrets_with-592), [`config_dir`](#fn-src-storage-config-rs-config_dir-347), [`config_path`](#fn-src-storage-config-rs-config_path-404), [`write_private_file`](#fn-src-storage-config-rs-write_private_file-772)
- **Called by**: [`DaemonCore::save_app_config`](../daemon/index.html#fn-src-daemon-rs-daemoncore-save_app_config-500), [`DaemonCore::new`](../daemon/index.html#fn-src-daemon-rs-daemoncore-new-512), [`show_settings_dialog`](../gui/index.html#fn-src-ui-settings-rs-show_settings_dialog-66), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`build_providers_page`](../gui/index.html#fn-src-ui-settings-rs-build_providers_page-1435), [`build_portals_page`](../gui/index.html#fn-src-ui-settings-rs-build_portals_page-2223), [`TuiClient::execute_vim_command`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::handle_modal_key`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266), [`TuiConfig::load`](#fn-src-storage-config-rs-tuiconfig-load-484), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-531)

<a id="fn-src-storage-config-rs-appconfig-active_provider-675"></a>

#### `AppConfig::active_provider` — `pub` ([L675–L680](../../../../src/hyprpilot/storage/config.rs.html#675))

```rust,ignore
pub fn active_provider(&self) -> Option<&ProviderProfile>
```

- **What it does**: Executes `active provider` on `AppConfig`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::global_state`](../daemon/index.html#fn-src-daemon-rs-daemoncore-global_state-591), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-908), [`maybe_trigger_daemon_fetch`](../daemon/index.html#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1232), [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`resolve_profile_llm_provider`](../daemon/index.html#fn-src-daemon-rs-resolve_profile_llm_provider-2031), [`resolve_prompt_provider`](../daemon/index.html#fn-src-daemon-rs-resolve_prompt_provider-2185), [`NativeChatPane::sync_models_from_active_provider`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-sync_models_from_active_provider-2153), [`NativeChatPane::apply_global_state`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-apply_global_state-2195), [`TuiClient::handle_modal_key`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-9936)

<a id="fn-src-storage-config-rs-appconfig-effective_system_prompt-682"></a>

#### `AppConfig::effective_system_prompt` — `pub` ([L682–L684](../../../../src/hyprpilot/storage/config.rs.html#682))

```rust,ignore
pub fn effective_system_prompt(&self) -> Option<String>
```

- **What it does**: Executes `effective system prompt` on `AppConfig`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-9936)

<a id="fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-687"></a>

#### `AppConfig::ensure_telemetry_install_id` — `pub` ([L687–L692](../../../../src/hyprpilot/storage/config.rs.html#687))

```rust,ignore
pub fn ensure_telemetry_install_id(&mut self) -> &str
```

- **What it does**: Ensures `telemetry_install_id` holds a valid random UUIDv4 and returns it.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::new`](../daemon/index.html#fn-src-daemon-rs-daemoncore-new-512), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`TuiClient::execute_vim_command`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`AppConfig::load`](#fn-src-storage-config-rs-appconfig-load-531)

<a id="fn-src-storage-config-rs-backup_unloadable_config-697"></a>

#### `backup_unloadable_config` — `private` ([L697–L728](../../../../src/hyprpilot/storage/config.rs.html#697))

```rust,ignore
fn backup_unloadable_config(path: &Path, err: &anyhow::Error)
```

- **What it does**: Copies a config file that failed to load to `<name>.broken-<unix-secs>` before defaults are used, so a later save cannot destroy the only copy of the user's settings.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiConfig::load_or_recover`](#fn-src-storage-config-rs-tuiconfig-load_or_recover-510), [`AppConfig::load_or_recover`](#fn-src-storage-config-rs-appconfig-load_or_recover-652), [`[test] unloadable_config_is_backed_up_privately_before_defaults_are_used`](#fn-src-storage-config-rs-unloadable_config_is_backed_up_privately_before_defaults_are_used-879)

<a id="fn-src-storage-config-rs-write_atomic_file-730"></a>

#### `write_atomic_file` — `private` ([L730–L770](../../../../src/hyprpilot/storage/config.rs.html#730))

```rust,ignore
fn write_atomic_file(path: &Path, contents: &str, private: bool) -> Result<()>
```

- **What it does**: Executes `write atomic file`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiConfig::save`](#fn-src-storage-config-rs-tuiconfig-save-520), [`write_private_file`](#fn-src-storage-config-rs-write_private_file-772)

<a id="fn-src-storage-config-rs-write_private_file-772"></a>

#### `write_private_file` — `pub` ([L772–L774](../../../../src/hyprpilot/storage/config.rs.html#772))

```rust,ignore
pub fn write_private_file(path: &Path, contents: &str) -> Result<()>
```

- **What it does**: Executes `write private file`; calls `write_atomic_file`.
- **Calls**: [`write_atomic_file`](#fn-src-storage-config-rs-write_atomic_file-730)
- **Called by**: [`AppConfig::save`](#fn-src-storage-config-rs-appconfig-save-662)

<a id="fn-src-storage-config-rs-format_hyprland_hotkey-778"></a>

#### `format_hyprland_hotkey` — `pub` ([L778–L799](../../../../src/hyprpilot/storage/config.rs.html#778))

```rust,ignore
pub fn format_hyprland_hotkey(raw: &str) -> (String, String)
```

- **What it does**: Normalizes a user hotkey like "Alt + Space" or "SUPER+SHIFT+A" into (ML4W Lua format, standard Hyprland conf format).
- **Calls**: *none (leaf)*
- **Called by**: [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`build_hotkey_selector_row`](../gui/index.html#fn-src-ui-settings-rs-build_hotkey_selector_row-2462), [`[test] hotkey_formatting_handles_common_variants`](#fn-src-storage-config-rs-hotkey_formatting_handles_common_variants-834), [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-675), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-703)

### Unit / Integration Tests

<a id="fn-src-storage-config-rs-layout_presets_validate_names_and_ratios-806"></a>
- **`layout_presets_validate_names_and_ratios`** ([L806–L831](../../../../src/hyprpilot/storage/config.rs.html#806)) — Automated test verifying: layout presets validate names and ratios. Exercises: [`TuiConfig::current_layout`](#fn-src-storage-config-rs-tuiconfig-current_layout-446), [`TuiConfig::apply_layout`](#fn-src-storage-config-rs-tuiconfig-apply_layout-454), [`TuiConfig::normalize_layout_name`](#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-437)
<a id="fn-src-storage-config-rs-hotkey_formatting_handles_common_variants-834"></a>
- **`hotkey_formatting_handles_common_variants`** ([L834–L854](../../../../src/hyprpilot/storage/config.rs.html#834)) — Automated test verifying: hotkey formatting handles common variants. Exercises: [`format_hyprland_hotkey`](#fn-src-storage-config-rs-format_hyprland_hotkey-778)
<a id="fn-src-storage-config-rs-older_app_config_defaults_gui_zoom_to_one_hundred_percent-857"></a>
- **`older_app_config_defaults_gui_zoom_to_one_hundred_percent`** ([L857–L863](../../../../src/hyprpilot/storage/config.rs.html#857)) — Automated test verifying: older app config defaults gui zoom to one hundred percent. Exercises: *self-contained*
<a id="fn-src-storage-config-rs-local_provider_endpoint_must_be_loopback-866"></a>
- **`local_provider_endpoint_must_be_loopback`** ([L866–L876](../../../../src/hyprpilot/storage/config.rs.html#866)) — Automated test verifying: local provider endpoint must be loopback. Exercises: [`ProviderProfile::is_loopback_endpoint`](#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70), [`default_providers`](#fn-src-storage-config-rs-default_providers-231)
<a id="fn-src-storage-config-rs-unloadable_config_is_backed_up_privately_before_defaults_are_used-879"></a>
- **`unloadable_config_is_backed_up_privately_before_defaults_are_used`** ([L879–L913](../../../../src/hyprpilot/storage/config.rs.html#879)) — Automated test verifying: unloadable config is backed up privately before defaults are used. Exercises: [`backup_unloadable_config`](#fn-src-storage-config-rs-backup_unloadable_config-697)
<a id="fn-src-storage-config-rs-keyring_dehydrate_and_hydrate_preserve_secrets_safely-916"></a>
- **`keyring_dehydrate_and_hydrate_preserve_secrets_safely`** ([L916–L952](../../../../src/hyprpilot/storage/config.rs.html#916)) — Automated test verifying: keyring dehydrate and hydrate preserve secrets safely. Exercises: [`AppConfig::dehydrate_secrets_with`](#fn-src-storage-config-rs-appconfig-dehydrate_secrets_with-592), [`AppConfig::hydrate_secrets_with`](#fn-src-storage-config-rs-appconfig-hydrate_secrets_with-625)

<a id="file-src-storage-db-rs"></a>

## File: `src/storage/db.rs` (805 lines) — [View Full Source](../../../../src/hyprpilot/storage/db.rs.html)

### Data Structures, Enums & Constants

- **`struct ConversationSummary`** (`pub`, [L10–L18](../../../../src/hyprpilot/storage/db.rs.html#10))
  - *Fields*: `id: i64`, `title: String`, `provider_id: String`, `model: String`, `updated_at: String`, `pinned: bool`, `parent_conversation_id: Option<i64>`
- **`struct ChatMessage`** (`pub`, [L21–L29](../../../../src/hyprpilot/storage/db.rs.html#21))
  - *Fields*: `id: i64`, `conversation_id: i64`, `role: String`, `content: String`, `model: Option<String>`, `stats_json: Option<String>`, `created_at: String`
- **`struct HistoryDb`** (`pub`, [L31–L33](../../../../src/hyprpilot/storage/db.rs.html#31))
  - *Fields*: `conn: Connection`
- **`struct SyncedMessage`** (`pub`, [L611–L619](../../../../src/hyprpilot/storage/db.rs.html#611))
  - *Fields*: `role: String`, `content: String`, `model: Option<String>`, `stats_json: Option<String>`, `created_at: String`
- **`struct SyncedConversation`** (`pub`, [L622–L631](../../../../src/hyprpilot/storage/db.rs.html#622))
  - *Fields*: `sync_id: String`, `title: String`, `provider_id: String`, `model: String`, `updated_at: String`, `pinned: bool`, `messages: Vec<SyncedMessage>`

### Functions & Methods (with Call Graph)

<a id="fn-src-storage-db-rs-historydb-open_default-36"></a>

#### `HistoryDb::open_default` — `pub` ([L36–L40](../../../../src/hyprpilot/storage/db.rs.html#36))

```rust,ignore
pub fn open_default() -> Result<Self>
```

- **What it does**: Opens modal/resource for `open default` on `HistoryDb`; calls `data_dir`.
- **Calls**: [`data_dir`](#fn-src-storage-config-rs-data_dir-353)
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-908), [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-143), [`NativeChatPane::new_with_sync`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-192), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`TuiClient::execute_vim_command`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-9936)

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
- **Calls**: [`data_dir`](#fn-src-storage-config-rs-data_dir-353)
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-historydb-init_schema-57"></a>

#### `HistoryDb::init_schema` — `private` ([L57–L167](../../../../src/hyprpilot/storage/db.rs.html#57))

```rust,ignore
fn init_schema(&self) -> Result<()>
```

- **What it does**: Executes `init schema` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`HistoryDb::open`](#fn-src-storage-db-rs-historydb-open-42)

<a id="fn-src-storage-db-rs-historydb-checkpoint_wal-169"></a>

#### `HistoryDb::checkpoint_wal` — `pub` ([L169–L171](../../../../src/hyprpilot/storage/db.rs.html#169))

```rust,ignore
pub fn checkpoint_wal(&self)
```

- **What it does**: Executes `checkpoint wal` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`trigger_daemon_shutdown`](../daemon/index.html#fn-src-daemon-rs-trigger_daemon_shutdown-884), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-908)

<a id="fn-src-storage-db-rs-historydb-create_conversation-173"></a>

#### `HistoryDb::create_conversation` — `pub` ([L173–L187](../../../../src/hyprpilot/storage/db.rs.html#173))

```rust,ignore
pub fn create_conversation( &self, title: &str, provider_id: &str, model: &str, ) -> Result<i64>
```

- **What it does**: Executes `create conversation` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](../daemon/index.html#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4608), [`[test] daemon_executes_native_openai_tool_call_end_to_end`](../daemon/index.html#fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-4800), [`[test] daemon_runs_more_than_eight_tool_steps_without_stopping`](../daemon/index.html#fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4991), [`[test] run_failover_test_stream`](../daemon/index.html#fn-src-daemon-rs-run_failover_test_stream-5278), [`[test] refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt`](../daemon/index.html#fn-src-daemon-rs-refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt-5559), [`[test] daemon_select_conversation_stays_responsive_during_active_stream_and_prompt`](../daemon/index.html#fn-src-daemon-rs-daemon_select_conversation_stays_responsive_during_active_stream_and_prompt-5626), [`[test] daemon_discovers_and_executes_mcp_tool_end_to_end`](../daemon/index.html#fn-src-daemon-rs-daemon_discovers_and_executes_mcp_tool_end_to_end-5795), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-9936), [`HistoryDb::branch_conversation`](#fn-src-storage-db-rs-historydb-branch_conversation-381), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-691), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-726), [`[test] paged_history_and_body_search_beyond_limit`](#fn-src-storage-db-rs-paged_history_and_body_search_beyond_limit-760), [`[test] recent_user_messages_and_counts_since_id`](#fn-src-storage-db-rs-recent_user_messages_and_counts_since_id-787), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-226)

<a id="fn-src-storage-db-rs-historydb-get_conversation-189"></a>

#### `HistoryDb::get_conversation` — `pub` ([L189–L196](../../../../src/hyprpilot/storage/db.rs.html#189))

```rust,ignore
pub fn get_conversation(&self, id: i64) -> Result<Option<ConversationSummary>>
```

- **What it does**: Executes `get conversation` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::conversation_view`](../daemon/index.html#fn-src-daemon-rs-daemoncore-conversation_view-693), [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`regenerate_in_daemon`](../daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-2388), [`resolve_conv_title`](../daemon/index.html#fn-src-daemon-rs-resolve_conv_title-3690), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2820), [`HistoryDb::branch_conversation`](#fn-src-storage-db-rs-historydb-branch_conversation-381), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-726)

<a id="fn-src-storage-db-rs-historydb-rename_conversation-198"></a>

#### `HistoryDb::rename_conversation` — `pub` ([L198–L208](../../../../src/hyprpilot/storage/db.rs.html#198))

```rust,ignore
pub fn rename_conversation(&self, id: i64, title: &str) -> Result<()>
```

- **What it does**: Executes `rename conversation` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-726)

<a id="fn-src-storage-db-rs-historydb-set_conversation_pinned-210"></a>

#### `HistoryDb::set_conversation_pinned` — `pub` ([L210–L216](../../../../src/hyprpilot/storage/db.rs.html#210))

```rust,ignore
pub fn set_conversation_pinned(&self, id: i64, pinned: bool) -> Result<()>
```

- **What it does**: Executes `set conversation pinned` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-726)

<a id="fn-src-storage-db-rs-historydb-update_conversation_meta-218"></a>

#### `HistoryDb::update_conversation_meta` — `pub` ([L218–L238](../../../../src/hyprpilot/storage/db.rs.html#218))

```rust,ignore
pub fn update_conversation_meta( &self, id: i64, title: Option<&str>, provider_id: &str, model: &str, ) -> Result<()>
```

- **What it does**: Executes `update conversation meta` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-2712)

<a id="fn-src-storage-db-rs-historydb-add_message-240"></a>

#### `HistoryDb::add_message` — `pub` ([L240–L242](../../../../src/hyprpilot/storage/db.rs.html#240))

```rust,ignore
pub fn add_message(&self, conversation_id: i64, role: &str, content: &str) -> Result<i64>
```

- **What it does**: Executes `add message` on `HistoryDb`; calls `HistoryDb::add_message_with_meta`.
- **Calls**: [`HistoryDb::add_message_with_meta`](#fn-src-storage-db-rs-historydb-add_message_with_meta-244)
- **Called by**: [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](../daemon/index.html#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4608), [`[test] daemon_executes_native_openai_tool_call_end_to_end`](../daemon/index.html#fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-4800), [`[test] daemon_runs_more_than_eight_tool_steps_without_stopping`](../daemon/index.html#fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4991), [`[test] run_failover_test_stream`](../daemon/index.html#fn-src-daemon-rs-run_failover_test_stream-5278), [`[test] refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt`](../daemon/index.html#fn-src-daemon-rs-refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt-5559), [`[test] daemon_select_conversation_stays_responsive_during_active_stream_and_prompt`](../daemon/index.html#fn-src-daemon-rs-daemon_select_conversation_stays_responsive_during_active_stream_and_prompt-5626), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-9936), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-691), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-726), [`[test] paged_history_and_body_search_beyond_limit`](#fn-src-storage-db-rs-paged_history_and_body_search_beyond_limit-760), [`[test] recent_user_messages_and_counts_since_id`](#fn-src-storage-db-rs-recent_user_messages_and_counts_since_id-787), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-226)

<a id="fn-src-storage-db-rs-historydb-add_message_with_meta-244"></a>

#### `HistoryDb::add_message_with_meta` — `pub` ([L244–L264](../../../../src/hyprpilot/storage/db.rs.html#244))

```rust,ignore
pub fn add_message_with_meta( &self, conversation_id: i64, role: &str, content: &str, model: Option<&str>, stats_json: Option<&str>, ) -> Result<i64>
```

- **What it does**: Executes `add message with meta` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-2712), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-240), [`HistoryDb::upsert_regenerated_assistant`](#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-266), [`HistoryDb::branch_conversation`](#fn-src-storage-db-rs-historydb-branch_conversation-381), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-726)

<a id="fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-266"></a>

#### `HistoryDb::upsert_regenerated_assistant` — `pub` ([L266–L275](../../../../src/hyprpilot/storage/db.rs.html#266))

```rust,ignore
pub fn upsert_regenerated_assistant( &self, conversation_id: i64, content: &str, model: Option<&str>, stats_json: Option<&str>, ) -> Result<i64>
```

- **What it does**: Executes `upsert regenerated assistant` on `HistoryDb`; calls `HistoryDb::delete_last_message_if_role`, `HistoryDb::add_message_with_meta`.
- **Calls**: [`HistoryDb::delete_last_message_if_role`](#fn-src-storage-db-rs-historydb-delete_last_message_if_role-590), [`HistoryDb::add_message_with_meta`](#fn-src-storage-db-rs-historydb-add_message_with_meta-244)
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-2712)

<a id="fn-src-storage-db-rs-historydb-list_conversations-277"></a>

#### `HistoryDb::list_conversations` — `pub` ([L277–L280](../../../../src/hyprpilot/storage/db.rs.html#277))

```rust,ignore
pub fn list_conversations(&self, query: &str) -> Result<Vec<ConversationSummary>>
```

- **What it does**: Executes `list conversations` on `HistoryDb`; calls `HistoryDb::list_conversations_paged`.
- **Calls**: [`HistoryDb::list_conversations_paged`](#fn-src-storage-db-rs-historydb-list_conversations_paged-284)
- **Called by**: [`DaemonCore::global_state`](../daemon/index.html#fn-src-daemon-rs-daemoncore-global_state-591), [`NativeChatPane::new_with_sync`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-192), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-691), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-726)

<a id="fn-src-storage-db-rs-historydb-list_conversations_paged-284"></a>

#### `HistoryDb::list_conversations_paged` — `pub` ([L284–L326](../../../../src/hyprpilot/storage/db.rs.html#284))

```rust,ignore
pub fn list_conversations_paged( &self, query: &str, limit: usize, offset: usize, ) -> Result<(Vec<ConversationSummary>, bool)>
```

- **What it does**: Queries conversations (including message bodies when `query` is non-empty) with pagination. Returns `(page, has_more)`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`NativeChatPane::refresh_history`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-refresh_history-2414), [`HistoryDb::list_conversations`](#fn-src-storage-db-rs-historydb-list_conversations-277), [`[test] paged_history_and_body_search_beyond_limit`](#fn-src-storage-db-rs-paged_history_and_body_search_beyond_limit-760)

<a id="fn-src-storage-db-rs-historydb-get_messages-328"></a>

#### `HistoryDb::get_messages` — `pub` ([L328–L351](../../../../src/hyprpilot/storage/db.rs.html#328))

```rust,ignore
pub fn get_messages(&self, conversation_id: i64) -> Result<Vec<ChatMessage>>
```

- **What it does**: Executes `get messages` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::conversation_view`](../daemon/index.html#fn-src-daemon-rs-daemoncore-conversation_view-693), [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`regenerate_in_daemon`](../daemon/index.html#fn-src-daemon-rs-regenerate_in_daemon-2388), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2820), [`HistoryDb::branch_conversation`](#fn-src-storage-db-rs-historydb-branch_conversation-381), [`HistoryDb::export_conversations_for_sync`](#fn-src-storage-db-rs-historydb-export_conversations_for_sync-427), [`HistoryDb::import_synced_conversation`](#fn-src-storage-db-rs-historydb-import_synced_conversation-490), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-691), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-726), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-226)

<a id="fn-src-storage-db-rs-historydb-recent_user_messages-354"></a>

#### `HistoryDb::recent_user_messages` — `pub` ([L354–L366](../../../../src/hyprpilot/storage/db.rs.html#354))

```rust,ignore
pub fn recent_user_messages(&self, limit: usize) -> Result<Vec<(i64, String)>>
```

- **What it does**: Returns up to `limit` most recent user messages in chronological `(id, content)` order.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_user_profile_refresh`](../daemon/index.html#fn-src-daemon-rs-spawn_user_profile_refresh-2095), [`[test] recent_user_messages_and_counts_since_id`](#fn-src-storage-db-rs-recent_user_messages_and_counts_since_id-787)

<a id="fn-src-storage-db-rs-historydb-count_user_messages_since-369"></a>

#### `HistoryDb::count_user_messages_since` — `pub` ([L369–L376](../../../../src/hyprpilot/storage/db.rs.html#369))

```rust,ignore
pub fn count_user_messages_since(&self, after_id: i64) -> Result<usize>
```

- **What it does**: Counts user messages stored with `id > after_id`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_user_profile_refresh`](../daemon/index.html#fn-src-daemon-rs-spawn_user_profile_refresh-2095), [`[test] recent_user_messages_and_counts_since_id`](#fn-src-storage-db-rs-recent_user_messages_and_counts_since_id-787)

<a id="fn-src-storage-db-rs-historydb-branch_conversation-381"></a>

#### `HistoryDb::branch_conversation` — `pub` ([L381–L403](../../../../src/hyprpilot/storage/db.rs.html#381))

```rust,ignore
pub fn branch_conversation(&self, source: i64, keep: usize, title: &str) -> Result<i64>
```

- **What it does**: Copies the first `keep` messages of `source` into a new conversation titled `title` (one transaction) and returns its id. The original chat is left untouched, so editing an earlier prompt never destroys the replies that followed it.
- **Calls**: [`HistoryDb::get_conversation`](#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-328), [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message_with_meta`](#fn-src-storage-db-rs-historydb-add_message_with_meta-244)
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-726)

<a id="fn-src-storage-db-rs-historydb-delete_conversation-405"></a>

#### `HistoryDb::delete_conversation` — `pub` ([L405–L425](../../../../src/hyprpilot/storage/db.rs.html#405))

```rust,ignore
pub fn delete_conversation(&self, id: i64) -> Result<()>
```

- **What it does**: Deletes persisted record for `delete conversation` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](../daemon/index.html#fn-src-daemon-rs-handle_daemon_cmd-1310), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-691)

<a id="fn-src-storage-db-rs-historydb-export_conversations_for_sync-427"></a>

#### `HistoryDb::export_conversations_for_sync` — `pub` ([L427–L476](../../../../src/hyprpilot/storage/db.rs.html#427))

```rust,ignore
pub fn export_conversations_for_sync(&self) -> Result<Vec<SyncedConversation>>
```

- **What it does**: Executes `export conversations for sync` on `HistoryDb`; calls `HistoryDb::get_messages`.
- **Calls**: [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-328)
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-historydb-list_sync_tombstones-478"></a>

#### `HistoryDb::list_sync_tombstones` — `pub` ([L478–L488](../../../../src/hyprpilot/storage/db.rs.html#478))

```rust,ignore
pub fn list_sync_tombstones(&self) -> Result<Vec<(String, String)>>
```

- **What it does**: Executes `list sync tombstones` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-historydb-import_synced_conversation-490"></a>

#### `HistoryDb::import_synced_conversation` — `pub` ([L490–L580](../../../../src/hyprpilot/storage/db.rs.html#490))

```rust,ignore
pub fn import_synced_conversation(&self, remote: &SyncedConversation) -> Result<()>
```

- **What it does**: Executes `import synced conversation` on `HistoryDb`; calls `HistoryDb::get_messages`.
- **Calls**: [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-328)
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-historydb-apply_synced_tombstone-582"></a>

#### `HistoryDb::apply_synced_tombstone` — `pub` ([L582–L588](../../../../src/hyprpilot/storage/db.rs.html#582))

```rust,ignore
pub fn apply_synced_tombstone(&self, sync_id: &str) -> Result<()>
```

- **What it does**: Executes `apply synced tombstone` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-historydb-delete_last_message_if_role-590"></a>

#### `HistoryDb::delete_last_message_if_role` — `pub` ([L590–L607](../../../../src/hyprpilot/storage/db.rs.html#590))

```rust,ignore
pub fn delete_last_message_if_role(&self, conversation_id: i64, role: &str) -> Result<bool>
```

- **What it does**: Deletes persisted record for `delete last message if role` on `HistoryDb`.
- **Calls**: *none (leaf)*
- **Called by**: [`HistoryDb::upsert_regenerated_assistant`](#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-266), [`[test] crud_and_search_work`](#fn-src-storage-db-rs-crud_and_search_work-691), [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-226)

<a id="fn-src-storage-db-rs-map_summary-633"></a>

#### `map_summary` — `private` ([L633–L643](../../../../src/hyprpilot/storage/db.rs.html#633))

```rust,ignore
fn map_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<ConversationSummary>
```

- **What it does**: Executes `map summary`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-storage-db-rs-derive_title_from_prompt-645"></a>

#### `derive_title_from_prompt` — `pub` ([L645–L684](../../../../src/hyprpilot/storage/db.rs.html#645))

```rust,ignore
pub fn derive_title_from_prompt(prompt: &str) -> String
```

- **What it does**: Executes `derive title from prompt`.
- **Calls**: *none (leaf)*
- **Called by**: [`start_prompt_in_daemon`](../daemon/index.html#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-9936), [`[test] branching_copies_a_prefix_and_keeps_the_original`](#fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-726)

### Unit / Integration Tests

<a id="fn-src-storage-db-rs-crud_and_search_work-691"></a>
- **`crud_and_search_work`** ([L691–L723](../../../../src/hyprpilot/storage/db.rs.html#691)) — Automated test verifying: crud and search work. Exercises: [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-240), [`HistoryDb::list_conversations`](#fn-src-storage-db-rs-historydb-list_conversations-277), [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-328), [`HistoryDb::delete_last_message_if_role`](#fn-src-storage-db-rs-historydb-delete_last_message_if_role-590), [`HistoryDb::delete_conversation`](#fn-src-storage-db-rs-historydb-delete_conversation-405)
<a id="fn-src-storage-db-rs-branching_copies_a_prefix_and_keeps_the_original-726"></a>
- **`branching_copies_a_prefix_and_keeps_the_original`** ([L726–L757](../../../../src/hyprpilot/storage/db.rs.html#726)) — Automated test verifying: branching copies a prefix and keeps the original. Exercises: [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-240), [`HistoryDb::add_message_with_meta`](#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`HistoryDb::branch_conversation`](#fn-src-storage-db-rs-historydb-branch_conversation-381), [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-328), [`HistoryDb::get_conversation`](#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::rename_conversation`](#fn-src-storage-db-rs-historydb-rename_conversation-198), [`HistoryDb::set_conversation_pinned`](#fn-src-storage-db-rs-historydb-set_conversation_pinned-210), [`HistoryDb::list_conversations`](#fn-src-storage-db-rs-historydb-list_conversations-277), [`derive_title_from_prompt`](#fn-src-storage-db-rs-derive_title_from_prompt-645)
<a id="fn-src-storage-db-rs-paged_history_and_body_search_beyond_limit-760"></a>
- **`paged_history_and_body_search_beyond_limit`** ([L760–L784](../../../../src/hyprpilot/storage/db.rs.html#760)) — Automated test verifying: paged history and body search beyond limit. Exercises: [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-240), [`HistoryDb::list_conversations_paged`](#fn-src-storage-db-rs-historydb-list_conversations_paged-284)
<a id="fn-src-storage-db-rs-recent_user_messages_and_counts_since_id-787"></a>
- **`recent_user_messages_and_counts_since_id`** ([L787–L804](../../../../src/hyprpilot/storage/db.rs.html#787)) — Automated test verifying: recent user messages and counts since id. Exercises: [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-240), [`HistoryDb::recent_user_messages`](#fn-src-storage-db-rs-historydb-recent_user_messages-354), [`HistoryDb::count_user_messages_since`](#fn-src-storage-db-rs-historydb-count_user_messages_since-369)

<a id="file-src-hyprland-mod-rs"></a>

## File: `src/hyprland/mod.rs` (935 lines) — [View Full Source](../../../../src/hyprpilot/hyprland/mod.rs.html)

> Hyprland compositor integration, multi-monitor geometry clamping, and Kitty font-zoom preservation.

### Data Structures, Enums & Constants

- **`struct SavedGeometry`** (`pub`, [L18–L29](../../../../src/hyprpilot/hyprland/mod.rs.html#18))
  - *Fields*: `x: i32`, `y: i32`, `width: i32`, `height: i32`, `fullscreen: bool`, `font_size: Option<f64>`, `cell_height_px: Option<f64>`
- **`struct HyprClient`** (`private`, [L32–L46](../../../../src/hyprpilot/hyprland/mod.rs.html#32))
  - *Fields*: `address: String`, `class: String`, `initial_class: String`, `title: String`, `at: [i32; 2]`, `size: [i32; 2]`, `fullscreen: i32`, `workspace: HyprWorkspaceRef`
- **`struct HyprWorkspaceRef`** (`private`, [L49–L55](../../../../src/hyprpilot/hyprland/mod.rs.html#49))
  - *Fields*: `id: i64`, `name: String`
- **`struct HyprMonitor`** (`private`, [L159–L166](../../../../src/hyprpilot/hyprland/mod.rs.html#159))
  - *Fields*: `x: i32`, `y: i32`, `width: i32`, `height: i32`, `focused: bool`
- **`struct HyprClientSnapshot`** (`pub`, [L279–L282](../../../../src/hyprpilot/hyprland/mod.rs.html#279))
  - *Fields*: `address: String`, `fullscreen: bool`
- **`const APP_ICON_SVG`** (`private`, [L770–L770](../../../../src/hyprpilot/hyprland/mod.rs.html#770))
  - *Purpose*: Scalable application icon, installed into the user's `hicolor` theme.

### Functions & Methods (with Call Graph)

<a id="fn-src-hyprland-mod-rs-geometry_path-57"></a>

#### `geometry_path` — `private` ([L57–L59](../../../../src/hyprpilot/hyprland/mod.rs.html#57))

```rust,ignore
fn geometry_path(filename: &str) -> PathBuf
```

- **What it does**: Executes `geometry path`; calls `state_dir`.
- **Calls**: [`state_dir`](#fn-src-storage-config-rs-state_dir-359)
- **Called by**: [`load_geometry_file`](#fn-src-hyprland-mod-rs-load_geometry_file-65), [`save_geometry_file`](#fn-src-hyprland-mod-rs-save_geometry_file-74)

<a id="fn-src-hyprland-mod-rs-load_geometry-61"></a>

#### `load_geometry` — `pub` ([L61–L63](../../../../src/hyprpilot/hyprland/mod.rs.html#61))

```rust,ignore
pub fn load_geometry() -> Option<SavedGeometry>
```

- **What it does**: Loads persisted data for `load geometry`; calls `load_geometry_file`.
- **Calls**: [`load_geometry_file`](#fn-src-hyprland-mod-rs-load_geometry_file-65)
- **Called by**: [`snapshot_client_geometry`](#fn-src-hyprland-mod-rs-snapshot_client_geometry-238)

<a id="fn-src-hyprland-mod-rs-load_geometry_file-65"></a>

#### `load_geometry_file` — `pub` ([L65–L68](../../../../src/hyprpilot/hyprland/mod.rs.html#65))

```rust,ignore
pub fn load_geometry_file(filename: &str) -> Option<SavedGeometry>
```

- **What it does**: Loads persisted data for `load geometry file`; calls `geometry_path`.
- **Calls**: [`geometry_path`](#fn-src-hyprland-mod-rs-geometry_path-57)
- **Called by**: [`load_geometry`](#fn-src-hyprland-mod-rs-load_geometry-61), [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-320), [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385), [`launch_tui_terminal_detached`](#fn-src-hyprland-mod-rs-launch_tui_terminal_detached-572)

<a id="fn-src-hyprland-mod-rs-save_geometry-70"></a>

#### `save_geometry` — `pub` ([L70–L72](../../../../src/hyprpilot/hyprland/mod.rs.html#70))

```rust,ignore
pub fn save_geometry(geom: &SavedGeometry) -> Result<()>
```

- **What it does**: Persists configuration/state for `save geometry`; calls `save_geometry_file`.
- **Calls**: [`save_geometry_file`](#fn-src-hyprland-mod-rs-save_geometry_file-74)
- **Called by**: [`snapshot_and_save_geometry`](#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-267)

<a id="fn-src-hyprland-mod-rs-save_geometry_file-74"></a>

#### `save_geometry_file` — `pub` ([L74–L81](../../../../src/hyprpilot/hyprland/mod.rs.html#74))

```rust,ignore
pub fn save_geometry_file(filename: &str, geom: &SavedGeometry) -> Result<()>
```

- **What it does**: Persists configuration/state for `save geometry file`; calls `geometry_path`.
- **Calls**: [`geometry_path`](#fn-src-hyprland-mod-rs-geometry_path-57)
- **Called by**: [`save_geometry`](#fn-src-hyprland-mod-rs-save_geometry-70), [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385)

<a id="fn-src-hyprland-mod-rs-run_hyprctl-83"></a>

#### `run_hyprctl` — `private` ([L83–L102](../../../../src/hyprpilot/hyprland/mod.rs.html#83))

```rust,ignore
fn run_hyprctl(args: &[&str]) -> Result<String>
```

- **What it does**: Executes `run hyprctl`.
- **Calls**: *none (leaf)*
- **Called by**: [`dispatch_focus_address`](#fn-src-hyprland-mod-rs-dispatch_focus_address-108), [`dispatch_toggle_fullscreen`](#fn-src-hyprland-mod-rs-dispatch_toggle_fullscreen-118), [`dispatch_close_address`](#fn-src-hyprland-mod-rs-dispatch_close_address-129), [`find_client_by_class`](#fn-src-hyprland-mod-rs-find_client_by_class-139), [`fetch_monitors`](#fn-src-hyprland-mod-rs-fetch_monitors-168), [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-213), [`fetch_active_workspace_id`](#fn-src-hyprland-mod-rs-fetch_active_workspace_id-301), [`dispatch_move_to_workspace`](#fn-src-hyprland-mod-rs-dispatch_move_to_workspace-307), [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-734)

<a id="fn-src-hyprland-mod-rs-is_lua_config-104"></a>

#### `is_lua_config` — `private` ([L104–L106](../../../../src/hyprpilot/hyprland/mod.rs.html#104))

```rust,ignore
fn is_lua_config() -> bool
```

- **What it does**: Executes `is lua config`; calls `hypr_config_dir`.
- **Calls**: [`hypr_config_dir`](#fn-src-hyprland-mod-rs-hypr_config_dir-624)
- **Called by**: [`dispatch_focus_address`](#fn-src-hyprland-mod-rs-dispatch_focus_address-108), [`dispatch_toggle_fullscreen`](#fn-src-hyprland-mod-rs-dispatch_toggle_fullscreen-118), [`dispatch_close_address`](#fn-src-hyprland-mod-rs-dispatch_close_address-129), [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-213), [`dispatch_move_to_workspace`](#fn-src-hyprland-mod-rs-dispatch_move_to_workspace-307)

<a id="fn-src-hyprland-mod-rs-dispatch_focus_address-108"></a>

#### `dispatch_focus_address` — `private` ([L108–L116](../../../../src/hyprpilot/hyprland/mod.rs.html#108))

```rust,ignore
fn dispatch_focus_address(address: &str)
```

- **What it does**: Executes `dispatch focus address`; calls `is_lua_config`, `run_hyprctl`.
- **Calls**: [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-104), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-83)
- **Called by**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-320)

<a id="fn-src-hyprland-mod-rs-dispatch_toggle_fullscreen-118"></a>

#### `dispatch_toggle_fullscreen` — `private` ([L118–L127](../../../../src/hyprpilot/hyprland/mod.rs.html#118))

```rust,ignore
fn dispatch_toggle_fullscreen()
```

- **What it does**: Executes `dispatch toggle fullscreen`; calls `is_lua_config`, `run_hyprctl`.
- **Calls**: [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-104), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-83)
- **Called by**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-320)

<a id="fn-src-hyprland-mod-rs-dispatch_close_address-129"></a>

#### `dispatch_close_address` — `private` ([L129–L137](../../../../src/hyprpilot/hyprland/mod.rs.html#129))

```rust,ignore
fn dispatch_close_address(address: &str)
```

- **What it does**: Executes `dispatch close address`; calls `is_lua_config`, `run_hyprctl`.
- **Calls**: [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-104), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-83)
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385)

<a id="fn-src-hyprland-mod-rs-find_client_by_class-139"></a>

#### `find_client_by_class` — `private` ([L139–L152](../../../../src/hyprpilot/hyprland/mod.rs.html#139))

```rust,ignore
fn find_client_by_class(class_id: &str, preferred_title: Option<&str>) -> Result<Option<HyprClient>>
```

- **What it does**: Executes `find client by class`; calls `run_hyprctl`.
- **Calls**: [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-83)
- **Called by**: [`find_hyprpilot_client`](#fn-src-hyprland-mod-rs-find_hyprpilot_client-154), [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-320), [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385)

<a id="fn-src-hyprland-mod-rs-find_hyprpilot_client-154"></a>

#### `find_hyprpilot_client` — `private` ([L154–L156](../../../../src/hyprpilot/hyprland/mod.rs.html#154))

```rust,ignore
fn find_hyprpilot_client() -> Result<Option<HyprClient>>
```

- **What it does**: Executes `find hyprpilot client`; calls `find_client_by_class`.
- **Calls**: [`find_client_by_class`](#fn-src-hyprland-mod-rs-find_client_by_class-139)
- **Called by**: [`snapshot_and_save_geometry`](#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-267), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-354)

<a id="fn-src-hyprland-mod-rs-fetch_monitors-168"></a>

#### `fetch_monitors` — `private` ([L168–L173](../../../../src/hyprpilot/hyprland/mod.rs.html#168))

```rust,ignore
fn fetch_monitors() -> Vec<HyprMonitor>
```

- **What it does**: Asynchronously fetches `fetch monitors`; calls `run_hyprctl`.
- **Calls**: [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-83)
- **Called by**: [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-213)

<a id="fn-src-hyprland-mod-rs-clamp_geometry_to_monitor_bounds-175"></a>

#### `clamp_geometry_to_monitor_bounds` — `pub` ([L175–L211](../../../../src/hyprpilot/hyprland/mod.rs.html#175))

```rust,ignore
pub fn clamp_geometry_to_monitor_bounds( geom: &SavedGeometry, monitors: &[(i32, i32, i32, i32, bool)], ) -> SavedGeometry
```

- **What it does**: Clamps bounds for `clamp geometry to monitor bounds`.
- **Calls**: *none (leaf)*
- **Called by**: [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-213), [`[test] clamps_offscreen_geometry_to_focused_monitor`](#fn-src-hyprland-mod-rs-clamps_offscreen_geometry_to_focused_monitor-918)

<a id="fn-src-hyprland-mod-rs-apply_geometry_to_address-213"></a>

#### `apply_geometry_to_address` — `private` ([L213–L236](../../../../src/hyprpilot/hyprland/mod.rs.html#213))

```rust,ignore
fn apply_geometry_to_address(address: &str, geom: &SavedGeometry)
```

- **What it does**: Executes `apply geometry to address`; calls `fetch_monitors`, `clamp_geometry_to_monitor_bounds`, `is_lua_config`, `run_hyprctl`.
- **Calls**: [`fetch_monitors`](#fn-src-hyprland-mod-rs-fetch_monitors-168), [`clamp_geometry_to_monitor_bounds`](#fn-src-hyprland-mod-rs-clamp_geometry_to_monitor_bounds-175), [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-104), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-83)
- **Called by**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-320)

<a id="fn-src-hyprland-mod-rs-snapshot_client_geometry-238"></a>

#### `snapshot_client_geometry` — `private` ([L238–L256](../../../../src/hyprpilot/hyprland/mod.rs.html#238))

```rust,ignore
fn snapshot_client_geometry(client: &HyprClient) -> SavedGeometry
```

- **What it does**: Executes `snapshot client geometry`; calls `load_geometry`.
- **Calls**: [`load_geometry`](#fn-src-hyprland-mod-rs-load_geometry-61)
- **Called by**: [`snapshot_and_save_geometry`](#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-267), [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385)

<a id="fn-src-hyprland-mod-rs-send_ipc_command-258"></a>

#### `send_ipc_command` — `pub` ([L258–L265](../../../../src/hyprpilot/hyprland/mod.rs.html#258))

```rust,ignore
pub fn send_ipc_command(cmd: &str) -> bool
```

- **What it does**: Serializes and transmits `send ipc command`; calls `socket_path`.
- **Calls**: [`socket_path`](#fn-src-storage-config-rs-socket_path-386)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-21), [`hide_window`](#fn-src-hyprland-mod-rs-hide_window-284), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-354)

<a id="fn-src-hyprland-mod-rs-snapshot_and_save_geometry-267"></a>

#### `snapshot_and_save_geometry` — `pub` ([L267–L277](../../../../src/hyprpilot/hyprland/mod.rs.html#267))

```rust,ignore
pub fn snapshot_and_save_geometry() -> Result<Option<HyprClientSnapshot>>
```

- **What it does**: Executes `snapshot and save geometry`; calls `find_hyprpilot_client`, `snapshot_client_geometry`, `save_geometry`.
- **Calls**: [`find_hyprpilot_client`](#fn-src-hyprland-mod-rs-find_hyprpilot_client-154), [`snapshot_client_geometry`](#fn-src-hyprland-mod-rs-snapshot_client_geometry-238), [`save_geometry`](#fn-src-hyprland-mod-rs-save_geometry-70)
- **Called by**: [`hide_to_background`](../gui/index.html#fn-src-ui-window-rs-hide_to_background-1569), [`hide_window`](#fn-src-hyprland-mod-rs-hide_window-284), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-354)

<a id="fn-src-hyprland-mod-rs-hide_window-284"></a>

#### `hide_window` — `pub` ([L284–L292](../../../../src/hyprpilot/hyprland/mod.rs.html#284))

```rust,ignore
pub fn hide_window() -> Result<()>
```

- **What it does**: Executes `hide window`; calls `snapshot_and_save_geometry`, `send_ipc_command`.
- **Calls**: [`snapshot_and_save_geometry`](#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-267), [`send_ipc_command`](#fn-src-hyprland-mod-rs-send_ipc_command-258)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-21)

<a id="fn-src-hyprland-mod-rs-restore_geometry_when_mapped-294"></a>

#### `restore_geometry_when_mapped` — `pub` ([L294–L299](../../../../src/hyprpilot/hyprland/mod.rs.html#294))

```rust,ignore
pub fn restore_geometry_when_mapped()
```

- **What it does**: Executes `restore geometry when mapped`; calls `restore_geometry_for`.
- **Calls**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-320)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-21), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-354)

<a id="fn-src-hyprland-mod-rs-fetch_active_workspace_id-301"></a>

#### `fetch_active_workspace_id` — `private` ([L301–L305](../../../../src/hyprpilot/hyprland/mod.rs.html#301))

```rust,ignore
fn fetch_active_workspace_id() -> Option<i64>
```

- **What it does**: Asynchronously fetches `fetch active workspace id`; calls `run_hyprctl`.
- **Calls**: [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-83)
- **Called by**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-320)

<a id="fn-src-hyprland-mod-rs-dispatch_move_to_workspace-307"></a>

#### `dispatch_move_to_workspace` — `private` ([L307–L318](../../../../src/hyprpilot/hyprland/mod.rs.html#307))

```rust,ignore
fn dispatch_move_to_workspace(address: &str, ws_id: i64)
```

- **What it does**: Executes `dispatch move to workspace`; calls `is_lua_config`, `run_hyprctl`.
- **Calls**: [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-104), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-83)
- **Called by**: [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-320)

<a id="fn-src-hyprland-mod-rs-restore_geometry_for-320"></a>

#### `restore_geometry_for` — `private` ([L320–L352](../../../../src/hyprpilot/hyprland/mod.rs.html#320))

```rust,ignore
fn restore_geometry_for(class_id: &str, preferred_title: Option<&str>, geom_file: &str)
```

- **What it does**: Executes `restore geometry for`; calls `load_geometry_file`, `fetch_active_workspace_id`, `find_client_by_class`, `dispatch_move_to_workspace`.
- **Calls**: [`load_geometry_file`](#fn-src-hyprland-mod-rs-load_geometry_file-65), [`fetch_active_workspace_id`](#fn-src-hyprland-mod-rs-fetch_active_workspace_id-301), [`find_client_by_class`](#fn-src-hyprland-mod-rs-find_client_by_class-139), [`dispatch_move_to_workspace`](#fn-src-hyprland-mod-rs-dispatch_move_to_workspace-307), [`apply_geometry_to_address`](#fn-src-hyprland-mod-rs-apply_geometry_to_address-213), [`dispatch_focus_address`](#fn-src-hyprland-mod-rs-dispatch_focus_address-108), [`dispatch_toggle_fullscreen`](#fn-src-hyprland-mod-rs-dispatch_toggle_fullscreen-118)
- **Called by**: [`restore_geometry_when_mapped`](#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-294), [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385)

<a id="fn-src-hyprland-mod-rs-toggle_or_launch-354"></a>

#### `toggle_or_launch` — `pub` ([L354–L383](../../../../src/hyprpilot/hyprland/mod.rs.html#354))

```rust,ignore
pub fn toggle_or_launch() -> Result<()>
```

- **What it does**: Toggles state for `toggle or launch`; calls `send_ipc_command`, `gui_binary_available`, `toggle_tui_or_launch`, `launch_hyprpilot_detached`.
- **Calls**: [`send_ipc_command`](#fn-src-hyprland-mod-rs-send_ipc_command-258), [`gui_binary_available`](#fn-src-hyprland-mod-rs-gui_binary_available-539), [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385), [`launch_hyprpilot_detached`](#fn-src-hyprland-mod-rs-launch_hyprpilot_detached-551), [`find_hyprpilot_client`](#fn-src-hyprland-mod-rs-find_hyprpilot_client-154), [`snapshot_and_save_geometry`](#fn-src-hyprland-mod-rs-snapshot_and_save_geometry-267), [`restore_geometry_when_mapped`](#fn-src-hyprland-mod-rs-restore_geometry_when_mapped-294)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-21)

<a id="fn-src-hyprland-mod-rs-toggle_tui_or_launch-385"></a>

#### `toggle_tui_or_launch` — `pub` ([L385–L448](../../../../src/hyprpilot/hyprland/mod.rs.html#385))

```rust,ignore
pub fn toggle_tui_or_launch() -> Result<()>
```

- **What it does**: Toggles state for `toggle tui or launch`; calls `resolve_sibling_bin`, `find_client_by_class`, `snapshot_client_geometry`, `load_geometry_file`.
- **Calls**: [`resolve_sibling_bin`](#fn-src-hyprland-mod-rs-resolve_sibling_bin-506), [`find_client_by_class`](#fn-src-hyprland-mod-rs-find_client_by_class-139), [`snapshot_client_geometry`](#fn-src-hyprland-mod-rs-snapshot_client_geometry-238), [`load_geometry_file`](#fn-src-hyprland-mod-rs-load_geometry_file-65), [`read_kitty_lines`](#fn-src-hyprland-mod-rs-read_kitty_lines-456), [`compute_zoomed_font_size`](#fn-src-hyprland-mod-rs-compute_zoomed_font_size-501), [`save_geometry_file`](#fn-src-hyprland-mod-rs-save_geometry_file-74), [`dispatch_close_address`](#fn-src-hyprland-mod-rs-dispatch_close_address-129), [`kitty_socket_path`](#fn-src-hyprland-mod-rs-kitty_socket_path-450), [`launch_tui_terminal_detached`](#fn-src-hyprland-mod-rs-launch_tui_terminal_detached-572), [`restore_geometry_for`](#fn-src-hyprland-mod-rs-restore_geometry_for-320), [`default_kitty_font_size`](#fn-src-hyprland-mod-rs-default_kitty_font_size-482)
- **Called by**: [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-354), [`src/bin/hyprpilot-toggle.rs::main`](#fn-src-bin-hyprpilot-toggle-rs-main-3)

<a id="fn-src-hyprland-mod-rs-kitty_socket_path-450"></a>

#### `kitty_socket_path` — `private` ([L450–L454](../../../../src/hyprpilot/hyprland/mod.rs.html#450))

```rust,ignore
fn kitty_socket_path() -> PathBuf
```

- **What it does**: Executes `kitty socket path`.
- **Calls**: *none (leaf)*
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385), [`read_kitty_lines`](#fn-src-hyprland-mod-rs-read_kitty_lines-456), [`launch_tui_terminal_detached`](#fn-src-hyprland-mod-rs-launch_tui_terminal_detached-572)

<a id="fn-src-hyprland-mod-rs-read_kitty_lines-456"></a>

#### `read_kitty_lines` — `private` ([L456–L480](../../../../src/hyprpilot/hyprland/mod.rs.html#456))

```rust,ignore
fn read_kitty_lines() -> Option<u32>
```

- **What it does**: Executes `read kitty lines`; calls `kitty_socket_path`.
- **Calls**: [`kitty_socket_path`](#fn-src-hyprland-mod-rs-kitty_socket_path-450)
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385)

<a id="fn-src-hyprland-mod-rs-default_kitty_font_size-482"></a>

#### `default_kitty_font_size` — `private` ([L482–L499](../../../../src/hyprpilot/hyprland/mod.rs.html#482))

```rust,ignore
fn default_kitty_font_size() -> f64
```

- **What it does**: Executes `default kitty font size`; calls `config_dir`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-347)
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385)

<a id="fn-src-hyprland-mod-rs-compute_zoomed_font_size-501"></a>

#### `compute_zoomed_font_size` — `pub` ([L501–L504](../../../../src/hyprpilot/hyprland/mod.rs.html#501))

```rust,ignore
pub fn compute_zoomed_font_size(prev_font: f64, prev_cell_h: f64, cur_cell_h: f64) -> f64
```

- **What it does**: Executes `compute zoomed font size`.
- **Calls**: *none (leaf)*
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385), [`[test] zoom_font_size_scales_and_rounds_cleanly`](#fn-src-hyprland-mod-rs-zoom_font_size_scales_and_rounds_cleanly-907)

<a id="fn-src-hyprland-mod-rs-resolve_sibling_bin-506"></a>

#### `resolve_sibling_bin` — `private` ([L506–L513](../../../../src/hyprpilot/hyprland/mod.rs.html#506))

```rust,ignore
fn resolve_sibling_bin(name: &str) -> PathBuf
```

- **What it does**: Executes `resolve sibling bin`.
- **Calls**: *none (leaf)*
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385), [`launch_hyprpilot_detached`](#fn-src-hyprland-mod-rs-launch_hyprpilot_detached-551), [`launch_tui_terminal_detached`](#fn-src-hyprland-mod-rs-launch_tui_terminal_detached-572), [`install_desktop_entries`](#fn-src-hyprland-mod-rs-install_desktop_entries-774)

<a id="fn-src-hyprland-mod-rs-find_sibling_or_path-516"></a>

#### `find_sibling_or_path` — `private` ([L516–L526](../../../../src/hyprpilot/hyprland/mod.rs.html#516))

```rust,ignore
fn find_sibling_or_path(name: &str) -> Option<PathBuf>
```

- **What it does**: Finds `name` next to the running executable, falling back to a `PATH` search.
- **Calls**: [`find_in_dirs`](#fn-src-hyprland-mod-rs-find_in_dirs-528)
- **Called by**: [`gui_binary_available`](#fn-src-hyprland-mod-rs-gui_binary_available-539)

<a id="fn-src-hyprland-mod-rs-find_in_dirs-528"></a>

#### `find_in_dirs` — `private` ([L528–L533](../../../../src/hyprpilot/hyprland/mod.rs.html#528))

```rust,ignore
fn find_in_dirs(dirs: impl IntoIterator<Item = PathBuf>, bin_name: &str) -> Option<PathBuf>
```

- **What it does**: Executes `find in dirs`.
- **Calls**: *none (leaf)*
- **Called by**: [`find_sibling_or_path`](#fn-src-hyprland-mod-rs-find_sibling_or_path-516), [`[test] find_in_dirs_skips_missing_and_empty_entries`](#fn-src-hyprland-mod-rs-find_in_dirs_skips_missing_and_empty_entries-848)

<a id="fn-src-hyprland-mod-rs-gui_binary_available-539"></a>

#### `gui_binary_available` — `pub` ([L539–L549](../../../../src/hyprpilot/hyprland/mod.rs.html#539))

```rust,ignore
pub fn gui_binary_available() -> bool
```

- **What it does**: `true` when the GTK GUI binary (`hyprpilot`) is installed **and loads** on this system. TUI-only builds (`--no-default-features`) ship without it, and a GUI built for a newer distro (e.g. the Ubuntu 24.04 `.deb` on 22.04) exits at load time with missing glibc/libadwaita symbols, so a bare existence check is not enough.
- **Calls**: [`find_sibling_or_path`](#fn-src-hyprland-mod-rs-find_sibling_or_path-516)
- **Called by**: [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-354)

<a id="fn-src-hyprland-mod-rs-launch_hyprpilot_detached-551"></a>

#### `launch_hyprpilot_detached` — `private` ([L551–L561](../../../../src/hyprpilot/hyprland/mod.rs.html#551))

```rust,ignore
fn launch_hyprpilot_detached() -> Result<()>
```

- **What it does**: Executes `launch hyprpilot detached`; calls `resolve_sibling_bin`.
- **Calls**: [`resolve_sibling_bin`](#fn-src-hyprland-mod-rs-resolve_sibling_bin-506)
- **Called by**: [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-354)

<a id="fn-src-hyprland-mod-rs-command_exists-563"></a>

#### `command_exists` — `private` ([L563–L570](../../../../src/hyprpilot/hyprland/mod.rs.html#563))

```rust,ignore
fn command_exists(bin: &str) -> bool
```

- **What it does**: Executes `command exists`.
- **Calls**: *none (leaf)*
- **Called by**: [`launch_tui_terminal_detached`](#fn-src-hyprland-mod-rs-launch_tui_terminal_detached-572)

<a id="fn-src-hyprland-mod-rs-launch_tui_terminal_detached-572"></a>

#### `launch_tui_terminal_detached` — `private` ([L572–L622](../../../../src/hyprpilot/hyprland/mod.rs.html#572))

```rust,ignore
fn launch_tui_terminal_detached() -> Result<()>
```

- **What it does**: Executes `launch tui terminal detached`; calls `resolve_sibling_bin`, `command_exists`, `kitty_socket_path`, `load_geometry_file`.
- **Calls**: [`resolve_sibling_bin`](#fn-src-hyprland-mod-rs-resolve_sibling_bin-506), [`command_exists`](#fn-src-hyprland-mod-rs-command_exists-563), [`kitty_socket_path`](#fn-src-hyprland-mod-rs-kitty_socket_path-450), [`load_geometry_file`](#fn-src-hyprland-mod-rs-load_geometry_file-65)
- **Called by**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385)

<a id="fn-src-hyprland-mod-rs-hypr_config_dir-624"></a>

#### `hypr_config_dir` — `pub` ([L624–L628](../../../../src/hyprpilot/hyprland/mod.rs.html#624))

```rust,ignore
pub fn hypr_config_dir() -> PathBuf
```

- **What it does**: Executes `hypr config dir`; calls `config_dir`.
- **Calls**: [`config_dir`](#fn-src-storage-config-rs-config_dir-347)
- **Called by**: [`is_lua_config`](#fn-src-hyprland-mod-rs-is_lua_config-104), [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-734)

<a id="fn-src-hyprland-mod-rs-shell_quote-632"></a>

#### `shell_quote` — `pub` ([L632–L641](../../../../src/hyprpilot/hyprland/mod.rs.html#632))

```rust,ignore
pub fn shell_quote(s: &str) -> String
```

- **What it does**: Quotes `s` for `sh -c` (Hyprland runs `exec` commands through the shell). Plain paths are left untouched so the generated config stays readable.
- **Calls**: *none (leaf)*
- **Called by**: [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-675), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-703), [`[test] toggle_command_is_quoted_for_shell_lua_and_desktop`](#fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-864)

<a id="fn-src-hyprland-mod-rs-desktop_exec_quote-645"></a>

#### `desktop_exec_quote` — `private` ([L645–L658](../../../../src/hyprpilot/hyprland/mod.rs.html#645))

```rust,ignore
fn desktop_exec_quote(s: &str) -> String
```

- **What it does**: Quotes one `Exec=` argument per the Desktop Entry spec (double quotes; `"`, `` ` ``, `$` and `\` backslash-escaped).
- **Calls**: *none (leaf)*
- **Called by**: [`install_desktop_entries`](#fn-src-hyprland-mod-rs-install_desktop_entries-774), [`[test] toggle_command_is_quoted_for_shell_lua_and_desktop`](#fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-864)

<a id="fn-src-hyprland-mod-rs-lua_escape-661"></a>

#### `lua_escape` — `private` ([L661–L673](../../../../src/hyprpilot/hyprland/mod.rs.html#661))

```rust,ignore
fn lua_escape(s: &str) -> String
```

- **What it does**: Escapes `s` for use inside a double-quoted Lua string literal.
- **Calls**: *none (leaf)*
- **Called by**: [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-675), [`[test] toggle_command_is_quoted_for_shell_lua_and_desktop`](#fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-864)

<a id="fn-src-hyprland-mod-rs-render_hyprland_lua-675"></a>

#### `render_hyprland_lua` — `pub` ([L675–L701](../../../../src/hyprpilot/hyprland/mod.rs.html#675))

```rust,ignore
pub fn render_hyprland_lua(toggle_hotkey: &str, tui_hotkey: &str, toggle_cmd: &str) -> String
```

- **What it does**: Renders `render hyprland lua`; calls `format_hyprland_hotkey`, `lua_escape`, `shell_quote`.
- **Calls**: [`format_hyprland_hotkey`](#fn-src-storage-config-rs-format_hyprland_hotkey-778), [`lua_escape`](#fn-src-hyprland-mod-rs-lua_escape-661), [`shell_quote`](#fn-src-hyprland-mod-rs-shell_quote-632)
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-734), [`[test] toggle_command_is_quoted_for_shell_lua_and_desktop`](#fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-864), [`[test] rendered_configs_use_custom_hotkey`](#fn-src-hyprland-mod-rs-rendered_configs_use_custom_hotkey-878), [`[test] swapped_hotkeys_render_distinct_gui_and_tui_binds`](#fn-tests-behavior_integration-rs-swapped_hotkeys_render_distinct_gui_and_tui_binds-307)

<a id="fn-src-hyprland-mod-rs-render_hyprland_conf-703"></a>

#### `render_hyprland_conf` — `pub` ([L703–L718](../../../../src/hyprpilot/hyprland/mod.rs.html#703))

```rust,ignore
pub fn render_hyprland_conf(toggle_hotkey: &str, tui_hotkey: &str, toggle_cmd: &str) -> String
```

- **What it does**: Renders `render hyprland conf`; calls `format_hyprland_hotkey`, `shell_quote`.
- **Calls**: [`format_hyprland_hotkey`](#fn-src-storage-config-rs-format_hyprland_hotkey-778), [`shell_quote`](#fn-src-hyprland-mod-rs-shell_quote-632)
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-734), [`[test] toggle_command_is_quoted_for_shell_lua_and_desktop`](#fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-864), [`[test] rendered_configs_use_custom_hotkey`](#fn-src-hyprland-mod-rs-rendered_configs_use_custom_hotkey-878), [`[test] swapped_hotkeys_render_distinct_gui_and_tui_binds`](#fn-tests-behavior_integration-rs-swapped_hotkeys_render_distinct_gui_and_tui_binds-307)

<a id="fn-src-hyprland-mod-rs-resolve_toggle_command-720"></a>

#### `resolve_toggle_command` — `private` ([L720–L730](../../../../src/hyprpilot/hyprland/mod.rs.html#720))

```rust,ignore
fn resolve_toggle_command() -> String
```

- **What it does**: Executes `resolve toggle command`.
- **Calls**: *none (leaf)*
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-734)

<a id="fn-src-hyprland-mod-rs-sync_hyprland_config-734"></a>

#### `sync_hyprland_config` — `pub` ([L734–L767](../../../../src/hyprpilot/hyprland/mod.rs.html#734))

```rust,ignore
pub fn sync_hyprland_config(cfg: &AppConfig, reload_hyprland: bool) -> Result<PathBuf>
```

- **What it does**: Writes ~/.config/hypr/hyprpilot.lua & hyprpilot.conf, ensures ML4W custom.lua (or hyprland.conf fallback) sources it, and optionally reloads Hyprland.
- **Calls**: [`hypr_config_dir`](#fn-src-hyprland-mod-rs-hypr_config_dir-624), [`resolve_toggle_command`](#fn-src-hyprland-mod-rs-resolve_toggle_command-720), [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-675), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-703), [`ensure_line_in_file`](#fn-src-hyprland-mod-rs-ensure_line_in_file-824), [`run_hyprctl`](#fn-src-hyprland-mod-rs-run_hyprctl-83), [`install_desktop_entries`](#fn-src-hyprland-mod-rs-install_desktop_entries-774)
- **Called by**: [`src/main.rs::main`](../gui/index.html#fn-src-main-rs-main-21), [`sync_hyprland_in_background`](../gui/index.html#fn-src-ui-settings-rs-sync_hyprland_in_background-51)

<a id="fn-src-hyprland-mod-rs-install_desktop_entries-774"></a>

#### `install_desktop_entries` — `private` ([L774–L822](../../../../src/hyprpilot/hyprland/mod.rs.html#774))

```rust,ignore
fn install_desktop_entries() -> Result<()>
```

- **What it does**: Installs launcher entries named after the Wayland app IDs (so docks and launchers match the running window to its entry) plus the scalable app icon. Replaces the pre-0.5 entries.
- **Calls**: [`resolve_sibling_bin`](#fn-src-hyprland-mod-rs-resolve_sibling_bin-506), [`desktop_exec_quote`](#fn-src-hyprland-mod-rs-desktop_exec_quote-645)
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-734)

<a id="fn-src-hyprland-mod-rs-ensure_line_in_file-824"></a>

#### `ensure_line_in_file` — `private` ([L824–L841](../../../../src/hyprpilot/hyprland/mod.rs.html#824))

```rust,ignore
fn ensure_line_in_file(path: &Path, line: &str) -> Result<()>
```

- **What it does**: Executes `ensure line in file`.
- **Calls**: *none (leaf)*
- **Called by**: [`sync_hyprland_config`](#fn-src-hyprland-mod-rs-sync_hyprland_config-734)

### Unit / Integration Tests

<a id="fn-src-hyprland-mod-rs-find_in_dirs_skips_missing_and_empty_entries-848"></a>
- **`find_in_dirs_skips_missing_and_empty_entries`** ([L848–L861](../../../../src/hyprpilot/hyprland/mod.rs.html#848)) — Automated test verifying: find in dirs skips missing and empty entries. Exercises: [`find_in_dirs`](#fn-src-hyprland-mod-rs-find_in_dirs-528)
<a id="fn-src-hyprland-mod-rs-toggle_command_is_quoted_for_shell_lua_and_desktop-864"></a>
- **`toggle_command_is_quoted_for_shell_lua_and_desktop`** ([L864–L875](../../../../src/hyprpilot/hyprland/mod.rs.html#864)) — Automated test verifying: toggle command is quoted for shell lua and desktop. Exercises: [`shell_quote`](#fn-src-hyprland-mod-rs-shell_quote-632), [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-675), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-703), [`lua_escape`](#fn-src-hyprland-mod-rs-lua_escape-661), [`desktop_exec_quote`](#fn-src-hyprland-mod-rs-desktop_exec_quote-645)
<a id="fn-src-hyprland-mod-rs-rendered_configs_use_custom_hotkey-878"></a>
- **`rendered_configs_use_custom_hotkey`** ([L878–L889](../../../../src/hyprpilot/hyprland/mod.rs.html#878)) — Automated test verifying: rendered configs use custom hotkey. Exercises: [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-675), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-703)
<a id="fn-src-hyprland-mod-rs-parses_special_workspace_without_id-892"></a>
- **`parses_special_workspace_without_id`** ([L892–L904](../../../../src/hyprpilot/hyprland/mod.rs.html#892)) — Automated test verifying: parses special workspace without id. Exercises: *self-contained*
<a id="fn-src-hyprland-mod-rs-zoom_font_size_scales_and_rounds_cleanly-907"></a>
- **`zoom_font_size_scales_and_rounds_cleanly`** ([L907–L915](../../../../src/hyprpilot/hyprland/mod.rs.html#907)) — Automated test verifying: zoom font size scales and rounds cleanly. Exercises: [`compute_zoomed_font_size`](#fn-src-hyprland-mod-rs-compute_zoomed_font_size-501)
<a id="fn-src-hyprland-mod-rs-clamps_offscreen_geometry_to_focused_monitor-918"></a>
- **`clamps_offscreen_geometry_to_focused_monitor`** ([L918–L934](../../../../src/hyprpilot/hyprland/mod.rs.html#918)) — Automated test verifying: clamps offscreen geometry to focused monitor. Exercises: [`clamp_geometry_to_monitor_bounds`](#fn-src-hyprland-mod-rs-clamp_geometry_to_monitor_bounds-175)

<a id="file-src-bin-hyprpilot-toggle-rs"></a>

## File: `src/bin/hyprpilot-toggle.rs` (29 lines) — [View Full Source](../../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-toggle-rs-main-3"></a>

#### `main` — `private` ([L3–L29](../../../../src/hyprpilot_toggle/hyprpilot-toggle.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `toggle_tui_or_launch`, `toggle_or_launch`.
- **Calls**: [`toggle_tui_or_launch`](#fn-src-hyprland-mod-rs-toggle_tui_or_launch-385), [`toggle_or_launch`](#fn-src-hyprland-mod-rs-toggle_or_launch-354)
- **Called by**: *entry point / closure / external*

<a id="file-tests-behavior_integration-rs"></a>

## File: `tests/behavior_integration.rs` (508 lines) — [View Full Source](../../../../src/hyprpilot_tests/behavior_integration.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-tests-behavior_integration-rs-spawn_mock_server-16"></a>

#### `spawn_mock_server` — `private` ([L16–L53](../../../../src/hyprpilot_tests/behavior_integration.rs.html#16))

```rust,ignore
async fn spawn_mock_server(routes: Vec<(&'static str, &'static str, String)>) -> String
```

- **What it does**: Spawns background async/OS task for `spawn mock server`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] openai_models_discovery_and_sse_streaming_end_to_end`](#fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-56), [`[test] gemini_and_anthropic_sse_streaming_end_to_end`](#fn-tests-behavior_integration-rs-gemini_and_anthropic_sse_streaming_end_to_end-128)

<a id="fn-tests-behavior_integration-rs-strip_ansi-289"></a>

#### `strip_ansi` — `private` ([L289–L304](../../../../src/hyprpilot_tests/behavior_integration.rs.html#289))

```rust,ignore
fn strip_ansi(s: &str) -> String
```

- **What it does**: Executes `strip ansi`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] chat_history_regenerate_and_markdown_pipeline`](#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-226), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-258)

### Unit / Integration Tests

<a id="fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-56"></a>
- **`openai_models_discovery_and_sse_streaming_end_to_end`** ([L56–L125](../../../../src/hyprpilot_tests/behavior_integration.rs.html#56)) — Automated test verifying: openai models discovery and sse streaming end to end. Exercises: [`spawn_mock_server`](#fn-tests-behavior_integration-rs-spawn_mock_server-16), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-134)
<a id="fn-tests-behavior_integration-rs-gemini_and_anthropic_sse_streaming_end_to_end-128"></a>
- **`gemini_and_anthropic_sse_streaming_end_to_end`** ([L128–L223](../../../../src/hyprpilot_tests/behavior_integration.rs.html#128)) — Automated test verifying: gemini and anthropic sse streaming end to end. Exercises: [`spawn_mock_server`](#fn-tests-behavior_integration-rs-spawn_mock_server-16), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-134)
<a id="fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-226"></a>
- **`chat_history_regenerate_and_markdown_pipeline`** ([L226–L255](../../../../src/hyprpilot_tests/behavior_integration.rs.html#226)) — Automated test verifying: chat history regenerate and markdown pipeline. Exercises: [`HistoryDb::create_conversation`](#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](#fn-src-storage-db-rs-historydb-add_message-240), [`HistoryDb::delete_last_message_if_role`](#fn-src-storage-db-rs-historydb-delete_last_message_if_role-590), [`HistoryDb::get_messages`](#fn-src-storage-db-rs-historydb-get_messages-328), [`parse_markdown_blocks`](../gui/index.html#fn-src-ui-markdown_gtk-rs-parse_markdown_blocks-48), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-146), [`strip_ansi`](#fn-tests-behavior_integration-rs-strip_ansi-289)
<a id="fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-258"></a>
- **`preview_engine_detects_formats_and_renders_html_and_svg`** ([L258–L287](../../../../src/hyprpilot_tests/behavior_integration.rs.html#258)) — Automated test verifying: preview engine detects formats and renders html and svg. Exercises: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`wrap_svg_as_html`](../ai_and_preview/index.html#fn-src-preview-rs-wrap_svg_as_html-208), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-146), [`strip_ansi`](#fn-tests-behavior_integration-rs-strip_ansi-289), [`parse_pdfinfo_output`](../ai_and_preview/index.html#fn-src-preview-rs-parse_pdfinfo_output-74)
<a id="fn-tests-behavior_integration-rs-swapped_hotkeys_render_distinct_gui_and_tui_binds-307"></a>
- **`swapped_hotkeys_render_distinct_gui_and_tui_binds`** ([L307–L315](../../../../src/hyprpilot_tests/behavior_integration.rs.html#307)) — Automated test verifying: swapped hotkeys render distinct gui and tui binds. Exercises: [`render_hyprland_lua`](#fn-src-hyprland-mod-rs-render_hyprland_lua-675), [`render_hyprland_conf`](#fn-src-hyprland-mod-rs-render_hyprland_conf-703)
<a id="fn-tests-behavior_integration-rs-openai_native_tools_reasoning_fallback_and_groq_recovery-318"></a>
- **`openai_native_tools_reasoning_fallback_and_groq_recovery`** ([L318–L508](../../../../src/hyprpilot_tests/behavior_integration.rs.html#318)) — Automated test verifying: openai native tools reasoning fallback and groq recovery. Exercises: [`stream_chat_with_tools`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat_with_tools-152)

# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 2666 | 15 | 43 | 7 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (2666 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

> Shared multi-chat session daemon (`hyprpilotd`) and client connector. Owns `HistoryDb`, `AppConfig`, `TuiConfig`, per-client viewports, and concurrent per-conversation Tokio streaming tasks. See `crate::manual::daemon_and_ipc` for wire schemas and sequence diagrams.

### Data Structures, Enums & Constants

- **`const BUILD_ID`** (`pub`, [L29–L29](../../../../src/hyprpilot/daemon.rs.html#29))
- **`enum ClientKind`** (`pub`, [L33–L36](../../../../src/hyprpilot/daemon.rs.html#33))
  - *Variants*: `Gui`, `Tui`
- **`struct WireMessage`** (`pub`, [L39–L46](../../../../src/hyprpilot/daemon.rs.html#39))
  - *Fields*: `role: String`, `content: String`, `model: Option<String>`, `stats: Option<ResponseStats>`
- **`struct WireConversation`** (`pub`, [L49–L60](../../../../src/hyprpilot/daemon.rs.html#49))
  - *Fields*: `id: i64`, `title: String`, `model: String`, `updated_at: String`, `pinned: bool`, `is_branch: bool`
- **`struct ActiveStreamSummary`** (`pub`, [L95–L99](../../../../src/hyprpilot/daemon.rs.html#95))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`
- **`struct GlobalState`** (`pub`, [L102–L125](../../../../src/hyprpilot/daemon.rs.html#102))
  - *Fields*: `active_provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `web_search_enabled: bool`, `smart_context: bool`, `pending_agent_prompt: Option<crate::agent::AgentPromptRequest>`, `providers: Vec<(String, String, String)>`, `models: Vec<String>`, `tui_config: TuiConfig`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `status: String`
- **`struct ConversationView`** (`pub`, [L128–L135](../../../../src/hyprpilot/daemon.rs.html#128))
  - *Fields*: `conversation_id: Option<i64>`, `title: String`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_model: Option<String>`, `streaming_reply: String`
- **`enum DaemonCmd`** (`pub`, [L139–L247](../../../../src/hyprpilot/daemon.rs.html#139))
  - *Variants*: `Handshake`, `GetState`, `SelectConversation`, `SendPrompt`, `RegenerateLast`, `StopStream`, `BranchFrom`, `DeleteConversation`, `RenameConversation`, `SetConversationPinned`, `SelectProvider`, `SelectModel`, `FetchModels`, `ToggleLinuxQuick`, `SetLinuxQuick`, `ToggleAgentMode`, `SetAgentMode`, `ToggleWebSearch`, `SetWebSearch`, `RespondAgentPrompt`, `SetActivePortal`, `FetchModelsForProvider`, `SetPreviewSide`, `SetPaneRatios`
- **`enum DaemonEvent`** (`pub`, [L280–L314](../../../../src/hyprpilot/daemon.rs.html#280))
  - *Variants*: `Hello`, `GlobalSnapshot`, `ConversationSync`, `StreamStarted`, `StreamDelta`, `StreamFinished`, `Shutdown`, `Disconnected`
- **`struct ActiveStream`** (`private`, [L316–L323](../../../../src/hyprpilot/daemon.rs.html#316))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`, `accumulated_reply: String`, `is_regenerate: bool`, `abort_tx: Option<oneshot::Sender<()>>`
- **`struct ClientSlot`** (`private`, [L325–L329](../../../../src/hyprpilot/daemon.rs.html#325))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`
- **`struct DaemonCore`** (`private`, [L331–L347](../../../../src/hyprpilot/daemon.rs.html#331))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`, `next_agent_prompt_id: u64`, `pending_agent_prompts: Vec<(`, `crate: :agent::AgentPromptRequest`, `oneshot: :Sender<(bool, Option<String>)>`, `persist_config: bool`, `telemetry: Arc<crate::telemetry::TelemetryClient>`
- **`struct LockFileGuard`** (`private`, [L582–L585](../../../../src/hyprpilot/daemon.rs.html#582))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`struct ToolTagStreamFilter`** (`private`, [L1662–L1665](../../../../src/hyprpilot/daemon.rs.html#1662))
  - *Fields*: `in_tag: bool`, `buf: String`
- **`struct DaemonHandle`** (`pub`, [L2257–L2259](../../../../src/hyprpilot/daemon.rs.html#2257))
  - *Fields*: `tx: mpsc::UnboundedSender<DaemonCmd>`

### Functions & Methods (with Call Graph)

<a id="fn-src-daemon-rs-wireconversation-from-63"></a>

#### `WireConversation::from` — `private` ([L63–L73](../../../../src/hyprpilot/daemon.rs.html#63))

```rust,ignore
fn from(c: ConversationSummary) -> Self
```

- **What it does**: Executes `from` on `WireConversation`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-wire_messages_from_db-77"></a>

#### `wire_messages_from_db` — `pub` ([L77–L92](../../../../src/hyprpilot/daemon.rs.html#77))

```rust,ignore
pub fn wire_messages_from_db(msgs: Vec<ChatMessage>) -> Vec<WireMessage>
```

- **What it does**: Converts stored messages into wire messages, decoding per-response stats.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-502), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2258)

<a id="fn-src-daemon-rs-daemoncmd-mutates_config-251"></a>

#### `DaemonCmd::mutates_config` — `private` ([L251–L275](../../../../src/hyprpilot/daemon.rs.html#251))

```rust,ignore
fn mutates_config(&self) -> bool
```

- **What it does**: Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985), [`[test] config_mutating_commands_are_flagged`](#fn-src-daemon-rs-config_mutating_commands_are_flagged-2533)

<a id="fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-351"></a>

#### `DaemonCore::refresh_configs_from_disk` — `private` ([L351–L361](../../../../src/hyprpilot/daemon.rs.html#351))

```rust,ignore
fn refresh_configs_from_disk(&mut self)
```

- **What it does**: Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-459), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-412)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-933), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1449), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1584)

<a id="fn-src-daemon-rs-daemoncore-save_app_config-363"></a>

#### `DaemonCore::save_app_config` — `private` ([L363–L367](../../../../src/hyprpilot/daemon.rs.html#363))

```rust,ignore
fn save_app_config(&self)
```

- **What it does**: Persists configuration/state for `save app config` on `DaemonCore`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-510)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-933), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985)

<a id="fn-src-daemon-rs-daemoncore-save_tui_config-369"></a>

#### `DaemonCore::save_tui_config` — `private` ([L369–L373](../../../../src/hyprpilot/daemon.rs.html#369))

```rust,ignore
fn save_tui_config(&self)
```

- **What it does**: Persists configuration/state for `save tui config` on `DaemonCore`; calls `TuiConfig::save`.
- **Calls**: [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-448)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985)

<a id="fn-src-daemon-rs-daemoncore-new-375"></a>

#### `DaemonCore::new` — `private` ([L375–L395](../../../../src/hyprpilot/daemon.rs.html#375))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-698), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2548), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2572)

<a id="fn-src-daemon-rs-daemoncore-record_telemetry-397"></a>

#### `DaemonCore::record_telemetry` — `private` ([L397–L401](../../../../src/hyprpilot/daemon.rs.html#397))

```rust,ignore
fn record_telemetry(&self, event: &str, props: BTreeMap<String, String>)
```

- **What it does**: Executes `record telemetry` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-698), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1449), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1741)

<a id="fn-src-daemon-rs-daemoncore-telemetry_flush_target-403"></a>

#### `DaemonCore::telemetry_flush_target` — `private` ([L403–L418](../../../../src/hyprpilot/daemon.rs.html#403))

```rust,ignore
fn telemetry_flush_target( &self, ) -> Option<(Arc<crate::telemetry::TelemetryClient>, String, String)>
```

- **What it does**: Executes `telemetry flush target` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-698)

<a id="fn-src-daemon-rs-daemoncore-global_state-420"></a>

#### `DaemonCore::global_state` — `private` ([L420–L500](../../../../src/hyprpilot/daemon.rs.html#420))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-237)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-558), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-502"></a>

#### `DaemonCore::conversation_view` — `private` ([L502–L552](../../../../src/hyprpilot/daemon.rs.html#502))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `wire_messages_from_db`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-269), [`wire_messages_from_db`](#fn-src-daemon-rs-wire_messages_from_db-77)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1449), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2572)

<a id="fn-src-daemon-rs-daemoncore-broadcast-554"></a>

#### `DaemonCore::broadcast` — `private` ([L554–L556](../../../../src/hyprpilot/daemon.rs.html#554))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-558), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-670), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1449), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1584), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1741)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-558"></a>

#### `DaemonCore::broadcast_global` — `private` ([L558–L561](../../../../src/hyprpilot/daemon.rs.html#558))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-420), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-554)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-933), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1449), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1584), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1741), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2125)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-563"></a>

#### `DaemonCore::send_to_client` — `private` ([L563–L573](../../../../src/hyprpilot/daemon.rs.html#563))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1449), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2572)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-575"></a>

#### `DaemonCore::set_client_view` — `private` ([L575–L579](../../../../src/hyprpilot/daemon.rs.html#575))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1449), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2572)

<a id="fn-src-daemon-rs-lockfileguard-drop-588"></a>

#### `LockFileGuard::drop` — `private` ([L588–L593](../../../../src/hyprpilot/daemon.rs.html#588))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-596"></a>

#### `pid_is_alive` — `private` ([L596–L622](../../../../src/hyprpilot/daemon.rs.html#596))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-624)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-624"></a>

#### `try_acquire_pid_lock` — `private` ([L624–L656](../../../../src/hyprpilot/daemon.rs.html#624))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-596)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-698), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2295)

<a id="fn-src-daemon-rs-ensure_private_dir-658"></a>

#### `ensure_private_dir` — `private` ([L658–L662](../../../../src/hyprpilot/daemon.rs.html#658))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-698), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2295)

<a id="fn-src-daemon-rs-quit_allowed-665"></a>

#### `quit_allowed` — `private` ([L665–L668](../../../../src/hyprpilot/daemon.rs.html#665))

```rust,ignore
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool
```

- **What it does**: Whether an unforced `DaemonCmd::QuitDaemon` from `requester` may stop the daemon.
- **Calls**: [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-2278)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-698), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2548)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-670"></a>

#### `trigger_daemon_shutdown` — `private` ([L670–L696](../../../../src/hyprpilot/daemon.rs.html#670))

```rust,ignore
fn trigger_daemon_shutdown( core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path, )
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-554), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-130)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-698)

<a id="fn-src-daemon-rs-run_daemon-698"></a>

#### `run_daemon` — `pub` ([L698–L910](../../../../src/hyprpilot/daemon.rs.html#698))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `AppConfig::active_provider`, `DaemonCore::record_telemetry`, `HistoryDb::checkpoint_wal`, `DaemonCore::telemetry_flush_target`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-397), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-130), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-403), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-327), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-658), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-624), [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-2278), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-500), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-438), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-375), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-912), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-670), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-665), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-912"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L912–L931](../../../../src/hyprpilot/daemon.rs.html#912))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `AuthMode::requires_token`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-933)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-698), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-933"></a>

#### `spawn_daemon_fetch` — `private` ([L933–L983](../../../../src/hyprpilot/daemon.rs.html#933))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::save_app_config`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-558), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-351), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-363), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-912), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985)

<a id="fn-src-daemon-rs-handle_daemon_cmd-985"></a>

#### `handle_daemon_cmd` — `private` ([L985–L1447](../../../../src/hyprpilot/daemon.rs.html#985))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCmd::mutates_config`, `DaemonCore::global_state`, `DaemonCore::conversation_view`, `DaemonCore::send_to_client`.
- **Calls**: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-251), [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-420), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-502), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-563), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-575), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::branch_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-branch_conversation-297), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-558), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-321), [`HistoryDb::rename_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-rename_conversation-158), [`HistoryDb::set_conversation_pinned`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-set_conversation_pinned-170), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-363), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-351), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`DaemonCore::save_tui_config`](#fn-src-daemon-rs-daemoncore-save_tui_config-369), [`TuiConfig::current_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-current_layout-374), [`TuiConfig::apply_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-apply_layout-382), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-397), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1449), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1584), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-912), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-933), [`TuiConfig::normalize_layout_name`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-366)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-698)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-1449"></a>

#### `start_prompt_in_daemon` — `private` ([L1449–L1582](../../../../src/hyprpilot/daemon.rs.html#1449))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `DaemonCore::broadcast_global`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-351), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-558), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-397), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-178), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-575), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-502), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-563), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-204), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-269), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-554), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-359), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2241), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1741)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985)

<a id="fn-src-daemon-rs-regenerate_in_daemon-1584"></a>

#### `regenerate_in_daemon` — `private` ([L1584–L1659](../../../../src/hyprpilot/daemon.rs.html#1584))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-351), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-269), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-558), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-554), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2241), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1741)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-985)

<a id="fn-src-daemon-rs-tooltagstreamfilter-find_ci-1668"></a>

#### `ToolTagStreamFilter::find_ci` — `private` ([L1668–L1681](../../../../src/hyprpilot/daemon.rs.html#1668))

```rust,ignore
fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize>
```

- **What it does**: Executes `find ci` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-push-1683"></a>

#### `ToolTagStreamFilter::push` — `private` ([L1683–L1724](../../../../src/hyprpilot/daemon.rs.html#1683))

```rust,ignore
fn push(&mut self, chunk: &str) -> String
```

- **What it does**: Executes `push` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-finish-1726"></a>

#### `ToolTagStreamFilter::finish` — `private` ([L1726–L1733](../../../../src/hyprpilot/daemon.rs.html#1726))

```rust,ignore
fn finish(&mut self) -> String
```

- **What it does**: Executes `finish` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1741), [`[test] tool_tag_stream_filter_strips_split_chunks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-2655), [`render_markdown_lines_cached`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached-16)

<a id="fn-src-daemon-rs-default_true_flag-1736"></a>

#### `default_true_flag` — `private` ([L1736–L1738](../../../../src/hyprpilot/daemon.rs.html#1736))

```rust,ignore
fn default_true_flag() -> bool
```

- **What it does**: Executes `default true flag`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-spawn_stream_task-1741"></a>

#### `spawn_stream_task` — `private` ([L1741–L2121](../../../../src/hyprpilot/daemon.rs.html#1741))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `ToolTagStreamFilter::finish`, `DaemonCore::broadcast_global`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-554), [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-1726), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-558), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-397), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-226), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-204), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2125), [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1449), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1584)

<a id="fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2125"></a>

#### `run_agent_tool_with_ssh_prompt` — `private` ([L2125–L2236](../../../../src/hyprpilot/daemon.rs.html#2125))

```rust,ignore
async fn run_agent_tool_with_ssh_prompt( st: &Arc<Mutex<DaemonCore>>, conv_id: i64, call: &crate::agent::ToolCall, summary: &str, abort_rx: &mut oneshot::Receiver<()>, stopped_early: &mut bool, ) -> (&'static str, String, String)
```

- **What it does**: Runs a single agent tool call, transparently pausing for an interactive SSH password prompt if a remote host rejects passwordless (`BatchMode=yes`) authentication.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-558)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1741)

<a id="fn-src-daemon-rs-history_for_model-2241"></a>

#### `history_for_model` — `private` ([L2241–L2254](../../../../src/hyprpilot/daemon.rs.html#2241))

```rust,ignore
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage>
```

- **What it does**: Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]` placeholders and empty turns, then merges consecutive same-role turns (left behind by failed or stopped requests) so every provider receives a strictly alternating conversation.
- **Calls**: [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1449), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1584), [`[test] history_for_model_drops_placeholders_and_alternates_roles`](#fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-2517)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-2262"></a>

#### `DaemonHandle::from_sender` — `pub` ([L2262–L2264](../../../../src/hyprpilot/daemon.rs.html#2262))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-8937)

<a id="fn-src-daemon-rs-daemonhandle-send-2266"></a>

#### `DaemonHandle::send` — `pub` ([L2266–L2268](../../../../src/hyprpilot/daemon.rs.html#2266))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true-2271"></a>

#### `default_true` — `private` ([L2271–L2273](../../../../src/hyprpilot/daemon.rs.html#2271))

```rust,ignore
fn default_true() -> bool
```

- **What it does**: Executes `default true`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-daemon_binary_replaced-2278"></a>

#### `daemon_binary_replaced` — `private` ([L2278–L2293](../../../../src/hyprpilot/daemon.rs.html#2278))

```rust,ignore
fn daemon_binary_replaced() -> bool
```

- **What it does**: True when the running daemon's executable was replaced or removed on disk since startup (an upgrade), so a newer client may restart it even while it is busy. The first call records the binary's identity.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-665), [`run_daemon`](#fn-src-daemon-rs-run_daemon-698)

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-2295"></a>

#### `connect_or_spawn_daemon` — `pub` ([L2295–L2382](../../../../src/hyprpilot/daemon.rs.html#2295))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-327), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-658), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2405), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-624), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-2471)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1136), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-838), [`TuiClient::poll_connection`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1159)

<a id="fn-src-daemon-rs-read_line_unbuffered-2385"></a>

#### `read_line_unbuffered` — `private` ([L2385–L2403](../../../../src/hyprpilot/daemon.rs.html#2385))

```rust,ignore
fn read_line_unbuffered(stream: &mut LocalStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `LocalStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2405), [`stop_running_daemon_for_upgrade`](#fn-src-daemon-rs-stop_running_daemon_for_upgrade-2449)

<a id="fn-src-daemon-rs-try_connect_matching_build-2405"></a>

#### `try_connect_matching_build` — `private` ([L2405–L2445](../../../../src/hyprpilot/daemon.rs.html#2405))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<LocalStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-2385)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2295)

<a id="fn-src-daemon-rs-stop_running_daemon_for_upgrade-2449"></a>

#### `stop_running_daemon_for_upgrade` — `pub` ([L2449–L2469](../../../../src/hyprpilot/daemon.rs.html#2449))

```rust,ignore
pub fn stop_running_daemon_for_upgrade()
```

- **What it does**: Asks a running `hyprpilotd` instance to checkpoint and shut down so a newly updated daemon binary can launch cleanly on next connect or restart. Best-effort and never blocks long.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-327), [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-2385)
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-102), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-8694)

<a id="fn-src-daemon-rs-spawn_daemon_process-2471"></a>

#### `spawn_daemon_process` — `private` ([L2471–L2497](../../../../src/hyprpilot/daemon.rs.html#2471))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`.
- **Calls**: *none (leaf)*
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2295)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-row-2504"></a>
- **`row`** ([L2504–L2514](../../../../src/hyprpilot/daemon.rs.html#2504)) — Automated test verifying: row. Exercises: *self-contained*
<a id="fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-2517"></a>
- **`history_for_model_drops_placeholders_and_alternates_roles`** ([L2517–L2530](../../../../src/hyprpilot/daemon.rs.html#2517)) — Automated test verifying: history for model drops placeholders and alternates roles. Exercises: [`history_for_model`](#fn-src-daemon-rs-history_for_model-2241)
<a id="fn-src-daemon-rs-config_mutating_commands_are_flagged-2533"></a>
- **`config_mutating_commands_are_flagged`** ([L2533–L2538](../../../../src/hyprpilot/daemon.rs.html#2533)) — Automated test verifying: config mutating commands are flagged. Exercises: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-251)
<a id="fn-src-daemon-rs-hello_without_replaceable_field_defaults_to_replaceable-2541"></a>
- **`hello_without_replaceable_field_defaults_to_replaceable`** ([L2541–L2545](../../../../src/hyprpilot/daemon.rs.html#2541)) — Automated test verifying: hello without replaceable field defaults to replaceable. Exercises: *self-contained*
<a id="fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2548"></a>
- **`unforced_quit_from_a_stale_client_spares_a_shared_daemon`** ([L2548–L2569](../../../../src/hyprpilot/daemon.rs.html#2548)) — Automated test verifying: unforced quit from a stale client spares a shared daemon. Exercises: [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-375), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-665)
<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2572"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L2572–L2652](../../../../src/hyprpilot/daemon.rs.html#2572)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-575), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-502), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-563), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-375)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-2655"></a>
- **`tool_tag_stream_filter_strips_split_chunks`** ([L2655–L2665](../../../../src/hyprpilot/daemon.rs.html#2655)) — Automated test verifying: tool tag stream filter strips split chunks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-1726)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (26 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L26](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-698)
- **Called by**: *entry point / closure / external*

<a id="file-build-rs"></a>

## File: `build.rs` (46 lines) — [View Full Source](../../../../src/hyprpilot_build/build.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-build-rs-fnv1a64-4"></a>

#### `fnv1a64` — `private` ([L4–L10](../../../../src/hyprpilot_build/build.rs.html#4))

```rust,ignore
fn fnv1a64(mut hash: u64, bytes: &[u8]) -> u64
```

- **What it does**: Executes `fnv1a64`.
- **Calls**: *none (leaf)*
- **Called by**: [`build.rs::main`](#fn-build-rs-main-26)

<a id="fn-build-rs-collect_rs_files-12"></a>

#### `collect_rs_files` — `private` ([L12–L24](../../../../src/hyprpilot_build/build.rs.html#12))

```rust,ignore
fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>)
```

- **What it does**: Executes `collect rs files`.
- **Calls**: *none (leaf)*
- **Called by**: [`build.rs::main`](#fn-build-rs-main-26)

<a id="fn-build-rs-main-26"></a>

#### `main` — `private` ([L26–L46](../../../../src/hyprpilot_build/build.rs.html#26))

```rust,ignore
fn main()
```

- **What it does**: Executes `main`; calls `fnv1a64`, `collect_rs_files`.
- **Calls**: [`fnv1a64`](#fn-build-rs-fnv1a64-4), [`collect_rs_files`](#fn-build-rs-collect_rs_files-12)
- **Called by**: *entry point / closure / external*

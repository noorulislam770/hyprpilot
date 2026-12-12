# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 2934 | 16 | 47 | 8 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (2934 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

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
- **`enum DaemonCmd`** (`pub`, [L139–L254](../../../../src/hyprpilot/daemon.rs.html#139))
  - *Variants*: `Handshake`, `GetState`, `SelectConversation`, `SendPrompt`, `RegenerateLast`, `StopStream`, `BranchFrom`, `DeleteConversation`, `SearchConversations`, `RenameConversation`, `SetConversationPinned`, `SelectProvider`, `SelectModel`, `FetchModels`, `ToggleLinuxQuick`, `SetLinuxQuick`, `ToggleAgentMode`, `SetAgentMode`, `ToggleWebSearch`, `SetWebSearch`, `RespondAgentPrompt`, `SetActivePortal`, `FetchModelsForProvider`, `SetPreviewSide`
- **`enum DaemonEvent`** (`pub`, [L287–L327](../../../../src/hyprpilot/daemon.rs.html#287))
  - *Variants*: `Hello`, `GlobalSnapshot`, `ConversationSync`, `StreamStarted`, `StreamDelta`, `StreamFinished`, `SearchResults`, `Shutdown`, `Disconnected`
- **`struct ActiveStream`** (`private`, [L329–L336](../../../../src/hyprpilot/daemon.rs.html#329))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`, `accumulated_reply: String`, `is_regenerate: bool`, `abort_tx: Option<oneshot::Sender<()>>`
- **`struct ClientSlot`** (`private`, [L338–L342](../../../../src/hyprpilot/daemon.rs.html#338))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`
- **`struct DaemonCore`** (`private`, [L344–L361](../../../../src/hyprpilot/daemon.rs.html#344))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`, `next_agent_prompt_id: u64`, `pending_agent_prompts: Vec<(`, `crate: :agent::AgentPromptRequest`, `oneshot: :Sender<(bool, Option<String>)>`, `persist_config: bool`, `last_client_kind: Option<ClientKind>`, `telemetry: Arc<crate::telemetry::TelemetryClient>`
- **`struct LockFileGuard`** (`private`, [L613–L616](../../../../src/hyprpilot/daemon.rs.html#613))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`enum FilterTagState`** (`private`, [L1720–L1725](../../../../src/hyprpilot/daemon.rs.html#1720))
  - *Variants*: `Outside`, `XmlToolTag`, `FencedToolTag`
- **`struct ToolTagStreamFilter`** (`private`, [L1728–L1731](../../../../src/hyprpilot/daemon.rs.html#1728))
  - *Fields*: `state: FilterTagState`, `buf: String`
- **`struct DaemonHandle`** (`pub`, [L2512–L2514](../../../../src/hyprpilot/daemon.rs.html#2512))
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
- **Called by**: [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-533), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2720)

<a id="fn-src-daemon-rs-daemoncmd-mutates_config-258"></a>

#### `DaemonCmd::mutates_config` — `private` ([L258–L282](../../../../src/hyprpilot/daemon.rs.html#258))

```rust,ignore
fn mutates_config(&self) -> bool
```

- **What it does**: Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018), [`[test] config_mutating_commands_are_flagged`](#fn-src-daemon-rs-config_mutating_commands_are_flagged-2788)

<a id="fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-365"></a>

#### `DaemonCore::refresh_configs_from_disk` — `private` ([L365–L375](../../../../src/hyprpilot/daemon.rs.html#365))

```rust,ignore
fn refresh_configs_from_disk(&mut self)
```

- **What it does**: Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-459), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-412)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-966), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1506), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1642)

<a id="fn-src-daemon-rs-daemoncore-save_app_config-377"></a>

#### `DaemonCore::save_app_config` — `private` ([L377–L381](../../../../src/hyprpilot/daemon.rs.html#377))

```rust,ignore
fn save_app_config(&self)
```

- **What it does**: Persists configuration/state for `save app config` on `DaemonCore`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-522)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-966), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018)

<a id="fn-src-daemon-rs-daemoncore-save_tui_config-383"></a>

#### `DaemonCore::save_tui_config` — `private` ([L383–L387](../../../../src/hyprpilot/daemon.rs.html#383))

```rust,ignore
fn save_tui_config(&self)
```

- **What it does**: Persists configuration/state for `save tui config` on `DaemonCore`; calls `TuiConfig::save`.
- **Calls**: [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-448)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018)

<a id="fn-src-daemon-rs-daemoncore-new-389"></a>

#### `DaemonCore::new` — `private` ([L389–L420](../../../../src/hyprpilot/daemon.rs.html#389))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`; calls `AppConfig::ensure_telemetry_install_id`, `AppConfig::save`.
- **Calls**: [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-542), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-522)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-729), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2803), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2827)

<a id="fn-src-daemon-rs-daemoncore-record_telemetry-422"></a>

#### `DaemonCore::record_telemetry` — `private` ([L422–L426](../../../../src/hyprpilot/daemon.rs.html#422))

```rust,ignore
fn record_telemetry(&self, event: &str, props: BTreeMap<String, String>)
```

- **What it does**: Executes `record telemetry` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-729), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1506), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1878)

<a id="fn-src-daemon-rs-daemoncore-telemetry_flush_target-428"></a>

#### `DaemonCore::telemetry_flush_target` — `private` ([L428–L449](../../../../src/hyprpilot/daemon.rs.html#428))

```rust,ignore
fn telemetry_flush_target( &self, ) -> Option<(Arc<crate::telemetry::TelemetryClient>, String, String, &'static str)>
```

- **What it does**: Executes `telemetry flush target` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-729)

<a id="fn-src-daemon-rs-daemoncore-global_state-451"></a>

#### `DaemonCore::global_state` — `private` ([L451–L531](../../../../src/hyprpilot/daemon.rs.html#451))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-530), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-237)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-589), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-533"></a>

#### `DaemonCore::conversation_view` — `private` ([L533–L583](../../../../src/hyprpilot/daemon.rs.html#533))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `wire_messages_from_db`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-288), [`wire_messages_from_db`](#fn-src-daemon-rs-wire_messages_from_db-77)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1506), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2827)

<a id="fn-src-daemon-rs-daemoncore-broadcast-585"></a>

#### `DaemonCore::broadcast` — `private` ([L585–L587](../../../../src/hyprpilot/daemon.rs.html#585))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-589), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-701), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1506), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1642), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1878)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-589"></a>

#### `DaemonCore::broadcast_global` — `private` ([L589–L592](../../../../src/hyprpilot/daemon.rs.html#589))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-451), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-585)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-966), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1506), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1642), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1878), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2365)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-594"></a>

#### `DaemonCore::send_to_client` — `private` ([L594–L604](../../../../src/hyprpilot/daemon.rs.html#594))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1506), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2827)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-606"></a>

#### `DaemonCore::set_client_view` — `private` ([L606–L610](../../../../src/hyprpilot/daemon.rs.html#606))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1506), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2827)

<a id="fn-src-daemon-rs-lockfileguard-drop-619"></a>

#### `LockFileGuard::drop` — `private` ([L619–L624](../../../../src/hyprpilot/daemon.rs.html#619))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-627"></a>

#### `pid_is_alive` — `private` ([L627–L653](../../../../src/hyprpilot/daemon.rs.html#627))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-655)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-655"></a>

#### `try_acquire_pid_lock` — `private` ([L655–L687](../../../../src/hyprpilot/daemon.rs.html#655))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-627)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-729), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2550)

<a id="fn-src-daemon-rs-ensure_private_dir-689"></a>

#### `ensure_private_dir` — `private` ([L689–L693](../../../../src/hyprpilot/daemon.rs.html#689))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-729), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2550)

<a id="fn-src-daemon-rs-quit_allowed-696"></a>

#### `quit_allowed` — `private` ([L696–L699](../../../../src/hyprpilot/daemon.rs.html#696))

```rust,ignore
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool
```

- **What it does**: Whether an unforced `DaemonCmd::QuitDaemon` from `requester` may stop the daemon.
- **Calls**: [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-2533)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-729), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2803)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-701"></a>

#### `trigger_daemon_shutdown` — `private` ([L701–L727](../../../../src/hyprpilot/daemon.rs.html#701))

```rust,ignore
fn trigger_daemon_shutdown( core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path, )
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-585), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-130)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-729)

<a id="fn-src-daemon-rs-run_daemon-729"></a>

#### `run_daemon` — `pub` ([L729–L943](../../../../src/hyprpilot/daemon.rs.html#729))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `AppConfig::active_provider`, `DaemonCore::record_telemetry`, `HistoryDb::checkpoint_wal`, `DaemonCore::telemetry_flush_target`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-530), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-422), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-130), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-428), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-327), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-689), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-655), [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-2533), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-512), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-438), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-389), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-945), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-701), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-696), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-945"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L945–L964](../../../../src/hyprpilot/daemon.rs.html#945))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `AuthMode::requires_token`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-530), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-966)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-729), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-966"></a>

#### `spawn_daemon_fetch` — `private` ([L966–L1016](../../../../src/hyprpilot/daemon.rs.html#966))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::save_app_config`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-589), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-365), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-377), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-945), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018)

<a id="fn-src-daemon-rs-handle_daemon_cmd-1018"></a>

#### `handle_daemon_cmd` — `private` ([L1018–L1504](../../../../src/hyprpilot/daemon.rs.html#1018))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCmd::mutates_config`, `DaemonCore::global_state`, `DaemonCore::conversation_view`, `DaemonCore::send_to_client`.
- **Calls**: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-258), [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-451), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-533), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-594), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-606), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::branch_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-branch_conversation-316), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-589), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-340), [`HistoryDb::list_conversations_paged`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations_paged-244), [`HistoryDb::rename_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-rename_conversation-158), [`HistoryDb::set_conversation_pinned`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-set_conversation_pinned-170), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-377), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-365), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-530), [`DaemonCore::save_tui_config`](#fn-src-daemon-rs-daemoncore-save_tui_config-383), [`TuiConfig::current_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-current_layout-374), [`TuiConfig::apply_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-apply_layout-382), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-422), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1506), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1642), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-945), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-966), [`TuiConfig::normalize_layout_name`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-366)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-729)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-1506"></a>

#### `start_prompt_in_daemon` — `private` ([L1506–L1640](../../../../src/hyprpilot/daemon.rs.html#1506))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `DaemonCore::broadcast_global`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-365), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-530), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-589), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-422), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-178), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-606), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-533), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-594), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-204), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-288), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-585), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-378), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2496), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1878)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018)

<a id="fn-src-daemon-rs-regenerate_in_daemon-1642"></a>

#### `regenerate_in_daemon` — `private` ([L1642–L1717](../../../../src/hyprpilot/daemon.rs.html#1642))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-365), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-530), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-288), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-589), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-585), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2496), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1878)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1018)

<a id="fn-src-daemon-rs-tooltagstreamfilter-find_ci-1734"></a>

#### `ToolTagStreamFilter::find_ci` — `private` ([L1734–L1747](../../../../src/hyprpilot/daemon.rs.html#1734))

```rust,ignore
fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize>
```

- **What it does**: Executes `find ci` on `ToolTagStreamFilter`; calls `nb_or_empty`.
- **Calls**: [`nb_or_empty`](#fn-src-daemon-rs-nb_or_empty-1865)
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-pending_open_prefix_len-1749"></a>

#### `ToolTagStreamFilter::pending_open_prefix_len` — `private` ([L1749–L1777](../../../../src/hyprpilot/daemon.rs.html#1749))

```rust,ignore
fn pending_open_prefix_len(buf: &str) -> Option<usize>
```

- **What it does**: Executes `pending open prefix len` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-push-1779"></a>

#### `ToolTagStreamFilter::push` — `private` ([L1779–L1853](../../../../src/hyprpilot/daemon.rs.html#1779))

```rust,ignore
fn push(&mut self, chunk: &str) -> String
```

- **What it does**: Executes `push` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-finish-1855"></a>

#### `ToolTagStreamFilter::finish` — `private` ([L1855–L1862](../../../../src/hyprpilot/daemon.rs.html#1855))

```rust,ignore
fn finish(&mut self) -> String
```

- **What it does**: Executes `finish` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1878), [`[test] tool_tag_stream_filter_strips_split_chunks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-2910), [`[test] tool_tag_stream_filter_strips_fenced_blocks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-2923), [`render_markdown_lines_cached`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached-16)

<a id="fn-src-daemon-rs-nb_or_empty-1865"></a>

#### `nb_or_empty` — `private` ([L1865–L1867](../../../../src/hyprpilot/daemon.rs.html#1865))

```rust,ignore
fn nb_or_empty(b: &[u8]) -> &[u8]
```

- **What it does**: Executes `nb or empty`.
- **Calls**: *none (leaf)*
- **Called by**: [`ToolTagStreamFilter::find_ci`](#fn-src-daemon-rs-tooltagstreamfilter-find_ci-1734)

<a id="fn-src-daemon-rs-default_search_limit-1869"></a>

#### `default_search_limit` — `private` ([L1869–L1871](../../../../src/hyprpilot/daemon.rs.html#1869))

```rust,ignore
fn default_search_limit() -> usize
```

- **What it does**: Executes `default search limit`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true_flag-1873"></a>

#### `default_true_flag` — `private` ([L1873–L1875](../../../../src/hyprpilot/daemon.rs.html#1873))

```rust,ignore
fn default_true_flag() -> bool
```

- **What it does**: Executes `default true flag`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-spawn_stream_task-1878"></a>

#### `spawn_stream_task` — `private` ([L1878–L2348](../../../../src/hyprpilot/daemon.rs.html#1878))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `DaemonCore::broadcast_global`, `ToolTagStreamFilter::finish`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-585), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-589), [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-1855), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-422), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-226), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-204), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-2350), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2365), [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1506), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1642)

<a id="fn-src-daemon-rs-resolve_conv_title-2350"></a>

#### `resolve_conv_title` — `private` ([L2350–L2361](../../../../src/hyprpilot/daemon.rs.html#2350))

```rust,ignore
fn resolve_conv_title(core: &DaemonCore, conv_id: i64) -> String
```

- **What it does**: Executes `resolve conv title`; calls `HistoryDb::get_conversation`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1878), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2365)

<a id="fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2365"></a>

#### `run_agent_tool_with_ssh_prompt` — `private` ([L2365–L2491](../../../../src/hyprpilot/daemon.rs.html#2365))

```rust,ignore
async fn run_agent_tool_with_ssh_prompt( st: &Arc<Mutex<DaemonCore>>, conv_id: i64, call: &crate::agent::ToolCall, summary: &str, abort_rx: &mut oneshot::Receiver<()>, stopped_early: &mut bool, ) -> (&'static str, String, String)
```

- **What it does**: Runs a single agent tool call, transparently pausing for an interactive SSH password prompt (up to 3 attempts) if a remote host rejects passwordless (`BatchMode=yes`) authentication.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-589), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-2350)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1878)

<a id="fn-src-daemon-rs-history_for_model-2496"></a>

#### `history_for_model` — `private` ([L2496–L2509](../../../../src/hyprpilot/daemon.rs.html#2496))

```rust,ignore
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage>
```

- **What it does**: Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]` placeholders and empty turns, then merges consecutive same-role turns (left behind by failed or stopped requests) so every provider receives a strictly alternating conversation.
- **Calls**: [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1506), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1642), [`[test] history_for_model_drops_placeholders_and_alternates_roles`](#fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-2772)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-2517"></a>

#### `DaemonHandle::from_sender` — `pub` ([L2517–L2519](../../../../src/hyprpilot/daemon.rs.html#2517))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-9088)

<a id="fn-src-daemon-rs-daemonhandle-send-2521"></a>

#### `DaemonHandle::send` — `pub` ([L2521–L2523](../../../../src/hyprpilot/daemon.rs.html#2521))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true-2526"></a>

#### `default_true` — `private` ([L2526–L2528](../../../../src/hyprpilot/daemon.rs.html#2526))

```rust,ignore
fn default_true() -> bool
```

- **What it does**: Executes `default true`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-daemon_binary_replaced-2533"></a>

#### `daemon_binary_replaced` — `private` ([L2533–L2548](../../../../src/hyprpilot/daemon.rs.html#2533))

```rust,ignore
fn daemon_binary_replaced() -> bool
```

- **What it does**: True when the running daemon's executable was replaced or removed on disk since startup (an upgrade), so a newer client may restart it even while it is busy. The first call records the binary's identity.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-696), [`run_daemon`](#fn-src-daemon-rs-run_daemon-729)

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-2550"></a>

#### `connect_or_spawn_daemon` — `pub` ([L2550–L2637](../../../../src/hyprpilot/daemon.rs.html#2550))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-327), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-689), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2660), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-655), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-2726)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1266), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-841), [`TuiClient::poll_connection`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1172)

<a id="fn-src-daemon-rs-read_line_unbuffered-2640"></a>

#### `read_line_unbuffered` — `private` ([L2640–L2658](../../../../src/hyprpilot/daemon.rs.html#2640))

```rust,ignore
fn read_line_unbuffered(stream: &mut LocalStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `LocalStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2660), [`stop_running_daemon_for_upgrade`](#fn-src-daemon-rs-stop_running_daemon_for_upgrade-2704)

<a id="fn-src-daemon-rs-try_connect_matching_build-2660"></a>

#### `try_connect_matching_build` — `private` ([L2660–L2700](../../../../src/hyprpilot/daemon.rs.html#2660))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<LocalStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-2640)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2550)

<a id="fn-src-daemon-rs-stop_running_daemon_for_upgrade-2704"></a>

#### `stop_running_daemon_for_upgrade` — `pub` ([L2704–L2724](../../../../src/hyprpilot/daemon.rs.html#2704))

```rust,ignore
pub fn stop_running_daemon_for_upgrade()
```

- **What it does**: Asks a running `hyprpilotd` instance to checkpoint and shut down so a newly updated daemon binary can launch cleanly on next connect or restart. Best-effort and never blocks long.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-327), [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-2640)
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-102), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-8845)

<a id="fn-src-daemon-rs-spawn_daemon_process-2726"></a>

#### `spawn_daemon_process` — `private` ([L2726–L2752](../../../../src/hyprpilot/daemon.rs.html#2726))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`.
- **Calls**: *none (leaf)*
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2550)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-row-2759"></a>
- **`row`** ([L2759–L2769](../../../../src/hyprpilot/daemon.rs.html#2759)) — Automated test verifying: row. Exercises: *self-contained*
<a id="fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-2772"></a>
- **`history_for_model_drops_placeholders_and_alternates_roles`** ([L2772–L2785](../../../../src/hyprpilot/daemon.rs.html#2772)) — Automated test verifying: history for model drops placeholders and alternates roles. Exercises: [`history_for_model`](#fn-src-daemon-rs-history_for_model-2496)
<a id="fn-src-daemon-rs-config_mutating_commands_are_flagged-2788"></a>
- **`config_mutating_commands_are_flagged`** ([L2788–L2793](../../../../src/hyprpilot/daemon.rs.html#2788)) — Automated test verifying: config mutating commands are flagged. Exercises: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-258)
<a id="fn-src-daemon-rs-hello_without_replaceable_field_defaults_to_replaceable-2796"></a>
- **`hello_without_replaceable_field_defaults_to_replaceable`** ([L2796–L2800](../../../../src/hyprpilot/daemon.rs.html#2796)) — Automated test verifying: hello without replaceable field defaults to replaceable. Exercises: *self-contained*
<a id="fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2803"></a>
- **`unforced_quit_from_a_stale_client_spares_a_shared_daemon`** ([L2803–L2824](../../../../src/hyprpilot/daemon.rs.html#2803)) — Automated test verifying: unforced quit from a stale client spares a shared daemon. Exercises: [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-389), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-696)
<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2827"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L2827–L2907](../../../../src/hyprpilot/daemon.rs.html#2827)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-606), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-533), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-594), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-389)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-2910"></a>
- **`tool_tag_stream_filter_strips_split_chunks`** ([L2910–L2920](../../../../src/hyprpilot/daemon.rs.html#2910)) — Automated test verifying: tool tag stream filter strips split chunks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-1855)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-2923"></a>
- **`tool_tag_stream_filter_strips_fenced_blocks`** ([L2923–L2933](../../../../src/hyprpilot/daemon.rs.html#2923)) — Automated test verifying: tool tag stream filter strips fenced blocks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-1855)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (26 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L26](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-729)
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

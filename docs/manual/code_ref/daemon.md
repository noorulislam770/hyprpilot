# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 2912 | 16 | 47 | 8 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (2912 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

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
- **`struct DaemonCore`** (`private`, [L344–L360](../../../../src/hyprpilot/daemon.rs.html#344))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`, `next_agent_prompt_id: u64`, `pending_agent_prompts: Vec<(`, `crate: :agent::AgentPromptRequest`, `oneshot: :Sender<(bool, Option<String>)>`, `persist_config: bool`, `telemetry: Arc<crate::telemetry::TelemetryClient>`
- **`struct LockFileGuard`** (`private`, [L595–L598](../../../../src/hyprpilot/daemon.rs.html#595))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`enum FilterTagState`** (`private`, [L1698–L1703](../../../../src/hyprpilot/daemon.rs.html#1698))
  - *Variants*: `Outside`, `XmlToolTag`, `FencedToolTag`
- **`struct ToolTagStreamFilter`** (`private`, [L1706–L1709](../../../../src/hyprpilot/daemon.rs.html#1706))
  - *Fields*: `state: FilterTagState`, `buf: String`
- **`struct DaemonHandle`** (`pub`, [L2490–L2492](../../../../src/hyprpilot/daemon.rs.html#2490))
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
- **Called by**: [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-515), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2720)

<a id="fn-src-daemon-rs-daemoncmd-mutates_config-258"></a>

#### `DaemonCmd::mutates_config` — `private` ([L258–L282](../../../../src/hyprpilot/daemon.rs.html#258))

```rust,ignore
fn mutates_config(&self) -> bool
```

- **What it does**: Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998), [`[test] config_mutating_commands_are_flagged`](#fn-src-daemon-rs-config_mutating_commands_are_flagged-2766)

<a id="fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-364"></a>

#### `DaemonCore::refresh_configs_from_disk` — `private` ([L364–L374](../../../../src/hyprpilot/daemon.rs.html#364))

```rust,ignore
fn refresh_configs_from_disk(&mut self)
```

- **What it does**: Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-459), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-412)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-946), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1485), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1620)

<a id="fn-src-daemon-rs-daemoncore-save_app_config-376"></a>

#### `DaemonCore::save_app_config` — `private` ([L376–L380](../../../../src/hyprpilot/daemon.rs.html#376))

```rust,ignore
fn save_app_config(&self)
```

- **What it does**: Persists configuration/state for `save app config` on `DaemonCore`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-510)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-946), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998)

<a id="fn-src-daemon-rs-daemoncore-save_tui_config-382"></a>

#### `DaemonCore::save_tui_config` — `private` ([L382–L386](../../../../src/hyprpilot/daemon.rs.html#382))

```rust,ignore
fn save_tui_config(&self)
```

- **What it does**: Persists configuration/state for `save tui config` on `DaemonCore`; calls `TuiConfig::save`.
- **Calls**: [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-448)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998)

<a id="fn-src-daemon-rs-daemoncore-new-388"></a>

#### `DaemonCore::new` — `private` ([L388–L408](../../../../src/hyprpilot/daemon.rs.html#388))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-711), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2781), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2805)

<a id="fn-src-daemon-rs-daemoncore-record_telemetry-410"></a>

#### `DaemonCore::record_telemetry` — `private` ([L410–L414](../../../../src/hyprpilot/daemon.rs.html#410))

```rust,ignore
fn record_telemetry(&self, event: &str, props: BTreeMap<String, String>)
```

- **What it does**: Executes `record telemetry` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-711), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1485), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1856)

<a id="fn-src-daemon-rs-daemoncore-telemetry_flush_target-416"></a>

#### `DaemonCore::telemetry_flush_target` — `private` ([L416–L431](../../../../src/hyprpilot/daemon.rs.html#416))

```rust,ignore
fn telemetry_flush_target( &self, ) -> Option<(Arc<crate::telemetry::TelemetryClient>, String, String)>
```

- **What it does**: Executes `telemetry flush target` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-711)

<a id="fn-src-daemon-rs-daemoncore-global_state-433"></a>

#### `DaemonCore::global_state` — `private` ([L433–L513](../../../../src/hyprpilot/daemon.rs.html#433))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-237)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-571), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-515"></a>

#### `DaemonCore::conversation_view` — `private` ([L515–L565](../../../../src/hyprpilot/daemon.rs.html#515))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `wire_messages_from_db`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-288), [`wire_messages_from_db`](#fn-src-daemon-rs-wire_messages_from_db-77)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1485), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2805)

<a id="fn-src-daemon-rs-daemoncore-broadcast-567"></a>

#### `DaemonCore::broadcast` — `private` ([L567–L569](../../../../src/hyprpilot/daemon.rs.html#567))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-571), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-683), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1485), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1620), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1856)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-571"></a>

#### `DaemonCore::broadcast_global` — `private` ([L571–L574](../../../../src/hyprpilot/daemon.rs.html#571))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-433), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-567)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-946), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1485), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1620), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1856), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2343)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-576"></a>

#### `DaemonCore::send_to_client` — `private` ([L576–L586](../../../../src/hyprpilot/daemon.rs.html#576))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1485), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2805)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-588"></a>

#### `DaemonCore::set_client_view` — `private` ([L588–L592](../../../../src/hyprpilot/daemon.rs.html#588))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1485), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2805)

<a id="fn-src-daemon-rs-lockfileguard-drop-601"></a>

#### `LockFileGuard::drop` — `private` ([L601–L606](../../../../src/hyprpilot/daemon.rs.html#601))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-609"></a>

#### `pid_is_alive` — `private` ([L609–L635](../../../../src/hyprpilot/daemon.rs.html#609))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-637)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-637"></a>

#### `try_acquire_pid_lock` — `private` ([L637–L669](../../../../src/hyprpilot/daemon.rs.html#637))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-609)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-711), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2528)

<a id="fn-src-daemon-rs-ensure_private_dir-671"></a>

#### `ensure_private_dir` — `private` ([L671–L675](../../../../src/hyprpilot/daemon.rs.html#671))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-711), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2528)

<a id="fn-src-daemon-rs-quit_allowed-678"></a>

#### `quit_allowed` — `private` ([L678–L681](../../../../src/hyprpilot/daemon.rs.html#678))

```rust,ignore
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool
```

- **What it does**: Whether an unforced `DaemonCmd::QuitDaemon` from `requester` may stop the daemon.
- **Calls**: [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-2511)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-711), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2781)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-683"></a>

#### `trigger_daemon_shutdown` — `private` ([L683–L709](../../../../src/hyprpilot/daemon.rs.html#683))

```rust,ignore
fn trigger_daemon_shutdown( core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path, )
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-567), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-130)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-711)

<a id="fn-src-daemon-rs-run_daemon-711"></a>

#### `run_daemon` — `pub` ([L711–L923](../../../../src/hyprpilot/daemon.rs.html#711))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `AppConfig::active_provider`, `DaemonCore::record_telemetry`, `HistoryDb::checkpoint_wal`, `DaemonCore::telemetry_flush_target`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-410), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-130), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-416), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-327), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-671), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-637), [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-2511), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-500), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-438), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-388), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-925), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-683), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-678), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-925"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L925–L944](../../../../src/hyprpilot/daemon.rs.html#925))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `AuthMode::requires_token`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-946)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-711), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-946"></a>

#### `spawn_daemon_fetch` — `private` ([L946–L996](../../../../src/hyprpilot/daemon.rs.html#946))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::save_app_config`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-571), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-364), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-376), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-925), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998)

<a id="fn-src-daemon-rs-handle_daemon_cmd-998"></a>

#### `handle_daemon_cmd` — `private` ([L998–L1483](../../../../src/hyprpilot/daemon.rs.html#998))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCmd::mutates_config`, `DaemonCore::global_state`, `DaemonCore::conversation_view`, `DaemonCore::send_to_client`.
- **Calls**: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-258), [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-433), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-515), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-576), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-588), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::branch_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-branch_conversation-316), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-571), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-340), [`HistoryDb::list_conversations_paged`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations_paged-244), [`HistoryDb::rename_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-rename_conversation-158), [`HistoryDb::set_conversation_pinned`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-set_conversation_pinned-170), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-376), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-364), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`DaemonCore::save_tui_config`](#fn-src-daemon-rs-daemoncore-save_tui_config-382), [`TuiConfig::current_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-current_layout-374), [`TuiConfig::apply_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-apply_layout-382), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-410), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1485), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1620), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-925), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-946), [`TuiConfig::normalize_layout_name`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-366)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-711)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-1485"></a>

#### `start_prompt_in_daemon` — `private` ([L1485–L1618](../../../../src/hyprpilot/daemon.rs.html#1485))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `DaemonCore::broadcast_global`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-364), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-571), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-410), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-178), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-588), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-515), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-576), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-204), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-288), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-567), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-378), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2474), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1856)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998)

<a id="fn-src-daemon-rs-regenerate_in_daemon-1620"></a>

#### `regenerate_in_daemon` — `private` ([L1620–L1695](../../../../src/hyprpilot/daemon.rs.html#1620))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-364), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-518), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-288), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-571), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-567), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2474), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1856)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-998)

<a id="fn-src-daemon-rs-tooltagstreamfilter-find_ci-1712"></a>

#### `ToolTagStreamFilter::find_ci` — `private` ([L1712–L1725](../../../../src/hyprpilot/daemon.rs.html#1712))

```rust,ignore
fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize>
```

- **What it does**: Executes `find ci` on `ToolTagStreamFilter`; calls `nb_or_empty`.
- **Calls**: [`nb_or_empty`](#fn-src-daemon-rs-nb_or_empty-1843)
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-pending_open_prefix_len-1727"></a>

#### `ToolTagStreamFilter::pending_open_prefix_len` — `private` ([L1727–L1755](../../../../src/hyprpilot/daemon.rs.html#1727))

```rust,ignore
fn pending_open_prefix_len(buf: &str) -> Option<usize>
```

- **What it does**: Executes `pending open prefix len` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-push-1757"></a>

#### `ToolTagStreamFilter::push` — `private` ([L1757–L1831](../../../../src/hyprpilot/daemon.rs.html#1757))

```rust,ignore
fn push(&mut self, chunk: &str) -> String
```

- **What it does**: Executes `push` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-finish-1833"></a>

#### `ToolTagStreamFilter::finish` — `private` ([L1833–L1840](../../../../src/hyprpilot/daemon.rs.html#1833))

```rust,ignore
fn finish(&mut self) -> String
```

- **What it does**: Executes `finish` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1856), [`[test] tool_tag_stream_filter_strips_split_chunks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-2888), [`[test] tool_tag_stream_filter_strips_fenced_blocks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-2901), [`render_markdown_lines_cached`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached-16)

<a id="fn-src-daemon-rs-nb_or_empty-1843"></a>

#### `nb_or_empty` — `private` ([L1843–L1845](../../../../src/hyprpilot/daemon.rs.html#1843))

```rust,ignore
fn nb_or_empty(b: &[u8]) -> &[u8]
```

- **What it does**: Executes `nb or empty`.
- **Calls**: *none (leaf)*
- **Called by**: [`ToolTagStreamFilter::find_ci`](#fn-src-daemon-rs-tooltagstreamfilter-find_ci-1712)

<a id="fn-src-daemon-rs-default_search_limit-1847"></a>

#### `default_search_limit` — `private` ([L1847–L1849](../../../../src/hyprpilot/daemon.rs.html#1847))

```rust,ignore
fn default_search_limit() -> usize
```

- **What it does**: Executes `default search limit`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true_flag-1851"></a>

#### `default_true_flag` — `private` ([L1851–L1853](../../../../src/hyprpilot/daemon.rs.html#1851))

```rust,ignore
fn default_true_flag() -> bool
```

- **What it does**: Executes `default true flag`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-spawn_stream_task-1856"></a>

#### `spawn_stream_task` — `private` ([L1856–L2326](../../../../src/hyprpilot/daemon.rs.html#1856))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `DaemonCore::broadcast_global`, `ToolTagStreamFilter::finish`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-567), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-571), [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-1833), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-410), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-226), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-204), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-2328), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2343), [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1485), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1620)

<a id="fn-src-daemon-rs-resolve_conv_title-2328"></a>

#### `resolve_conv_title` — `private` ([L2328–L2339](../../../../src/hyprpilot/daemon.rs.html#2328))

```rust,ignore
fn resolve_conv_title(core: &DaemonCore, conv_id: i64) -> String
```

- **What it does**: Executes `resolve conv title`; calls `HistoryDb::get_conversation`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1856), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2343)

<a id="fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2343"></a>

#### `run_agent_tool_with_ssh_prompt` — `private` ([L2343–L2469](../../../../src/hyprpilot/daemon.rs.html#2343))

```rust,ignore
async fn run_agent_tool_with_ssh_prompt( st: &Arc<Mutex<DaemonCore>>, conv_id: i64, call: &crate::agent::ToolCall, summary: &str, abort_rx: &mut oneshot::Receiver<()>, stopped_early: &mut bool, ) -> (&'static str, String, String)
```

- **What it does**: Runs a single agent tool call, transparently pausing for an interactive SSH password prompt (up to 3 attempts) if a remote host rejects passwordless (`BatchMode=yes`) authentication.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-571), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-2328)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1856)

<a id="fn-src-daemon-rs-history_for_model-2474"></a>

#### `history_for_model` — `private` ([L2474–L2487](../../../../src/hyprpilot/daemon.rs.html#2474))

```rust,ignore
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage>
```

- **What it does**: Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]` placeholders and empty turns, then merges consecutive same-role turns (left behind by failed or stopped requests) so every provider receives a strictly alternating conversation.
- **Calls**: [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1485), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1620), [`[test] history_for_model_drops_placeholders_and_alternates_roles`](#fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-2750)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-2495"></a>

#### `DaemonHandle::from_sender` — `pub` ([L2495–L2497](../../../../src/hyprpilot/daemon.rs.html#2495))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-9084)

<a id="fn-src-daemon-rs-daemonhandle-send-2499"></a>

#### `DaemonHandle::send` — `pub` ([L2499–L2501](../../../../src/hyprpilot/daemon.rs.html#2499))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true-2504"></a>

#### `default_true` — `private` ([L2504–L2506](../../../../src/hyprpilot/daemon.rs.html#2504))

```rust,ignore
fn default_true() -> bool
```

- **What it does**: Executes `default true`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-daemon_binary_replaced-2511"></a>

#### `daemon_binary_replaced` — `private` ([L2511–L2526](../../../../src/hyprpilot/daemon.rs.html#2511))

```rust,ignore
fn daemon_binary_replaced() -> bool
```

- **What it does**: True when the running daemon's executable was replaced or removed on disk since startup (an upgrade), so a newer client may restart it even while it is busy. The first call records the binary's identity.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-678), [`run_daemon`](#fn-src-daemon-rs-run_daemon-711)

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-2528"></a>

#### `connect_or_spawn_daemon` — `pub` ([L2528–L2615](../../../../src/hyprpilot/daemon.rs.html#2528))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-327), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-671), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2638), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-637), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-2704)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1266), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-841), [`TuiClient::poll_connection`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1172)

<a id="fn-src-daemon-rs-read_line_unbuffered-2618"></a>

#### `read_line_unbuffered` — `private` ([L2618–L2636](../../../../src/hyprpilot/daemon.rs.html#2618))

```rust,ignore
fn read_line_unbuffered(stream: &mut LocalStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `LocalStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2638), [`stop_running_daemon_for_upgrade`](#fn-src-daemon-rs-stop_running_daemon_for_upgrade-2682)

<a id="fn-src-daemon-rs-try_connect_matching_build-2638"></a>

#### `try_connect_matching_build` — `private` ([L2638–L2678](../../../../src/hyprpilot/daemon.rs.html#2638))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<LocalStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-2618)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2528)

<a id="fn-src-daemon-rs-stop_running_daemon_for_upgrade-2682"></a>

#### `stop_running_daemon_for_upgrade` — `pub` ([L2682–L2702](../../../../src/hyprpilot/daemon.rs.html#2682))

```rust,ignore
pub fn stop_running_daemon_for_upgrade()
```

- **What it does**: Asks a running `hyprpilotd` instance to checkpoint and shut down so a newly updated daemon binary can launch cleanly on next connect or restart. Best-effort and never blocks long.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-327), [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-2618)
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-102), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-8841)

<a id="fn-src-daemon-rs-spawn_daemon_process-2704"></a>

#### `spawn_daemon_process` — `private` ([L2704–L2730](../../../../src/hyprpilot/daemon.rs.html#2704))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`.
- **Calls**: *none (leaf)*
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2528)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-row-2737"></a>
- **`row`** ([L2737–L2747](../../../../src/hyprpilot/daemon.rs.html#2737)) — Automated test verifying: row. Exercises: *self-contained*
<a id="fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-2750"></a>
- **`history_for_model_drops_placeholders_and_alternates_roles`** ([L2750–L2763](../../../../src/hyprpilot/daemon.rs.html#2750)) — Automated test verifying: history for model drops placeholders and alternates roles. Exercises: [`history_for_model`](#fn-src-daemon-rs-history_for_model-2474)
<a id="fn-src-daemon-rs-config_mutating_commands_are_flagged-2766"></a>
- **`config_mutating_commands_are_flagged`** ([L2766–L2771](../../../../src/hyprpilot/daemon.rs.html#2766)) — Automated test verifying: config mutating commands are flagged. Exercises: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-258)
<a id="fn-src-daemon-rs-hello_without_replaceable_field_defaults_to_replaceable-2774"></a>
- **`hello_without_replaceable_field_defaults_to_replaceable`** ([L2774–L2778](../../../../src/hyprpilot/daemon.rs.html#2774)) — Automated test verifying: hello without replaceable field defaults to replaceable. Exercises: *self-contained*
<a id="fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2781"></a>
- **`unforced_quit_from_a_stale_client_spares_a_shared_daemon`** ([L2781–L2802](../../../../src/hyprpilot/daemon.rs.html#2781)) — Automated test verifying: unforced quit from a stale client spares a shared daemon. Exercises: [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-388), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-678)
<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2805"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L2805–L2885](../../../../src/hyprpilot/daemon.rs.html#2805)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-588), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-515), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-576), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-388)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-2888"></a>
- **`tool_tag_stream_filter_strips_split_chunks`** ([L2888–L2898](../../../../src/hyprpilot/daemon.rs.html#2888)) — Automated test verifying: tool tag stream filter strips split chunks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-1833)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-2901"></a>
- **`tool_tag_stream_filter_strips_fenced_blocks`** ([L2901–L2911](../../../../src/hyprpilot/daemon.rs.html#2901)) — Automated test verifying: tool tag stream filter strips fenced blocks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-1833)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (26 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L26](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-711)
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

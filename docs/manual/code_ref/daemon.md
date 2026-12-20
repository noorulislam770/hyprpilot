# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 4187 | 20 | 54 | 16 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (4187 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

> Shared multi-chat session daemon (`hyprpilotd`) and client connector. Owns `HistoryDb`, `AppConfig`, `TuiConfig`, per-client viewports, and concurrent per-conversation Tokio streaming tasks. See `crate::manual::daemon_and_ipc` for wire schemas and sequence diagrams.

### Data Structures, Enums & Constants

- **`const BUILD_ID`** (`pub`, [L30–L30](../../../../src/hyprpilot/daemon.rs.html#30))
- **`const TELEMETRY_FLUSH_INTERVAL_SECS`** (`pub`, [L33–L33](../../../../src/hyprpilot/daemon.rs.html#33))
  - *Purpose*: How often `hyprpilotd` ships queued anonymous telemetry (in addition to the flush after each reply).
- **`const AGENT_PROMPT_TIMEOUT_SECS`** (`private`, [L34–L34](../../../../src/hyprpilot/daemon.rs.html#34))
- **`const MAX_DAEMON_LOG_BYTES`** (`private`, [L35–L35](../../../../src/hyprpilot/daemon.rs.html#35))
- **`enum ClientKind`** (`pub`, [L39–L42](../../../../src/hyprpilot/daemon.rs.html#39))
  - *Variants*: `Gui`, `Tui`
- **`struct WireMessage`** (`pub`, [L45–L52](../../../../src/hyprpilot/daemon.rs.html#45))
  - *Fields*: `role: String`, `content: String`, `model: Option<String>`, `stats: Option<ResponseStats>`
- **`struct WireConversation`** (`pub`, [L55–L66](../../../../src/hyprpilot/daemon.rs.html#55))
  - *Fields*: `id: i64`, `title: String`, `model: String`, `updated_at: String`, `pinned: bool`, `is_branch: bool`
- **`struct ActiveStreamSummary`** (`pub`, [L101–L105](../../../../src/hyprpilot/daemon.rs.html#101))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`
- **`struct GlobalState`** (`pub`, [L108–L131](../../../../src/hyprpilot/daemon.rs.html#108))
  - *Fields*: `active_provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `web_search_enabled: bool`, `smart_context: bool`, `pending_agent_prompt: Option<crate::agent::AgentPromptRequest>`, `providers: Vec<(String, String, String)>`, `models: Vec<String>`, `tui_config: TuiConfig`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `status: String`
- **`struct ConversationView`** (`pub`, [L134–L143](../../../../src/hyprpilot/daemon.rs.html#134))
  - *Fields*: `conversation_id: Option<i64>`, `title: String`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_model: Option<String>`, `streaming_reply: String`, `tool_trace: Vec<crate::agent::ToolTraceNode>`
- **`enum DaemonCmd`** (`pub`, [L147–L263](../../../../src/hyprpilot/daemon.rs.html#147))
  - *Variants*: `Handshake`, `GetState`, `SelectConversation`, `SendPrompt`, `RegenerateLast`, `StopStream`, `BranchFrom`, `DeleteConversation`, `SearchConversations`, `RenameConversation`, `SetConversationPinned`, `SelectProvider`, `SelectModel`, `FetchModels`, `ToggleLinuxQuick`, `SetLinuxQuick`, `ToggleAgentMode`, `SetAgentMode`, `ToggleWebSearch`, `SetWebSearch`, `RespondAgentPrompt`, `SetActivePortal`, `FetchModelsForProvider`, `SetPreviewSide`
- **`enum DaemonEvent`** (`pub`, [L296–L340](../../../../src/hyprpilot/daemon.rs.html#296))
  - *Variants*: `Hello`, `GlobalSnapshot`, `ConversationSync`, `StreamStarted`, `StreamDelta`, `ToolTraceUpdated`, `StreamFinished`, `SearchResults`, `Shutdown`, `Disconnected`
- **`struct ActiveStream`** (`private`, [L342–L350](../../../../src/hyprpilot/daemon.rs.html#342))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`, `accumulated_reply: String`, `tool_trace: Vec<crate::agent::ToolTraceNode>`, `is_regenerate: bool`, `abort_tx: Option<oneshot::Sender<()>>`
- **`struct ClientSlot`** (`private`, [L352–L357](../../../../src/hyprpilot/daemon.rs.html#352))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`, `kind: Option<ClientKind>`
- **`struct DaemonCore`** (`private`, [L359–L377](../../../../src/hyprpilot/daemon.rs.html#359))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`, `next_agent_prompt_id: u64`, `last_tui_conversation_id: Option<i64>`, `pending_agent_prompts: Vec<(`, `crate: :agent::AgentPromptRequest`, `oneshot: :Sender<(bool, Option<String>)>`, `persist_config: bool`, `last_client_kind: Option<ClientKind>`, `telemetry: Arc<crate::telemetry::TelemetryClient>`
- **`struct LockFileGuard`** (`private`, [L676–L679](../../../../src/hyprpilot/daemon.rs.html#676))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`enum FilterTagState`** (`private`, [L1934–L1939](../../../../src/hyprpilot/daemon.rs.html#1934))
  - *Variants*: `Outside`, `XmlToolTag`, `FencedToolTag`
- **`struct ToolTagStreamFilter`** (`private`, [L1942–L1945](../../../../src/hyprpilot/daemon.rs.html#1942))
  - *Fields*: `state: FilterTagState`, `buf: String`
- **`enum AgentPromptWait`** (`private`, [L2773–L2778](../../../../src/hyprpilot/daemon.rs.html#2773))
  - *Variants*: `Response`, `ResponderDropped`, `TimedOut`, `Aborted`
- **`struct DaemonHandle`** (`pub`, [L2994–L2996](../../../../src/hyprpilot/daemon.rs.html#2994))
  - *Fields*: `tx: mpsc::UnboundedSender<DaemonCmd>`

### Functions & Methods (with Call Graph)

<a id="fn-src-daemon-rs-wireconversation-from-69"></a>

#### `WireConversation::from` — `private` ([L69–L79](../../../../src/hyprpilot/daemon.rs.html#69))

```rust,ignore
fn from(c: ConversationSummary) -> Self
```

- **What it does**: Executes `from` on `WireConversation`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-wire_messages_from_db-83"></a>

#### `wire_messages_from_db` — `pub` ([L83–L98](../../../../src/hyprpilot/daemon.rs.html#83))

```rust,ignore
pub fn wire_messages_from_db(msgs: Vec<ChatMessage>) -> Vec<WireMessage>
```

- **What it does**: Converts stored messages into wire messages, decoding per-response stats.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-573), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2763)

<a id="fn-src-daemon-rs-daemoncmd-mutates_config-267"></a>

#### `DaemonCmd::mutates_config` — `private` ([L267–L291](../../../../src/hyprpilot/daemon.rs.html#267))

```rust,ignore
fn mutates_config(&self) -> bool
```

- **What it does**: Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128), [`[test] config_mutating_commands_are_flagged`](#fn-src-daemon-rs-config_mutating_commands_are_flagged-3407)

<a id="fn-src-daemon-rs-daemoncore-update_tool_trace-380"></a>

#### `DaemonCore::update_tool_trace` — `private` ([L380–L393](../../../../src/hyprpilot/daemon.rs.html#380))

```rust,ignore
fn update_tool_trace(&mut self, conversation_id: i64, node: crate::agent::ToolTraceNode)
```

- **What it does**: Executes `update tool trace` on `DaemonCore`; calls `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-628)
- **Called by**: [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-3486)

<a id="fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-396"></a>

#### `DaemonCore::refresh_configs_from_disk` — `private` ([L396–L406](../../../../src/hyprpilot/daemon.rs.html#396))

```rust,ignore
fn refresh_configs_from_disk(&mut self)
```

- **What it does**: Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-495), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-448)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1071), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1839)

<a id="fn-src-daemon-rs-daemoncore-save_app_config-408"></a>

#### `DaemonCore::save_app_config` — `private` ([L408–L412](../../../../src/hyprpilot/daemon.rs.html#408))

```rust,ignore
fn save_app_config(&self)
```

- **What it does**: Persists configuration/state for `save app config` on `DaemonCore`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-558)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1071), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128)

<a id="fn-src-daemon-rs-daemoncore-save_tui_config-414"></a>

#### `DaemonCore::save_tui_config` — `private` ([L414–L418](../../../../src/hyprpilot/daemon.rs.html#414))

```rust,ignore
fn save_tui_config(&self)
```

- **What it does**: Persists configuration/state for `save tui config` on `DaemonCore`; calls `TuiConfig::save`.
- **Calls**: [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-484)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128)

<a id="fn-src-daemon-rs-daemoncore-new-420"></a>

#### `DaemonCore::new` — `private` ([L420–L452](../../../../src/hyprpilot/daemon.rs.html#420))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`; calls `AppConfig::ensure_telemetry_install_id`, `AppConfig::save`.
- **Calls**: [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-578), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-558)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-3428), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3460), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-3486), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-3623), [`[test] daemon_executes_native_openai_tool_call_end_to_end`](#fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-3815), [`[test] daemon_runs_more_than_eight_tool_steps_without_stopping`](#fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4006)

<a id="fn-src-daemon-rs-daemoncore-record_telemetry-454"></a>

#### `DaemonCore::record_telemetry` — `private` ([L454–L458](../../../../src/hyprpilot/daemon.rs.html#454))

```rust,ignore
fn record_telemetry(&self, event: &str, props: BTreeMap<String, String>)
```

- **What it does**: Executes `record telemetry` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092)

<a id="fn-src-daemon-rs-daemoncore-telemetry_flush_target-460"></a>

#### `DaemonCore::telemetry_flush_target` — `private` ([L460–L486](../../../../src/hyprpilot/daemon.rs.html#460))

```rust,ignore
fn telemetry_flush_target( &self, ) -> Option<( Arc<crate::telemetry::TelemetryClient>, String, String, &'static str, )>
```

- **What it does**: Executes `telemetry flush target` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092)

<a id="fn-src-daemon-rs-daemoncore-global_state-488"></a>

#### `DaemonCore::global_state` — `private` ([L488–L571](../../../../src/hyprpilot/daemon.rs.html#488))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-277)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-632), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-573"></a>

#### `DaemonCore::conversation_view` — `private` ([L573–L626](../../../../src/hyprpilot/daemon.rs.html#573))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `wire_messages_from_db`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`wire_messages_from_db`](#fn-src-daemon-rs-wire_messages_from_db-83)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-3486)

<a id="fn-src-daemon-rs-daemoncore-broadcast-628"></a>

#### `DaemonCore::broadcast` — `private` ([L628–L630](../../../../src/hyprpilot/daemon.rs.html#628))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::update_tool_trace`](#fn-src-daemon-rs-daemoncore-update_tool_trace-380), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-632), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-764), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1839), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-632"></a>

#### `DaemonCore::broadcast_global` — `private` ([L632–L635](../../../../src/hyprpilot/daemon.rs.html#632))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-488), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-628)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1071), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1839), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2809)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-637"></a>

#### `DaemonCore::send_to_client` — `private` ([L637–L647](../../../../src/hyprpilot/daemon.rs.html#637))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-3486)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-649"></a>

#### `DaemonCore::set_client_view` — `private` ([L649–L659](../../../../src/hyprpilot/daemon.rs.html#649))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3460), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-3486)

<a id="fn-src-daemon-rs-daemoncore-restore_client_view-661"></a>

#### `DaemonCore::restore_client_view` — `private` ([L661–L673](../../../../src/hyprpilot/daemon.rs.html#661))

```rust,ignore
fn restore_client_view(&mut self, client_id: u64, kind: ClientKind) -> Option<i64>
```

- **What it does**: Executes `restore client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3460)

<a id="fn-src-daemon-rs-lockfileguard-drop-682"></a>

#### `LockFileGuard::drop` — `private` ([L682–L687](../../../../src/hyprpilot/daemon.rs.html#682))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-690"></a>

#### `pid_is_alive` — `private` ([L690–L716](../../../../src/hyprpilot/daemon.rs.html#690))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-718)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-718"></a>

#### `try_acquire_pid_lock` — `private` ([L718–L750](../../../../src/hyprpilot/daemon.rs.html#718))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-690)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3032)

<a id="fn-src-daemon-rs-ensure_private_dir-752"></a>

#### `ensure_private_dir` — `private` ([L752–L756](../../../../src/hyprpilot/daemon.rs.html#752))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3032)

<a id="fn-src-daemon-rs-quit_allowed-759"></a>

#### `quit_allowed` — `private` ([L759–L762](../../../../src/hyprpilot/daemon.rs.html#759))

```rust,ignore
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool
```

- **What it does**: Whether an unforced `DaemonCmd::QuitDaemon` from `requester` may stop the daemon.
- **Calls**: [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-3015)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-3428)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-764"></a>

#### `trigger_daemon_shutdown` — `private` ([L764–L786](../../../../src/hyprpilot/daemon.rs.html#764))

```rust,ignore
fn trigger_daemon_shutdown(core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path)
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-628), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788)

<a id="fn-src-daemon-rs-run_daemon-788"></a>

#### `run_daemon` — `pub` ([L788–L1048](../../../../src/hyprpilot/daemon.rs.html#788))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `AppConfig::active_provider`, `DaemonCore::record_telemetry`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-454), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-396), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-632), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-460), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-362), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-752), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-718), [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-3015), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-548), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-474), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-420), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1050), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-764), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-759), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-1050"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L1050–L1069](../../../../src/hyprpilot/daemon.rs.html#1050))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `AuthMode::requires_token`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1071)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-1071"></a>

#### `spawn_daemon_fetch` — `private` ([L1071–L1126](../../../../src/hyprpilot/daemon.rs.html#1071))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::save_app_config`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-632), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-396), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-408), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1050), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128)

<a id="fn-src-daemon-rs-handle_daemon_cmd-1128"></a>

#### `handle_daemon_cmd` — `private` ([L1128–L1645](../../../../src/hyprpilot/daemon.rs.html#1128))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCmd::mutates_config`, `DaemonCore::global_state`, `DaemonCore::restore_client_view`, `DaemonCore::conversation_view`.
- **Calls**: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-267), [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-488), [`DaemonCore::restore_client_view`](#fn-src-daemon-rs-daemoncore-restore_client_view-661), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-573), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-637), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-649), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::branch_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-branch_conversation-356), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-632), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-380), [`HistoryDb::list_conversations_paged`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations_paged-284), [`HistoryDb::rename_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-rename_conversation-198), [`HistoryDb::set_conversation_pinned`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-set_conversation_pinned-210), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-408), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-396), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566), [`DaemonCore::save_tui_config`](#fn-src-daemon-rs-daemoncore-save_tui_config-414), [`TuiConfig::current_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-current_layout-410), [`TuiConfig::apply_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-apply_layout-418), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-454), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1839), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1050), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1071), [`TuiConfig::normalize_layout_name`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-401), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788)

<a id="fn-src-daemon-rs-resolve_prompt_provider-1647"></a>

#### `resolve_prompt_provider` — `private` ([L1647–L1680](../../../../src/hyprpilot/daemon.rs.html#1647))

```rust,ignore
fn resolve_prompt_provider( config: &AppConfig, ) -> Result<crate::storage::config::ProviderProfile, String>
```

- **What it does**: Executes `resolve prompt provider`; calls `ProviderProfile::is_loopback_endpoint`, `ProviderProfile::is_configured`, `AppConfig::active_provider`.
- **Calls**: [`ProviderProfile::is_loopback_endpoint`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1839), [`[test] agent_routing_uses_only_configured_loopback_providers`](#fn-src-daemon-rs-agent_routing_uses_only_configured_loopback_providers-3375)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-1682"></a>

#### `start_prompt_in_daemon` — `private` ([L1682–L1837](../../../../src/hyprpilot/daemon.rs.html#1682))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`, `DaemonCore::record_telemetry`, `HistoryDb::get_conversation`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-396), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-632), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-454), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-218), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-649), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-573), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-637), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-628), [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1647), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-620), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2978), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-3623)

<a id="fn-src-daemon-rs-regenerate_in_daemon-1839"></a>

#### `regenerate_in_daemon` — `private` ([L1839–L1931](../../../../src/hyprpilot/daemon.rs.html#1839))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-396), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-632), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-628), [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1647), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2978), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1128)

<a id="fn-src-daemon-rs-tooltagstreamfilter-find_ci-1948"></a>

#### `ToolTagStreamFilter::find_ci` — `private` ([L1948–L1961](../../../../src/hyprpilot/daemon.rs.html#1948))

```rust,ignore
fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize>
```

- **What it does**: Executes `find ci` on `ToolTagStreamFilter`; calls `nb_or_empty`.
- **Calls**: [`nb_or_empty`](#fn-src-daemon-rs-nb_or_empty-2079)
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-pending_open_prefix_len-1963"></a>

#### `ToolTagStreamFilter::pending_open_prefix_len` — `private` ([L1963–L1991](../../../../src/hyprpilot/daemon.rs.html#1963))

```rust,ignore
fn pending_open_prefix_len(buf: &str) -> Option<usize>
```

- **What it does**: Executes `pending open prefix len` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-push-1993"></a>

#### `ToolTagStreamFilter::push` — `private` ([L1993–L2067](../../../../src/hyprpilot/daemon.rs.html#1993))

```rust,ignore
fn push(&mut self, chunk: &str) -> String
```

- **What it does**: Executes `push` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-finish-2069"></a>

#### `ToolTagStreamFilter::finish` — `private` ([L2069–L2076](../../../../src/hyprpilot/daemon.rs.html#2069))

```rust,ignore
fn finish(&mut self) -> String
```

- **What it does**: Executes `finish` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092), [`[test] tool_tag_stream_filter_strips_split_chunks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-3597), [`[test] tool_tag_stream_filter_strips_fenced_blocks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-3610), [`render_markdown_lines_cached_with_options`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached_with_options-24)

<a id="fn-src-daemon-rs-nb_or_empty-2079"></a>

#### `nb_or_empty` — `private` ([L2079–L2081](../../../../src/hyprpilot/daemon.rs.html#2079))

```rust,ignore
fn nb_or_empty(b: &[u8]) -> &[u8]
```

- **What it does**: Executes `nb or empty`.
- **Calls**: *none (leaf)*
- **Called by**: [`ToolTagStreamFilter::find_ci`](#fn-src-daemon-rs-tooltagstreamfilter-find_ci-1948)

<a id="fn-src-daemon-rs-default_search_limit-2083"></a>

#### `default_search_limit` — `private` ([L2083–L2085](../../../../src/hyprpilot/daemon.rs.html#2083))

```rust,ignore
fn default_search_limit() -> usize
```

- **What it does**: Executes `default search limit`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true_flag-2087"></a>

#### `default_true_flag` — `private` ([L2087–L2089](../../../../src/hyprpilot/daemon.rs.html#2087))

```rust,ignore
fn default_true_flag() -> bool
```

- **What it does**: Executes `default true flag`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-spawn_stream_task-2092"></a>

#### `spawn_stream_task` — `private` ([L2092–L2758](../../../../src/hyprpilot/daemon.rs.html#2092))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `DaemonCore::broadcast_global`, `ToolTagStreamFilter::finish`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-628), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-632), [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2069), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-454), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-266), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-460), [`stream_chat_with_tools`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat_with_tools-151), [`publish_tool_trace`](#fn-src-daemon-rs-publish_tool_trace-2799), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-2760), [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-2780), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2809), [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1839), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-3623), [`[test] daemon_executes_native_openai_tool_call_end_to_end`](#fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-3815), [`[test] daemon_runs_more_than_eight_tool_steps_without_stopping`](#fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4006)

<a id="fn-src-daemon-rs-resolve_conv_title-2760"></a>

#### `resolve_conv_title` — `private` ([L2760–L2771](../../../../src/hyprpilot/daemon.rs.html#2760))

```rust,ignore
fn resolve_conv_title(core: &DaemonCore, conv_id: i64) -> String
```

- **What it does**: Executes `resolve conv title`; calls `HistoryDb::get_conversation`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2809)

<a id="fn-src-daemon-rs-wait_for_agent_prompt-2780"></a>

#### `wait_for_agent_prompt` — `private` ([L2780–L2795](../../../../src/hyprpilot/daemon.rs.html#2780))

```rust,ignore
async fn wait_for_agent_prompt<T>( abort_rx: &mut oneshot::Receiver<()>, response_rx: oneshot::Receiver<T>, timeout: Duration, ) -> AgentPromptWait<T>
```

- **What it does**: Executes `wait for agent prompt`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2809), [`[test] agent_prompt_wait_times_out_without_a_response`](#fn-src-daemon-rs-agent_prompt_wait_times_out_without_a_response-3315), [`[test] agent_prompt_wait_returns_a_response`](#fn-src-daemon-rs-agent_prompt_wait_returns_a_response-3326)

<a id="fn-src-daemon-rs-publish_tool_trace-2799"></a>

#### `publish_tool_trace` — `private` ([L2799–L2807](../../../../src/hyprpilot/daemon.rs.html#2799))

```rust,ignore
fn publish_tool_trace( core: &Arc<Mutex<DaemonCore>>, conversation_id: i64, node: &crate::agent::ToolTraceNode, )
```

- **What it does**: Runs a single agent tool call, transparently pausing for an interactive SSH password prompt (up to 3 attempts) if a remote host rejects passwordless (`BatchMode=yes`) authentication.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2809)

<a id="fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2809"></a>

#### `run_agent_tool_with_ssh_prompt` — `private` ([L2809–L2973](../../../../src/hyprpilot/daemon.rs.html#2809))

```rust,ignore
async fn run_agent_tool_with_ssh_prompt( st: &Arc<Mutex<DaemonCore>>, conv_id: i64, call: &crate::agent::ToolCall, summary: &str, trace_node: &mut crate::agent::ToolTraceNode, abort_rx: &mut oneshot::Receiver<()>, stopped_early: &mut bool, ) -> (&'static str, String, String)
```

- **What it does**: Executes `run agent tool with ssh prompt`; calls `DaemonCore::broadcast_global`, `publish_tool_trace`, `resolve_conv_title`, `wait_for_agent_prompt`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-632), [`publish_tool_trace`](#fn-src-daemon-rs-publish_tool_trace-2799), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-2760), [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-2780)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092)

<a id="fn-src-daemon-rs-history_for_model-2978"></a>

#### `history_for_model` — `private` ([L2978–L2991](../../../../src/hyprpilot/daemon.rs.html#2978))

```rust,ignore
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage>
```

- **What it does**: Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]` placeholders and empty turns, then merges consecutive same-role turns (left behind by failed or stopped requests) so every provider receives a strictly alternating conversation.
- **Calls**: [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1839), [`[test] history_for_model_drops_placeholders_and_alternates_roles`](#fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-3350)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-2999"></a>

#### `DaemonHandle::from_sender` — `pub` ([L2999–L3001](../../../../src/hyprpilot/daemon.rs.html#2999))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-10195)

<a id="fn-src-daemon-rs-daemonhandle-send-3003"></a>

#### `DaemonHandle::send` — `pub` ([L3003–L3005](../../../../src/hyprpilot/daemon.rs.html#3003))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true-3008"></a>

#### `default_true` — `private` ([L3008–L3010](../../../../src/hyprpilot/daemon.rs.html#3008))

```rust,ignore
fn default_true() -> bool
```

- **What it does**: Executes `default true`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-daemon_binary_replaced-3015"></a>

#### `daemon_binary_replaced` — `private` ([L3015–L3030](../../../../src/hyprpilot/daemon.rs.html#3015))

```rust,ignore
fn daemon_binary_replaced() -> bool
```

- **What it does**: True when the running daemon's executable was replaced or removed on disk since startup (an upgrade), so a newer client may restart it even while it is busy. The first call records the binary's identity.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-759), [`run_daemon`](#fn-src-daemon-rs-run_daemon-788)

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-3032"></a>

#### `connect_or_spawn_daemon` — `pub` ([L3032–L3119](../../../../src/hyprpilot/daemon.rs.html#3032))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-362), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-752), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-3142), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-718), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-3242)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1283), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-894), [`TuiClient::poll_connection`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1251)

<a id="fn-src-daemon-rs-read_line_unbuffered-3122"></a>

#### `read_line_unbuffered` — `private` ([L3122–L3140](../../../../src/hyprpilot/daemon.rs.html#3122))

```rust,ignore
fn read_line_unbuffered(stream: &mut LocalStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `LocalStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-3142), [`stop_running_daemon_for_upgrade`](#fn-src-daemon-rs-stop_running_daemon_for_upgrade-3186)

<a id="fn-src-daemon-rs-try_connect_matching_build-3142"></a>

#### `try_connect_matching_build` — `private` ([L3142–L3182](../../../../src/hyprpilot/daemon.rs.html#3142))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<LocalStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-3122)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3032)

<a id="fn-src-daemon-rs-stop_running_daemon_for_upgrade-3186"></a>

#### `stop_running_daemon_for_upgrade` — `pub` ([L3186–L3206](../../../../src/hyprpilot/daemon.rs.html#3186))

```rust,ignore
pub fn stop_running_daemon_for_upgrade()
```

- **What it does**: Asks a running `hyprpilotd` instance to checkpoint and shut down so a newly updated daemon binary can launch cleanly on next connect or restart. Best-effort and never blocks long.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-362), [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-3122)
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-143), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-9918)

<a id="fn-src-daemon-rs-open_daemon_log-3208"></a>

#### `open_daemon_log` — `private` ([L3208–L3235](../../../../src/hyprpilot/daemon.rs.html#3208))

```rust,ignore
fn open_daemon_log(dir: &Path) -> Result<fs::File>
```

- **What it does**: Opens modal/resource for `open daemon log`.
- **Calls**: *none (leaf)*
- **Called by**: [`daemon_log_stderr`](#fn-src-daemon-rs-daemon_log_stderr-3237), [`[test] daemon_log_is_private_and_rotates_above_the_size_limit`](#fn-src-daemon-rs-daemon_log_is_private_and_rotates_above_the_size_limit-3276)

<a id="fn-src-daemon-rs-daemon_log_stderr-3237"></a>

#### `daemon_log_stderr` — `private` ([L3237–L3240](../../../../src/hyprpilot/daemon.rs.html#3237))

```rust,ignore
fn daemon_log_stderr() -> Result<Stdio>
```

- **What it does**: Executes `daemon log stderr`; calls `open_daemon_log`, `state_dir`.
- **Calls**: [`open_daemon_log`](#fn-src-daemon-rs-open_daemon_log-3208), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-346)
- **Called by**: [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-3242)

<a id="fn-src-daemon-rs-spawn_daemon_process-3242"></a>

#### `spawn_daemon_process` — `private` ([L3242–L3268](../../../../src/hyprpilot/daemon.rs.html#3242))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`; calls `daemon_log_stderr`.
- **Calls**: [`daemon_log_stderr`](#fn-src-daemon-rs-daemon_log_stderr-3237)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3032)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-daemon_log_is_private_and_rotates_above_the_size_limit-3276"></a>
- **`daemon_log_is_private_and_rotates_above_the_size_limit`** ([L3276–L3312](../../../../src/hyprpilot/daemon.rs.html#3276)) — Automated test verifying: daemon log is private and rotates above the size limit. Exercises: [`open_daemon_log`](#fn-src-daemon-rs-open_daemon_log-3208)
<a id="fn-src-daemon-rs-agent_prompt_wait_times_out_without_a_response-3315"></a>
- **`agent_prompt_wait_times_out_without_a_response`** ([L3315–L3323](../../../../src/hyprpilot/daemon.rs.html#3315)) — Automated test verifying: agent prompt wait times out without a response. Exercises: [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-2780)
<a id="fn-src-daemon-rs-agent_prompt_wait_returns_a_response-3326"></a>
- **`agent_prompt_wait_returns_a_response`** ([L3326–L3335](../../../../src/hyprpilot/daemon.rs.html#3326)) — Automated test verifying: agent prompt wait returns a response. Exercises: [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-2780)
<a id="fn-src-daemon-rs-row-3337"></a>
- **`row`** ([L3337–L3347](../../../../src/hyprpilot/daemon.rs.html#3337)) — Automated test verifying: row. Exercises: *self-contained*
<a id="fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-3350"></a>
- **`history_for_model_drops_placeholders_and_alternates_roles`** ([L3350–L3372](../../../../src/hyprpilot/daemon.rs.html#3350)) — Automated test verifying: history for model drops placeholders and alternates roles. Exercises: [`history_for_model`](#fn-src-daemon-rs-history_for_model-2978)
<a id="fn-src-daemon-rs-agent_routing_uses_only_configured_loopback_providers-3375"></a>
- **`agent_routing_uses_only_configured_loopback_providers`** ([L3375–L3404](../../../../src/hyprpilot/daemon.rs.html#3375)) — Automated test verifying: agent routing uses only configured loopback providers. Exercises: [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1647)
<a id="fn-src-daemon-rs-config_mutating_commands_are_flagged-3407"></a>
- **`config_mutating_commands_are_flagged`** ([L3407–L3412](../../../../src/hyprpilot/daemon.rs.html#3407)) — Automated test verifying: config mutating commands are flagged. Exercises: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-267)
<a id="fn-src-daemon-rs-hello_without_replaceable_field_defaults_to_replaceable-3415"></a>
- **`hello_without_replaceable_field_defaults_to_replaceable`** ([L3415–L3425](../../../../src/hyprpilot/daemon.rs.html#3415)) — Automated test verifying: hello without replaceable field defaults to replaceable. Exercises: *self-contained*
<a id="fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-3428"></a>
- **`unforced_quit_from_a_stale_client_spares_a_shared_daemon`** ([L3428–L3457](../../../../src/hyprpilot/daemon.rs.html#3428)) — Automated test verifying: unforced quit from a stale client spares a shared daemon. Exercises: [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-420), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-759)
<a id="fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3460"></a>
- **`tui_relaunch_restores_last_selected_conversation`** ([L3460–L3483](../../../../src/hyprpilot/daemon.rs.html#3460)) — Automated test verifying: tui relaunch restores last selected conversation. Exercises: [`DaemonCore::restore_client_view`](#fn-src-daemon-rs-daemoncore-restore_client_view-661), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-649), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-420)
<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-3486"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L3486–L3594](../../../../src/hyprpilot/daemon.rs.html#3486)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-649), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-573), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-637), [`DaemonCore::update_tool_trace`](#fn-src-daemon-rs-daemoncore-update_tool_trace-380), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-420)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-3597"></a>
- **`tool_tag_stream_filter_strips_split_chunks`** ([L3597–L3607](../../../../src/hyprpilot/daemon.rs.html#3597)) — Automated test verifying: tool tag stream filter strips split chunks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2069)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-3610"></a>
- **`tool_tag_stream_filter_strips_fenced_blocks`** ([L3610–L3620](../../../../src/hyprpilot/daemon.rs.html#3610)) — Automated test verifying: tool tag stream filter strips fenced blocks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2069)
<a id="fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-3623"></a>
- **`empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`** ([L3623–L3812](../../../../src/hyprpilot/daemon.rs.html#3623)) — Automated test verifying: empty turn and malformed tool call surface error instead of silent drop. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-420), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1682), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092)
<a id="fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-3815"></a>
- **`daemon_executes_native_openai_tool_call_end_to_end`** ([L3815–L4003](../../../../src/hyprpilot/daemon.rs.html#3815)) — Automated test verifying: daemon executes native openai tool call end to end. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-420), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092)
<a id="fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4006"></a>
- **`daemon_runs_more_than_eight_tool_steps_without_stopping`** ([L4006–L4186](../../../../src/hyprpilot/daemon.rs.html#4006)) — Automated test verifying: daemon runs more than eight tool steps without stopping. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-420), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2092)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (26 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L26](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-788)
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

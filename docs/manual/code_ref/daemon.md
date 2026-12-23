# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 6025 | 19 | 61 | 30 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (6025 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

> Shared multi-chat session daemon (`hyprpilotd`) and client connector. Owns `HistoryDb`, `AppConfig`, `TuiConfig`, per-client viewports, and concurrent per-conversation Tokio streaming tasks. See `crate::manual::daemon_and_ipc` for wire schemas and sequence diagrams.

### Data Structures, Enums & Constants

- **`const BUILD_ID`** (`pub`, [L30–L30](../../../../src/hyprpilot/daemon.rs.html#30))
- **`const TELEMETRY_FLUSH_INTERVAL_SECS`** (`pub`, [L33–L33](../../../../src/hyprpilot/daemon.rs.html#33))
  - *Purpose*: How often `hyprpilotd` ships queued anonymous telemetry (in addition to the flush after each reply).
- **`const AGENT_PROMPT_TIMEOUT_SECS`** (`private`, [L34–L34](../../../../src/hyprpilot/daemon.rs.html#34))
- **`enum ClientKind`** (`pub`, [L38–L41](../../../../src/hyprpilot/daemon.rs.html#38))
  - *Variants*: `Gui`, `Tui`
- **`struct WireMessage`** (`pub`, [L44–L51](../../../../src/hyprpilot/daemon.rs.html#44))
  - *Fields*: `role: String`, `content: String`, `model: Option<String>`, `stats: Option<ResponseStats>`
- **`struct WireConversation`** (`pub`, [L54–L65](../../../../src/hyprpilot/daemon.rs.html#54))
  - *Fields*: `id: i64`, `title: String`, `model: String`, `updated_at: String`, `pinned: bool`, `is_branch: bool`
- **`struct ActiveStreamSummary`** (`pub`, [L100–L104](../../../../src/hyprpilot/daemon.rs.html#100))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`
- **`struct GlobalState`** (`pub`, [L107–L148](../../../../src/hyprpilot/daemon.rs.html#107))
  - *Fields*: `active_provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `web_search_enabled: bool`, `auto_failover: bool`, `failover_provider_order: Vec<String>`, `smart_context: bool`, `workspace_context: bool`, `adaptive_profile: bool`, `user_profile_summary: String`, `user_profile_notes: String`, `use_os_keyring: bool`, `mcp_servers_count: usize`, `mcp_tools_count: usize`, `pending_agent_prompt: Option<crate::agent::AgentPromptRequest>`, `providers: Vec<(String, String, String)>`, `models: Vec<String>`, `tui_config: TuiConfig`, `history: Vec<WireConversation>`
- **`struct ConversationView`** (`pub`, [L151–L160](../../../../src/hyprpilot/daemon.rs.html#151))
  - *Fields*: `conversation_id: Option<i64>`, `title: String`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_model: Option<String>`, `streaming_reply: String`, `tool_trace: Vec<crate::agent::ToolTraceNode>`
- **`enum DaemonCmd`** (`pub`, [L164–L315](../../../../src/hyprpilot/daemon.rs.html#164))
  - *Variants*: `Handshake`, `GetState`, `SelectConversation`, `SendPrompt`, `RegenerateLast`, `StopStream`, `BranchFrom`, `DeleteConversation`, `SearchConversations`, `RenameConversation`, `SetConversationPinned`, `SelectProvider`, `SelectModel`, `FetchModels`, `ToggleLinuxQuick`, `SetLinuxQuick`, `ToggleAgentMode`, `SetAgentMode`, `ToggleWebSearch`, `SetWebSearch`, `ToggleAutoFailover`, `SetAutoFailover`, `SetFailoverOrder`, `SetWorkspaceContext`
- **`enum DaemonEvent`** (`pub`, [L357–L411](../../../../src/hyprpilot/daemon.rs.html#357))
  - *Variants*: `Hello`, `GlobalSnapshot`, `ConversationSync`, `StreamStarted`, `StreamDelta`, `StreamProviderSwitched`, `ToolTraceUpdated`, `StreamFinished`, `ProfileUpdated`, `SearchResults`, `Shutdown`, `Disconnected`
- **`struct ActiveStream`** (`private`, [L413–L421](../../../../src/hyprpilot/daemon.rs.html#413))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`, `accumulated_reply: String`, `tool_trace: Vec<crate::agent::ToolTraceNode>`, `is_regenerate: bool`, `abort_tx: Option<oneshot::Sender<()>>`
- **`struct ClientSlot`** (`private`, [L423–L428](../../../../src/hyprpilot/daemon.rs.html#423))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`, `kind: Option<ClientKind>`
- **`struct DaemonCore`** (`private`, [L430–L455](../../../../src/hyprpilot/daemon.rs.html#430))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`, `next_agent_prompt_id: u64`, `last_tui_conversation_id: Option<i64>`, `pending_agent_prompts: Vec<(`, `crate: :agent::AgentPromptRequest`, `oneshot: :Sender<(bool, Option<String>)>`, `persist_config: bool`, `last_client_kind: Option<ClientKind>`, `telemetry: Arc<crate::telemetry::TelemetryClient>`, `user_profile: Option<crate::profile::UserProfile>`, `last_stream_finished_at: Option<std::time::Instant>`, `profile_refresh_in_flight: bool`, `provider_cooldowns: HashMap<String, std::time::Instant>`, `conversation_cwds: HashMap<i64, String>`, `mcp_tools: Vec<crate::mcp::McpToolInfo>`, `mcp_refresh_in_flight: bool`
- **`struct LockFileGuard`** (`private`, [L796–L799](../../../../src/hyprpilot/daemon.rs.html#796))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`enum FilterTagState`** (`private`, [L2487–L2492](../../../../src/hyprpilot/daemon.rs.html#2487))
  - *Variants*: `Outside`, `XmlToolTag`, `FencedToolTag`
- **`struct ToolTagStreamFilter`** (`private`, [L2495–L2498](../../../../src/hyprpilot/daemon.rs.html#2495))
  - *Fields*: `state: FilterTagState`, `buf: String`
- **`enum AgentPromptWait`** (`private`, [L3703–L3708](../../../../src/hyprpilot/daemon.rs.html#3703))
  - *Variants*: `Response`, `ResponderDropped`, `TimedOut`, `Aborted`
- **`struct DaemonHandle`** (`pub`, [L3997–L3999](../../../../src/hyprpilot/daemon.rs.html#3997))
  - *Fields*: `tx: mpsc::UnboundedSender<DaemonCmd>`

### Functions & Methods (with Call Graph)

<a id="fn-src-daemon-rs-wireconversation-from-68"></a>

#### `WireConversation::from` — `private` ([L68–L78](../../../../src/hyprpilot/daemon.rs.html#68))

```rust,ignore
fn from(c: ConversationSummary) -> Self
```

- **What it does**: Executes `from` on `WireConversation`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-wire_messages_from_db-82"></a>

#### `wire_messages_from_db` — `pub` ([L82–L97](../../../../src/hyprpilot/daemon.rs.html#82))

```rust,ignore
pub fn wire_messages_from_db(msgs: Vec<ChatMessage>) -> Vec<WireMessage>
```

- **What it does**: Converts stored messages into wire messages, decoding per-response stats.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-693), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2820)

<a id="fn-src-daemon-rs-daemoncmd-mutates_config-319"></a>

#### `DaemonCmd::mutates_config` — `private` ([L319–L352](../../../../src/hyprpilot/daemon.rs.html#319))

```rust,ignore
fn mutates_config(&self) -> bool
```

- **What it does**: Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310), [`[test] config_mutating_commands_are_flagged`](#fn-src-daemon-rs-config_mutating_commands_are_flagged-4392)

<a id="fn-src-daemon-rs-daemoncore-record_provider_cooldown-458"></a>

#### `DaemonCore::record_provider_cooldown` — `private` ([L458–L464](../../../../src/hyprpilot/daemon.rs.html#458))

```rust,ignore
fn record_provider_cooldown(&mut self, provider_id: &str, retry_after_secs: Option<u64>)
```

- **What it does**: Executes `record provider cooldown` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)

<a id="fn-src-daemon-rs-daemoncore-active_cooldown_ids-466"></a>

#### `DaemonCore::active_cooldown_ids` — `private` ([L466–L470](../../../../src/hyprpilot/daemon.rs.html#466))

```rust,ignore
fn active_cooldown_ids(&mut self) -> std::collections::HashSet<String>
```

- **What it does**: Executes `active cooldown ids` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)

<a id="fn-src-daemon-rs-daemoncore-update_tool_trace-471"></a>

#### `DaemonCore::update_tool_trace` — `private` ([L471–L484](../../../../src/hyprpilot/daemon.rs.html#471))

```rust,ignore
fn update_tool_trace(&mut self, conversation_id: i64, node: crate::agent::ToolTraceNode)
```

- **What it does**: Executes `update tool trace` on `DaemonCore`; calls `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-748)
- **Called by**: [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4471)

<a id="fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-487"></a>

#### `DaemonCore::refresh_configs_from_disk` — `private` ([L487–L498](../../../../src/hyprpilot/daemon.rs.html#487))

```rust,ignore
fn refresh_configs_from_disk(&mut self)
```

- **What it does**: Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-531), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-484)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1253), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2388), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)

<a id="fn-src-daemon-rs-daemoncore-save_app_config-500"></a>

#### `DaemonCore::save_app_config` — `private` ([L500–L504](../../../../src/hyprpilot/daemon.rs.html#500))

```rust,ignore
fn save_app_config(&self)
```

- **What it does**: Persists configuration/state for `save app config` on `DaemonCore`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-662)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1253), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310)

<a id="fn-src-daemon-rs-daemoncore-save_tui_config-506"></a>

#### `DaemonCore::save_tui_config` — `private` ([L506–L510](../../../../src/hyprpilot/daemon.rs.html#506))

```rust,ignore
fn save_tui_config(&self)
```

- **What it does**: Persists configuration/state for `save tui config` on `DaemonCore`; calls `TuiConfig::save`.
- **Calls**: [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-520)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310)

<a id="fn-src-daemon-rs-daemoncore-new-512"></a>

#### `DaemonCore::new` — `private` ([L512–L555](../../../../src/hyprpilot/daemon.rs.html#512))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`; calls `AppConfig::ensure_telemetry_install_id`, `AppConfig::save`.
- **Calls**: [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-687), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-662)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-4413), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-4445), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4471), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4608), [`[test] daemon_executes_native_openai_tool_call_end_to_end`](#fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-4800), [`[test] daemon_runs_more_than_eight_tool_steps_without_stopping`](#fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4991), [`[test] run_failover_test_stream`](#fn-src-daemon-rs-run_failover_test_stream-5278), [`[test] refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt`](#fn-src-daemon-rs-refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt-5559), [`[test] daemon_select_conversation_stays_responsive_during_active_stream_and_prompt`](#fn-src-daemon-rs-daemon_select_conversation_stays_responsive_during_active_stream_and_prompt-5626), [`[test] daemon_cmds_update_failover_order_workspace_context_and_profile_notes`](#fn-src-daemon-rs-daemon_cmds_update_failover_order_workspace_context_and_profile_notes-5743), [`[test] daemon_discovers_and_executes_mcp_tool_end_to_end`](#fn-src-daemon-rs-daemon_discovers_and_executes_mcp_tool_end_to_end-5795)

<a id="fn-src-daemon-rs-daemoncore-record_telemetry-557"></a>

#### `DaemonCore::record_telemetry` — `private` ([L557–L561](../../../../src/hyprpilot/daemon.rs.html#557))

```rust,ignore
fn record_telemetry(&self, event: &str, props: BTreeMap<String, String>)
```

- **What it does**: Executes `record telemetry` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)

<a id="fn-src-daemon-rs-daemoncore-telemetry_flush_target-563"></a>

#### `DaemonCore::telemetry_flush_target` — `private` ([L563–L589](../../../../src/hyprpilot/daemon.rs.html#563))

```rust,ignore
fn telemetry_flush_target( &self, ) -> Option<( Arc<crate::telemetry::TelemetryClient>, String, String, &'static str, )>
```

- **What it does**: Executes `telemetry flush target` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)

<a id="fn-src-daemon-rs-daemoncore-global_state-591"></a>

#### `DaemonCore::global_state` — `private` ([L591–L691](../../../../src/hyprpilot/daemon.rs.html#591))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-675), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-277)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-752), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310), [`[test] daemon_cmds_update_failover_order_workspace_context_and_profile_notes`](#fn-src-daemon-rs-daemon_cmds_update_failover_order_workspace_context_and_profile_notes-5743)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-693"></a>

#### `DaemonCore::conversation_view` — `private` ([L693–L746](../../../../src/hyprpilot/daemon.rs.html#693))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `wire_messages_from_db`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`wire_messages_from_db`](#fn-src-daemon-rs-wire_messages_from_db-82)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4471)

<a id="fn-src-daemon-rs-daemoncore-broadcast-748"></a>

#### `DaemonCore::broadcast` — `private` ([L748–L750](../../../../src/hyprpilot/daemon.rs.html#748))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::update_tool_trace`](#fn-src-daemon-rs-daemoncore-update_tool_trace-471), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-752), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-884), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-2095), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2388), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-752"></a>

#### `DaemonCore::broadcast_global` — `private` ([L752–L755](../../../../src/hyprpilot/daemon.rs.html#752))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-591), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-748)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1253), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310), [`spawn_mcp_discovery`](#fn-src-daemon-rs-spawn_mcp_discovery-2053), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-2095), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2388), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3775)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-757"></a>

#### `DaemonCore::send_to_client` — `private` ([L757–L767](../../../../src/hyprpilot/daemon.rs.html#757))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4471)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-769"></a>

#### `DaemonCore::set_client_view` — `private` ([L769–L779](../../../../src/hyprpilot/daemon.rs.html#769))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-4445), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4471)

<a id="fn-src-daemon-rs-daemoncore-restore_client_view-781"></a>

#### `DaemonCore::restore_client_view` — `private` ([L781–L793](../../../../src/hyprpilot/daemon.rs.html#781))

```rust,ignore
fn restore_client_view(&mut self, client_id: u64, kind: ClientKind) -> Option<i64>
```

- **What it does**: Executes `restore client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-4445)

<a id="fn-src-daemon-rs-lockfileguard-drop-802"></a>

#### `LockFileGuard::drop` — `private` ([L802–L807](../../../../src/hyprpilot/daemon.rs.html#802))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-810"></a>

#### `pid_is_alive` — `private` ([L810–L836](../../../../src/hyprpilot/daemon.rs.html#810))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-838)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-838"></a>

#### `try_acquire_pid_lock` — `private` ([L838–L870](../../../../src/hyprpilot/daemon.rs.html#838))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-810)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-4035)

<a id="fn-src-daemon-rs-ensure_private_dir-872"></a>

#### `ensure_private_dir` — `private` ([L872–L876](../../../../src/hyprpilot/daemon.rs.html#872))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-4035)

<a id="fn-src-daemon-rs-quit_allowed-879"></a>

#### `quit_allowed` — `private` ([L879–L882](../../../../src/hyprpilot/daemon.rs.html#879))

```rust,ignore
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool
```

- **What it does**: Whether an unforced `DaemonCmd::QuitDaemon` from `requester` may stop the daemon.
- **Calls**: [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-4018)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-4413)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-884"></a>

#### `trigger_daemon_shutdown` — `private` ([L884–L906](../../../../src/hyprpilot/daemon.rs.html#884))

```rust,ignore
fn trigger_daemon_shutdown(core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path)
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-748), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908)

<a id="fn-src-daemon-rs-run_daemon-908"></a>

#### `run_daemon` — `pub` ([L908–L1230](../../../../src/hyprpilot/daemon.rs.html#908))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `AppConfig::active_provider`, `DaemonCore::record_telemetry`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-675), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-557), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-487), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-752), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-563), [`daemon_log_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_log_dir-364), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-398), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-872), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-838), [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-4018), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-652), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-510), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1232), [`spawn_mcp_discovery`](#fn-src-daemon-rs-spawn_mcp_discovery-2053), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-2095), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-884), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-879), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-1232"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L1232–L1251](../../../../src/hyprpilot/daemon.rs.html#1232))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `AuthMode::requires_token`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-675), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1253)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-1253"></a>

#### `spawn_daemon_fetch` — `private` ([L1253–L1308](../../../../src/hyprpilot/daemon.rs.html#1253))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::save_app_config`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-752), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-487), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-500), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1232), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310)

<a id="fn-src-daemon-rs-handle_daemon_cmd-1310"></a>

#### `handle_daemon_cmd` — `private` ([L1310–L2029](../../../../src/hyprpilot/daemon.rs.html#1310))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCmd::mutates_config`, `DaemonCore::global_state`, `DaemonCore::restore_client_view`, `DaemonCore::conversation_view`.
- **Calls**: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-319), [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-591), [`DaemonCore::restore_client_view`](#fn-src-daemon-rs-daemoncore-restore_client_view-781), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-693), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-757), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-769), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::branch_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-branch_conversation-381), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-752), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-405), [`HistoryDb::list_conversations_paged`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations_paged-284), [`HistoryDb::rename_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-rename_conversation-198), [`HistoryDb::set_conversation_pinned`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-set_conversation_pinned-210), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-500), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-487), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-675), [`DaemonCore::save_tui_config`](#fn-src-daemon-rs-daemoncore-save_tui_config-506), [`TuiConfig::current_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-current_layout-446), [`TuiConfig::apply_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-apply_layout-454), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-557), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2388), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1232), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1253), [`spawn_mcp_discovery`](#fn-src-daemon-rs-spawn_mcp_discovery-2053), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-2095), [`TuiConfig::normalize_layout_name`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-437), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`[test] refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt`](#fn-src-daemon-rs-refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt-5559), [`[test] daemon_select_conversation_stays_responsive_during_active_stream_and_prompt`](#fn-src-daemon-rs-daemon_select_conversation_stays_responsive_during_active_stream_and_prompt-5626), [`[test] daemon_cmds_update_failover_order_workspace_context_and_profile_notes`](#fn-src-daemon-rs-daemon_cmds_update_failover_order_workspace_context_and_profile_notes-5743), [`[test] daemon_discovers_and_executes_mcp_tool_end_to_end`](#fn-src-daemon-rs-daemon_discovers_and_executes_mcp_tool_end_to_end-5795)

<a id="fn-src-daemon-rs-resolve_profile_llm_provider-2031"></a>

#### `resolve_profile_llm_provider` — `private` ([L2031–L2051](../../../../src/hyprpilot/daemon.rs.html#2031))

```rust,ignore
fn resolve_profile_llm_provider( config: &AppConfig, ) -> Option<crate::storage::config::ProviderProfile>
```

- **What it does**: Executes `resolve profile llm provider`; calls `ProviderProfile::is_loopback_endpoint`, `ProviderProfile::is_configured`, `AppConfig::active_provider`.
- **Calls**: [`ProviderProfile::is_loopback_endpoint`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-675)
- **Called by**: [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-2095)

<a id="fn-src-daemon-rs-spawn_mcp_discovery-2053"></a>

#### `spawn_mcp_discovery` — `private` ([L2053–L2093](../../../../src/hyprpilot/daemon.rs.html#2053))

```rust,ignore
fn spawn_mcp_discovery( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Spawns background async/OS task for `spawn mcp discovery`; calls `DaemonCore::broadcast_global`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-752)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310)

<a id="fn-src-daemon-rs-spawn_user_profile_refresh-2095"></a>

#### `spawn_user_profile_refresh` — `private` ([L2095–L2183](../../../../src/hyprpilot/daemon.rs.html#2095))

```rust,ignore
fn spawn_user_profile_refresh( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, force_now: bool, )
```

- **What it does**: Spawns background async/OS task for `spawn user profile refresh`; calls `HistoryDb::count_user_messages_since`, `HistoryDb::recent_user_messages`, `DaemonCore::broadcast_global`, `DaemonCore::broadcast`.
- **Calls**: [`HistoryDb::count_user_messages_since`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-count_user_messages_since-369), [`HistoryDb::recent_user_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-recent_user_messages-354), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-752), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-748), [`resolve_profile_llm_provider`](#fn-src-daemon-rs-resolve_profile_llm_provider-2031)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310)

<a id="fn-src-daemon-rs-resolve_prompt_provider-2185"></a>

#### `resolve_prompt_provider` — `private` ([L2185–L2218](../../../../src/hyprpilot/daemon.rs.html#2185))

```rust,ignore
fn resolve_prompt_provider( config: &AppConfig, ) -> Result<crate::storage::config::ProviderProfile, String>
```

- **What it does**: Executes `resolve prompt provider`; calls `ProviderProfile::is_loopback_endpoint`, `ProviderProfile::is_configured`, `AppConfig::active_provider`.
- **Calls**: [`ProviderProfile::is_loopback_endpoint`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-675)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2388), [`[test] agent_routing_uses_only_configured_loopback_providers`](#fn-src-daemon-rs-agent_routing_uses_only_configured_loopback_providers-4360)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-2220"></a>

#### `start_prompt_in_daemon` — `private` ([L2220–L2386](../../../../src/hyprpilot/daemon.rs.html#2220))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, cwd: Option<String>, )
```

- **What it does**: Executes `start prompt in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`, `DaemonCore::record_telemetry`, `HistoryDb::get_conversation`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-487), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-752), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-557), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-218), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-769), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-693), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-757), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-748), [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-2185), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-645), [`history_for_model`](#fn-src-daemon-rs-history_for_model-3981), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4608)

<a id="fn-src-daemon-rs-regenerate_in_daemon-2388"></a>

#### `regenerate_in_daemon` — `private` ([L2388–L2484](../../../../src/hyprpilot/daemon.rs.html#2388))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-487), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-752), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-748), [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-2185), [`history_for_model`](#fn-src-daemon-rs-history_for_model-3981), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310)

<a id="fn-src-daemon-rs-tooltagstreamfilter-find_ci-2501"></a>

#### `ToolTagStreamFilter::find_ci` — `private` ([L2501–L2514](../../../../src/hyprpilot/daemon.rs.html#2501))

```rust,ignore
fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize>
```

- **What it does**: Executes `find ci` on `ToolTagStreamFilter`; calls `nb_or_empty`.
- **Calls**: [`nb_or_empty`](#fn-src-daemon-rs-nb_or_empty-2632)
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-pending_open_prefix_len-2516"></a>

#### `ToolTagStreamFilter::pending_open_prefix_len` — `private` ([L2516–L2544](../../../../src/hyprpilot/daemon.rs.html#2516))

```rust,ignore
fn pending_open_prefix_len(buf: &str) -> Option<usize>
```

- **What it does**: Executes `pending open prefix len` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-push-2546"></a>

#### `ToolTagStreamFilter::push` — `private` ([L2546–L2620](../../../../src/hyprpilot/daemon.rs.html#2546))

```rust,ignore
fn push(&mut self, chunk: &str) -> String
```

- **What it does**: Executes `push` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-finish-2622"></a>

#### `ToolTagStreamFilter::finish` — `private` ([L2622–L2629](../../../../src/hyprpilot/daemon.rs.html#2622))

```rust,ignore
fn finish(&mut self) -> String
```

- **What it does**: Executes `finish` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712), [`[test] tool_tag_stream_filter_strips_split_chunks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-4582), [`[test] tool_tag_stream_filter_strips_fenced_blocks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-4595), [`render_markdown_lines_cached_with_options`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached_with_options-24)

<a id="fn-src-daemon-rs-nb_or_empty-2632"></a>

#### `nb_or_empty` — `private` ([L2632–L2634](../../../../src/hyprpilot/daemon.rs.html#2632))

```rust,ignore
fn nb_or_empty(b: &[u8]) -> &[u8]
```

- **What it does**: Executes `nb or empty`.
- **Calls**: *none (leaf)*
- **Called by**: [`ToolTagStreamFilter::find_ci`](#fn-src-daemon-rs-tooltagstreamfilter-find_ci-2501)

<a id="fn-src-daemon-rs-default_search_limit-2636"></a>

#### `default_search_limit` — `private` ([L2636–L2638](../../../../src/hyprpilot/daemon.rs.html#2636))

```rust,ignore
fn default_search_limit() -> usize
```

- **What it does**: Executes `default search limit`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true_flag-2640"></a>

#### `default_true_flag` — `private` ([L2640–L2642](../../../../src/hyprpilot/daemon.rs.html#2640))

```rust,ignore
fn default_true_flag() -> bool
```

- **What it does**: Executes `default true flag`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-build_failover_candidates-2644"></a>

#### `build_failover_candidates` — `private` ([L2644–L2709](../../../../src/hyprpilot/daemon.rs.html#2644))

```rust,ignore
fn build_failover_candidates( config: &AppConfig, current_provider_id: &str, tried_provider_ids: &std::collections::HashSet<String>, cooled_down_ids: &std::collections::HashSet<String>, local_only: bool, ) -> Vec<crate::storage::config::ProviderProfile>
```

- **What it does**: Constructs and wires `build failover candidates`; calls `ProviderProfile::is_configured`, `ProviderProfile::is_loopback_endpoint`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`ProviderProfile::is_loopback_endpoint`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712), [`[test] failover_candidates_honor_priority_order_and_cooldowns`](#fn-src-daemon-rs-failover_candidates_honor_priority_order_and_cooldowns-5697)

<a id="fn-src-daemon-rs-spawn_stream_task-2712"></a>

#### `spawn_stream_task` — `private` ([L2712–L3688](../../../../src/hyprpilot/daemon.rs.html#2712))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `DaemonCore::broadcast_global`, `ToolTagStreamFilter::finish`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-748), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-752), [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2622), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-557), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-487), [`DaemonCore::record_provider_cooldown`](#fn-src-daemon-rs-daemoncore-record_provider_cooldown-458), [`DaemonCore::active_cooldown_ids`](#fn-src-daemon-rs-daemoncore-active_cooldown_ids-466), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-218), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-266), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-563), [`stream_chat_with_tools`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat_with_tools-152), [`is_output_token_cutoff`](../ai_and_preview/index.html#fn-src-ai-mod-rs-is_output_token_cutoff-335), [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29), [`compact_history_for_context_limit`](../ai_and_preview/index.html#fn-src-ai-mod-rs-compact_history_for_context_limit-371), [`extract_retry_after_secs`](../ai_and_preview/index.html#fn-src-ai-mod-rs-extract_retry_after_secs-343), [`build_failover_candidates`](#fn-src-daemon-rs-build_failover_candidates-2644), [`publish_tool_trace`](#fn-src-daemon-rs-publish_tool_trace-3729), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-3690), [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3710), [`run_mcp_tool_with_abort`](#fn-src-daemon-rs-run_mcp_tool_with_abort-3739), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3775)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2388), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4608), [`[test] daemon_executes_native_openai_tool_call_end_to_end`](#fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-4800), [`[test] daemon_runs_more_than_eight_tool_steps_without_stopping`](#fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4991), [`[test] run_failover_test_stream`](#fn-src-daemon-rs-run_failover_test_stream-5278), [`[test] daemon_discovers_and_executes_mcp_tool_end_to_end`](#fn-src-daemon-rs-daemon_discovers_and_executes_mcp_tool_end_to_end-5795)

<a id="fn-src-daemon-rs-resolve_conv_title-3690"></a>

#### `resolve_conv_title` — `private` ([L3690–L3701](../../../../src/hyprpilot/daemon.rs.html#3690))

```rust,ignore
fn resolve_conv_title(core: &DaemonCore, conv_id: i64) -> String
```

- **What it does**: Executes `resolve conv title`; calls `HistoryDb::get_conversation`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3775)

<a id="fn-src-daemon-rs-wait_for_agent_prompt-3710"></a>

#### `wait_for_agent_prompt` — `private` ([L3710–L3725](../../../../src/hyprpilot/daemon.rs.html#3710))

```rust,ignore
async fn wait_for_agent_prompt<T>( abort_rx: &mut oneshot::Receiver<()>, response_rx: oneshot::Receiver<T>, timeout: Duration, ) -> AgentPromptWait<T>
```

- **What it does**: Executes `wait for agent prompt`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3775), [`[test] agent_prompt_wait_times_out_without_a_response`](#fn-src-daemon-rs-agent_prompt_wait_times_out_without_a_response-4300), [`[test] agent_prompt_wait_returns_a_response`](#fn-src-daemon-rs-agent_prompt_wait_returns_a_response-4311)

<a id="fn-src-daemon-rs-publish_tool_trace-3729"></a>

#### `publish_tool_trace` — `private` ([L3729–L3737](../../../../src/hyprpilot/daemon.rs.html#3729))

```rust,ignore
fn publish_tool_trace( core: &Arc<Mutex<DaemonCore>>, conversation_id: i64, node: &crate::agent::ToolTraceNode, )
```

- **What it does**: Runs a single agent tool call, transparently pausing for an interactive SSH password prompt (up to 3 attempts) if a remote host rejects passwordless (`BatchMode=yes`) authentication.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3775)

<a id="fn-src-daemon-rs-run_mcp_tool_with_abort-3739"></a>

#### `run_mcp_tool_with_abort` — `private` ([L3739–L3773](../../../../src/hyprpilot/daemon.rs.html#3739))

```rust,ignore
async fn run_mcp_tool_with_abort( http: &reqwest::Client, server: &crate::mcp::McpServerConfig, tool_name: &str, call: &crate::agent::ToolCall, abort_rx: &mut oneshot::Receiver<()>, stopped_early: &mut bool, ) -> (&'static str, String, String)
```

- **What it does**: Executes `run mcp tool with abort`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)

<a id="fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3775"></a>

#### `run_agent_tool_with_ssh_prompt` — `private` ([L3775–L3976](../../../../src/hyprpilot/daemon.rs.html#3775))

```rust,ignore
async fn run_agent_tool_with_ssh_prompt( st: &Arc<Mutex<DaemonCore>>, conv_id: i64, call: &crate::agent::ToolCall, summary: &str, trace_node: &mut crate::agent::ToolTraceNode, abort_rx: &mut oneshot::Receiver<()>, stopped_early: &mut bool, ) -> (&'static str, String, String)
```

- **What it does**: Executes `run agent tool with ssh prompt`; calls `DaemonCore::broadcast_global`, `publish_tool_trace`, `resolve_conv_title`, `wait_for_agent_prompt`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-752), [`publish_tool_trace`](#fn-src-daemon-rs-publish_tool_trace-3729), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-3690), [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3710)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)

<a id="fn-src-daemon-rs-history_for_model-3981"></a>

#### `history_for_model` — `private` ([L3981–L3994](../../../../src/hyprpilot/daemon.rs.html#3981))

```rust,ignore
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage>
```

- **What it does**: Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]` placeholders and empty turns, then merges consecutive same-role turns (left behind by failed or stopped requests) so every provider receives a strictly alternating conversation.
- **Calls**: [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2388), [`[test] history_for_model_drops_placeholders_and_alternates_roles`](#fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-4335)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-4002"></a>

#### `DaemonHandle::from_sender` — `pub` ([L4002–L4004](../../../../src/hyprpilot/daemon.rs.html#4002))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-10492)

<a id="fn-src-daemon-rs-daemonhandle-send-4006"></a>

#### `DaemonHandle::send` — `pub` ([L4006–L4008](../../../../src/hyprpilot/daemon.rs.html#4006))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true-4011"></a>

#### `default_true` — `private` ([L4011–L4013](../../../../src/hyprpilot/daemon.rs.html#4011))

```rust,ignore
fn default_true() -> bool
```

- **What it does**: Executes `default true`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-daemon_binary_replaced-4018"></a>

#### `daemon_binary_replaced` — `private` ([L4018–L4033](../../../../src/hyprpilot/daemon.rs.html#4018))

```rust,ignore
fn daemon_binary_replaced() -> bool
```

- **What it does**: True when the running daemon's executable was replaced or removed on disk since startup (an upgrade), so a newer client may restart it even while it is busy. The first call records the binary's identity.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-879), [`run_daemon`](#fn-src-daemon-rs-run_daemon-908)

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-4035"></a>

#### `connect_or_spawn_daemon` — `pub` ([L4035–L4122](../../../../src/hyprpilot/daemon.rs.html#4035))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-398), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-872), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-4145), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-838), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-4220)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1312), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-917), [`TuiClient::poll_connection`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1283)

<a id="fn-src-daemon-rs-read_line_unbuffered-4125"></a>

#### `read_line_unbuffered` — `private` ([L4125–L4143](../../../../src/hyprpilot/daemon.rs.html#4125))

```rust,ignore
fn read_line_unbuffered(stream: &mut LocalStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `LocalStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-4145), [`stop_running_daemon_for_upgrade`](#fn-src-daemon-rs-stop_running_daemon_for_upgrade-4189)

<a id="fn-src-daemon-rs-try_connect_matching_build-4145"></a>

#### `try_connect_matching_build` — `private` ([L4145–L4185](../../../../src/hyprpilot/daemon.rs.html#4145))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<LocalStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-4125)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-4035)

<a id="fn-src-daemon-rs-stop_running_daemon_for_upgrade-4189"></a>

#### `stop_running_daemon_for_upgrade` — `pub` ([L4189–L4209](../../../../src/hyprpilot/daemon.rs.html#4189))

```rust,ignore
pub fn stop_running_daemon_for_upgrade()
```

- **What it does**: Asks a running `hyprpilotd` instance to checkpoint and shut down so a newly updated daemon binary can launch cleanly on next connect or restart. Best-effort and never blocks long.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-398), [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-4125)
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-143), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-10215)

<a id="fn-src-daemon-rs-open_daemon_log-4211"></a>

#### `open_daemon_log` — `private` ([L4211–L4213](../../../../src/hyprpilot/daemon.rs.html#4211))

```rust,ignore
fn open_daemon_log(dir: &Path) -> Result<fs::File>
```

- **What it does**: Opens modal/resource for `open daemon log`.
- **Calls**: *none (leaf)*
- **Called by**: [`daemon_log_stderr`](#fn-src-daemon-rs-daemon_log_stderr-4215), [`[test] daemon_log_is_private_and_rotates_above_the_size_limit`](#fn-src-daemon-rs-daemon_log_is_private_and_rotates_above_the_size_limit-4254)

<a id="fn-src-daemon-rs-daemon_log_stderr-4215"></a>

#### `daemon_log_stderr` — `private` ([L4215–L4218](../../../../src/hyprpilot/daemon.rs.html#4215))

```rust,ignore
fn daemon_log_stderr() -> Result<Stdio>
```

- **What it does**: Executes `daemon log stderr`; calls `open_daemon_log`, `daemon_log_dir`.
- **Calls**: [`open_daemon_log`](#fn-src-daemon-rs-open_daemon_log-4211), [`daemon_log_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_log_dir-364)
- **Called by**: [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-4220)

<a id="fn-src-daemon-rs-spawn_daemon_process-4220"></a>

#### `spawn_daemon_process` — `private` ([L4220–L4246](../../../../src/hyprpilot/daemon.rs.html#4220))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`; calls `daemon_log_stderr`.
- **Calls**: [`daemon_log_stderr`](#fn-src-daemon-rs-daemon_log_stderr-4215)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-4035)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-daemon_log_is_private_and_rotates_above_the_size_limit-4254"></a>
- **`daemon_log_is_private_and_rotates_above_the_size_limit`** ([L4254–L4297](../../../../src/hyprpilot/daemon.rs.html#4254)) — Automated test verifying: daemon log is private and rotates above the size limit. Exercises: [`open_daemon_log`](#fn-src-daemon-rs-open_daemon_log-4211)
<a id="fn-src-daemon-rs-agent_prompt_wait_times_out_without_a_response-4300"></a>
- **`agent_prompt_wait_times_out_without_a_response`** ([L4300–L4308](../../../../src/hyprpilot/daemon.rs.html#4300)) — Automated test verifying: agent prompt wait times out without a response. Exercises: [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3710)
<a id="fn-src-daemon-rs-agent_prompt_wait_returns_a_response-4311"></a>
- **`agent_prompt_wait_returns_a_response`** ([L4311–L4320](../../../../src/hyprpilot/daemon.rs.html#4311)) — Automated test verifying: agent prompt wait returns a response. Exercises: [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3710)
<a id="fn-src-daemon-rs-row-4322"></a>
- **`row`** ([L4322–L4332](../../../../src/hyprpilot/daemon.rs.html#4322)) — Automated test verifying: row. Exercises: *self-contained*
<a id="fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-4335"></a>
- **`history_for_model_drops_placeholders_and_alternates_roles`** ([L4335–L4357](../../../../src/hyprpilot/daemon.rs.html#4335)) — Automated test verifying: history for model drops placeholders and alternates roles. Exercises: [`history_for_model`](#fn-src-daemon-rs-history_for_model-3981)
<a id="fn-src-daemon-rs-agent_routing_uses_only_configured_loopback_providers-4360"></a>
- **`agent_routing_uses_only_configured_loopback_providers`** ([L4360–L4389](../../../../src/hyprpilot/daemon.rs.html#4360)) — Automated test verifying: agent routing uses only configured loopback providers. Exercises: [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-2185)
<a id="fn-src-daemon-rs-config_mutating_commands_are_flagged-4392"></a>
- **`config_mutating_commands_are_flagged`** ([L4392–L4397](../../../../src/hyprpilot/daemon.rs.html#4392)) — Automated test verifying: config mutating commands are flagged. Exercises: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-319)
<a id="fn-src-daemon-rs-hello_without_replaceable_field_defaults_to_replaceable-4400"></a>
- **`hello_without_replaceable_field_defaults_to_replaceable`** ([L4400–L4410](../../../../src/hyprpilot/daemon.rs.html#4400)) — Automated test verifying: hello without replaceable field defaults to replaceable. Exercises: *self-contained*
<a id="fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-4413"></a>
- **`unforced_quit_from_a_stale_client_spares_a_shared_daemon`** ([L4413–L4442](../../../../src/hyprpilot/daemon.rs.html#4413)) — Automated test verifying: unforced quit from a stale client spares a shared daemon. Exercises: [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-879)
<a id="fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-4445"></a>
- **`tui_relaunch_restores_last_selected_conversation`** ([L4445–L4468](../../../../src/hyprpilot/daemon.rs.html#4445)) — Automated test verifying: tui relaunch restores last selected conversation. Exercises: [`DaemonCore::restore_client_view`](#fn-src-daemon-rs-daemoncore-restore_client_view-781), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-769), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512)
<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4471"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L4471–L4579](../../../../src/hyprpilot/daemon.rs.html#4471)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-769), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-693), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-757), [`DaemonCore::update_tool_trace`](#fn-src-daemon-rs-daemoncore-update_tool_trace-471), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-4582"></a>
- **`tool_tag_stream_filter_strips_split_chunks`** ([L4582–L4592](../../../../src/hyprpilot/daemon.rs.html#4582)) — Automated test verifying: tool tag stream filter strips split chunks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2622)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-4595"></a>
- **`tool_tag_stream_filter_strips_fenced_blocks`** ([L4595–L4605](../../../../src/hyprpilot/daemon.rs.html#4595)) — Automated test verifying: tool tag stream filter strips fenced blocks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2622)
<a id="fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4608"></a>
- **`empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`** ([L4608–L4797](../../../../src/hyprpilot/daemon.rs.html#4608)) — Automated test verifying: empty turn and malformed tool call surface error instead of silent drop. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-2220), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)
<a id="fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-4800"></a>
- **`daemon_executes_native_openai_tool_call_end_to_end`** ([L4800–L4988](../../../../src/hyprpilot/daemon.rs.html#4800)) — Automated test verifying: daemon executes native openai tool call end to end. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)
<a id="fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4991"></a>
- **`daemon_runs_more_than_eight_tool_steps_without_stopping`** ([L4991–L5171](../../../../src/hyprpilot/daemon.rs.html#4991)) — Automated test verifying: daemon runs more than eight tool steps without stopping. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)
<a id="fn-src-daemon-rs-read_full_http_request-5173"></a>
- **`read_full_http_request`** ([L5173–L5202](../../../../src/hyprpilot/daemon.rs.html#5173)) — Automated test verifying: read full http request. Exercises: *self-contained*
<a id="fn-src-daemon-rs-spawn_mock_provider-5204"></a>
- **`spawn_mock_provider`** ([L5204–L5255](../../../../src/hyprpilot/daemon.rs.html#5204)) — Automated test verifying: spawn mock provider. Exercises: *self-contained*
<a id="fn-src-daemon-rs-make_test_provider-5257"></a>
- **`make_test_provider`** ([L5257–L5276](../../../../src/hyprpilot/daemon.rs.html#5257)) — Automated test verifying: make test provider. Exercises: *self-contained*
<a id="fn-src-daemon-rs-run_failover_test_stream-5278"></a>
- **`run_failover_test_stream`** ([L5278–L5360](../../../../src/hyprpilot/daemon.rs.html#5278)) — Automated test verifying: run failover test stream. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)
<a id="fn-src-daemon-rs-auto_failover_retries_same_model_and_succeeds_without_switching-5363"></a>
- **`auto_failover_retries_same_model_and_succeeds_without_switching`** ([L5363–L5409](../../../../src/hyprpilot/daemon.rs.html#5363)) — Automated test verifying: auto failover retries same model and succeeds without switching. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_retries_same_model_then_switches_provider_mid_task-5412"></a>
- **`auto_failover_retries_same_model_then_switches_provider_mid_task`** ([L5412–L5460](../../../../src/hyprpilot/daemon.rs.html#5412)) — Automated test verifying: auto failover retries same model then switches provider mid task. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_respects_local_only_agent_routing-5463"></a>
- **`auto_failover_respects_local_only_agent_routing`** ([L5463–L5495](../../../../src/hyprpilot/daemon.rs.html#5463)) — Automated test verifying: auto failover respects local only agent routing. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_disabled_does_not_retry_or_switch-5498"></a>
- **`auto_failover_disabled_does_not_retry_or_switch`** ([L5498–L5523](../../../../src/hyprpilot/daemon.rs.html#5498)) — Automated test verifying: auto failover disabled does not retry or switch. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_handles_output_token_cutoff-5526"></a>
- **`auto_failover_handles_output_token_cutoff`** ([L5526–L5556](../../../../src/hyprpilot/daemon.rs.html#5526)) — Automated test verifying: auto failover handles output token cutoff. Exercises: *self-contained*
<a id="fn-src-daemon-rs-refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt-5559"></a>
- **`refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt`** ([L5559–L5623](../../../../src/hyprpilot/daemon.rs.html#5559)) — Automated test verifying: refresh user profile builds profile emits notice and injects into next prompt. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310)
<a id="fn-src-daemon-rs-daemon_select_conversation_stays_responsive_during_active_stream_and_prompt-5626"></a>
- **`daemon_select_conversation_stays_responsive_during_active_stream_and_prompt`** ([L5626–L5694](../../../../src/hyprpilot/daemon.rs.html#5626)) — Automated test verifying: daemon select conversation stays responsive during active stream and prompt. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310)
<a id="fn-src-daemon-rs-failover_candidates_honor_priority_order_and_cooldowns-5697"></a>
- **`failover_candidates_honor_priority_order_and_cooldowns`** ([L5697–L5740](../../../../src/hyprpilot/daemon.rs.html#5697)) — Automated test verifying: failover candidates honor priority order and cooldowns. Exercises: [`build_failover_candidates`](#fn-src-daemon-rs-build_failover_candidates-2644)
<a id="fn-src-daemon-rs-daemon_cmds_update_failover_order_workspace_context_and_profile_notes-5743"></a>
- **`daemon_cmds_update_failover_order_workspace_context_and_profile_notes`** ([L5743–L5792](../../../../src/hyprpilot/daemon.rs.html#5743)) — Automated test verifying: daemon cmds update failover order workspace context and profile notes. Exercises: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-591), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310)
<a id="fn-src-daemon-rs-daemon_discovers_and_executes_mcp_tool_end_to_end-5795"></a>
- **`daemon_discovers_and_executes_mcp_tool_end_to_end`** ([L5795–L6024](../../../../src/hyprpilot/daemon.rs.html#5795)) — Automated test verifying: daemon discovers and executes mcp tool end to end. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-512), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1310), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2712)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (26 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L26](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-908)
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

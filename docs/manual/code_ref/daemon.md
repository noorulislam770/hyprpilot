# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 5166 | 20 | 57 | 26 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (5166 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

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
- **`struct GlobalState`** (`pub`, [L108–L137](../../../../src/hyprpilot/daemon.rs.html#108))
  - *Fields*: `active_provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `web_search_enabled: bool`, `auto_failover: bool`, `smart_context: bool`, `adaptive_profile: bool`, `user_profile_summary: String`, `pending_agent_prompt: Option<crate::agent::AgentPromptRequest>`, `providers: Vec<(String, String, String)>`, `models: Vec<String>`, `tui_config: TuiConfig`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `status: String`
- **`struct ConversationView`** (`pub`, [L140–L149](../../../../src/hyprpilot/daemon.rs.html#140))
  - *Fields*: `conversation_id: Option<i64>`, `title: String`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_model: Option<String>`, `streaming_reply: String`, `tool_trace: Vec<crate::agent::ToolTraceNode>`
- **`enum DaemonCmd`** (`pub`, [L153–L278](../../../../src/hyprpilot/daemon.rs.html#153))
  - *Variants*: `Handshake`, `GetState`, `SelectConversation`, `SendPrompt`, `RegenerateLast`, `StopStream`, `BranchFrom`, `DeleteConversation`, `SearchConversations`, `RenameConversation`, `SetConversationPinned`, `SelectProvider`, `SelectModel`, `FetchModels`, `ToggleLinuxQuick`, `SetLinuxQuick`, `ToggleAgentMode`, `SetAgentMode`, `ToggleWebSearch`, `SetWebSearch`, `ToggleAutoFailover`, `SetAutoFailover`, `SetAdaptiveProfile`, `RefreshUserProfile`
- **`enum DaemonEvent`** (`pub`, [L314–L368](../../../../src/hyprpilot/daemon.rs.html#314))
  - *Variants*: `Hello`, `GlobalSnapshot`, `ConversationSync`, `StreamStarted`, `StreamDelta`, `StreamProviderSwitched`, `ToolTraceUpdated`, `StreamFinished`, `ProfileUpdated`, `SearchResults`, `Shutdown`, `Disconnected`
- **`struct ActiveStream`** (`private`, [L370–L378](../../../../src/hyprpilot/daemon.rs.html#370))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`, `accumulated_reply: String`, `tool_trace: Vec<crate::agent::ToolTraceNode>`, `is_regenerate: bool`, `abort_tx: Option<oneshot::Sender<()>>`
- **`struct ClientSlot`** (`private`, [L380–L385](../../../../src/hyprpilot/daemon.rs.html#380))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`, `kind: Option<ClientKind>`
- **`struct DaemonCore`** (`private`, [L387–L408](../../../../src/hyprpilot/daemon.rs.html#387))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`, `next_agent_prompt_id: u64`, `last_tui_conversation_id: Option<i64>`, `pending_agent_prompts: Vec<(`, `crate: :agent::AgentPromptRequest`, `oneshot: :Sender<(bool, Option<String>)>`, `persist_config: bool`, `last_client_kind: Option<ClientKind>`, `telemetry: Arc<crate::telemetry::TelemetryClient>`, `user_profile: Option<crate::profile::UserProfile>`, `last_stream_finished_at: Option<std::time::Instant>`, `profile_refresh_in_flight: bool`
- **`struct LockFileGuard`** (`private`, [L722–L725](../../../../src/hyprpilot/daemon.rs.html#722))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`enum FilterTagState`** (`private`, [L2162–L2167](../../../../src/hyprpilot/daemon.rs.html#2162))
  - *Variants*: `Outside`, `XmlToolTag`, `FencedToolTag`
- **`struct ToolTagStreamFilter`** (`private`, [L2170–L2173](../../../../src/hyprpilot/daemon.rs.html#2170))
  - *Fields*: `state: FilterTagState`, `buf: String`
- **`enum AgentPromptWait`** (`private`, [L3300–L3305](../../../../src/hyprpilot/daemon.rs.html#3300))
  - *Variants*: `Response`, `ResponderDropped`, `TimedOut`, `Aborted`
- **`struct DaemonHandle`** (`pub`, [L3521–L3523](../../../../src/hyprpilot/daemon.rs.html#3521))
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
- **Called by**: [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-619), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2820)

<a id="fn-src-daemon-rs-daemoncmd-mutates_config-282"></a>

#### `DaemonCmd::mutates_config` — `private` ([L282–L309](../../../../src/hyprpilot/daemon.rs.html#282))

```rust,ignore
fn mutates_config(&self) -> bool
```

- **What it does**: Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195), [`[test] config_mutating_commands_are_flagged`](#fn-src-daemon-rs-config_mutating_commands_are_flagged-3934)

<a id="fn-src-daemon-rs-daemoncore-update_tool_trace-411"></a>

#### `DaemonCore::update_tool_trace` — `private` ([L411–L424](../../../../src/hyprpilot/daemon.rs.html#411))

```rust,ignore
fn update_tool_trace(&mut self, conversation_id: i64, node: crate::agent::ToolTraceNode)
```

- **What it does**: Executes `update tool trace` on `DaemonCore`; calls `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-674)
- **Called by**: [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4013)

<a id="fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-427"></a>

#### `DaemonCore::refresh_configs_from_disk` — `private` ([L427–L438](../../../../src/hyprpilot/daemon.rs.html#427))

```rust,ignore
fn refresh_configs_from_disk(&mut self)
```

- **What it does**: Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-499), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-452)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1138), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2066), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)

<a id="fn-src-daemon-rs-daemoncore-save_app_config-440"></a>

#### `DaemonCore::save_app_config` — `private` ([L440–L444](../../../../src/hyprpilot/daemon.rs.html#440))

```rust,ignore
fn save_app_config(&self)
```

- **What it does**: Persists configuration/state for `save app config` on `DaemonCore`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-562)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1138), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195)

<a id="fn-src-daemon-rs-daemoncore-save_tui_config-446"></a>

#### `DaemonCore::save_tui_config` — `private` ([L446–L450](../../../../src/hyprpilot/daemon.rs.html#446))

```rust,ignore
fn save_tui_config(&self)
```

- **What it does**: Persists configuration/state for `save tui config` on `DaemonCore`; calls `TuiConfig::save`.
- **Calls**: [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-488)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195)

<a id="fn-src-daemon-rs-daemoncore-new-452"></a>

#### `DaemonCore::new` — `private` ([L452–L491](../../../../src/hyprpilot/daemon.rs.html#452))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`; calls `AppConfig::ensure_telemetry_install_id`, `AppConfig::save`.
- **Calls**: [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-582), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-562)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-3955), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3987), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4013), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4150), [`[test] daemon_executes_native_openai_tool_call_end_to_end`](#fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-4342), [`[test] daemon_runs_more_than_eight_tool_steps_without_stopping`](#fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4533), [`[test] run_failover_test_stream`](#fn-src-daemon-rs-run_failover_test_stream-4820), [`[test] refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt`](#fn-src-daemon-rs-refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt-5101)

<a id="fn-src-daemon-rs-daemoncore-record_telemetry-493"></a>

#### `DaemonCore::record_telemetry` — `private` ([L493–L497](../../../../src/hyprpilot/daemon.rs.html#493))

```rust,ignore
fn record_telemetry(&self, event: &str, props: BTreeMap<String, String>)
```

- **What it does**: Executes `record telemetry` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)

<a id="fn-src-daemon-rs-daemoncore-telemetry_flush_target-499"></a>

#### `DaemonCore::telemetry_flush_target` — `private` ([L499–L525](../../../../src/hyprpilot/daemon.rs.html#499))

```rust,ignore
fn telemetry_flush_target( &self, ) -> Option<( Arc<crate::telemetry::TelemetryClient>, String, String, &'static str, )>
```

- **What it does**: Executes `telemetry flush target` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)

<a id="fn-src-daemon-rs-daemoncore-global_state-527"></a>

#### `DaemonCore::global_state` — `private` ([L527–L617](../../../../src/hyprpilot/daemon.rs.html#527))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-570), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-277)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-678), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-619"></a>

#### `DaemonCore::conversation_view` — `private` ([L619–L672](../../../../src/hyprpilot/daemon.rs.html#619))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `wire_messages_from_db`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`wire_messages_from_db`](#fn-src-daemon-rs-wire_messages_from_db-83)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4013)

<a id="fn-src-daemon-rs-daemoncore-broadcast-674"></a>

#### `DaemonCore::broadcast` — `private` ([L674–L676](../../../../src/hyprpilot/daemon.rs.html#674))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::update_tool_trace`](#fn-src-daemon-rs-daemoncore-update_tool_trace-411), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-678), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-810), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-1783), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2066), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-678"></a>

#### `DaemonCore::broadcast_global` — `private` ([L678–L681](../../../../src/hyprpilot/daemon.rs.html#678))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-527), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-674)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1138), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-1783), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2066), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3336)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-683"></a>

#### `DaemonCore::send_to_client` — `private` ([L683–L693](../../../../src/hyprpilot/daemon.rs.html#683))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4013)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-695"></a>

#### `DaemonCore::set_client_view` — `private` ([L695–L705](../../../../src/hyprpilot/daemon.rs.html#695))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3987), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4013)

<a id="fn-src-daemon-rs-daemoncore-restore_client_view-707"></a>

#### `DaemonCore::restore_client_view` — `private` ([L707–L719](../../../../src/hyprpilot/daemon.rs.html#707))

```rust,ignore
fn restore_client_view(&mut self, client_id: u64, kind: ClientKind) -> Option<i64>
```

- **What it does**: Executes `restore client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3987)

<a id="fn-src-daemon-rs-lockfileguard-drop-728"></a>

#### `LockFileGuard::drop` — `private` ([L728–L733](../../../../src/hyprpilot/daemon.rs.html#728))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-736"></a>

#### `pid_is_alive` — `private` ([L736–L762](../../../../src/hyprpilot/daemon.rs.html#736))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-764)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-764"></a>

#### `try_acquire_pid_lock` — `private` ([L764–L796](../../../../src/hyprpilot/daemon.rs.html#764))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-736)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3559)

<a id="fn-src-daemon-rs-ensure_private_dir-798"></a>

#### `ensure_private_dir` — `private` ([L798–L802](../../../../src/hyprpilot/daemon.rs.html#798))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3559)

<a id="fn-src-daemon-rs-quit_allowed-805"></a>

#### `quit_allowed` — `private` ([L805–L808](../../../../src/hyprpilot/daemon.rs.html#805))

```rust,ignore
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool
```

- **What it does**: Whether an unforced `DaemonCmd::QuitDaemon` from `requester` may stop the daemon.
- **Calls**: [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-3542)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-3955)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-810"></a>

#### `trigger_daemon_shutdown` — `private` ([L810–L832](../../../../src/hyprpilot/daemon.rs.html#810))

```rust,ignore
fn trigger_daemon_shutdown(core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path)
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-674), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834)

<a id="fn-src-daemon-rs-run_daemon-834"></a>

#### `run_daemon` — `pub` ([L834–L1115](../../../../src/hyprpilot/daemon.rs.html#834))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `AppConfig::active_provider`, `DaemonCore::record_telemetry`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-570), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-493), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-427), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-678), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-499), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-366), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-798), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-764), [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-3542), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-552), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-478), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-452), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1117), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-1783), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-810), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-805), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-1117"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L1117–L1136](../../../../src/hyprpilot/daemon.rs.html#1117))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `AuthMode::requires_token`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-570), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1138)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-1138"></a>

#### `spawn_daemon_fetch` — `private` ([L1138–L1193](../../../../src/hyprpilot/daemon.rs.html#1138))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::save_app_config`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-678), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-427), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-440), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1117), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195)

<a id="fn-src-daemon-rs-handle_daemon_cmd-1195"></a>

#### `handle_daemon_cmd` — `private` ([L1195–L1759](../../../../src/hyprpilot/daemon.rs.html#1195))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCmd::mutates_config`, `DaemonCore::global_state`, `DaemonCore::restore_client_view`, `DaemonCore::conversation_view`.
- **Calls**: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-282), [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-527), [`DaemonCore::restore_client_view`](#fn-src-daemon-rs-daemoncore-restore_client_view-707), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-619), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-683), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-695), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::branch_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-branch_conversation-381), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-678), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-405), [`HistoryDb::list_conversations_paged`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations_paged-284), [`HistoryDb::rename_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-rename_conversation-198), [`HistoryDb::set_conversation_pinned`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-set_conversation_pinned-210), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-440), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-427), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-570), [`DaemonCore::save_tui_config`](#fn-src-daemon-rs-daemoncore-save_tui_config-446), [`TuiConfig::current_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-current_layout-414), [`TuiConfig::apply_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-apply_layout-422), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-493), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2066), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1117), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1138), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-1783), [`TuiConfig::normalize_layout_name`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-405), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834), [`[test] refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt`](#fn-src-daemon-rs-refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt-5101)

<a id="fn-src-daemon-rs-resolve_profile_llm_provider-1761"></a>

#### `resolve_profile_llm_provider` — `private` ([L1761–L1781](../../../../src/hyprpilot/daemon.rs.html#1761))

```rust,ignore
fn resolve_profile_llm_provider( config: &AppConfig, ) -> Option<crate::storage::config::ProviderProfile>
```

- **What it does**: Executes `resolve profile llm provider`; calls `ProviderProfile::is_loopback_endpoint`, `ProviderProfile::is_configured`, `AppConfig::active_provider`.
- **Calls**: [`ProviderProfile::is_loopback_endpoint`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-570)
- **Called by**: [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-1783)

<a id="fn-src-daemon-rs-spawn_user_profile_refresh-1783"></a>

#### `spawn_user_profile_refresh` — `private` ([L1783–L1871](../../../../src/hyprpilot/daemon.rs.html#1783))

```rust,ignore
fn spawn_user_profile_refresh( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, force_now: bool, )
```

- **What it does**: Spawns background async/OS task for `spawn user profile refresh`; calls `HistoryDb::count_user_messages_since`, `HistoryDb::recent_user_messages`, `DaemonCore::broadcast_global`, `DaemonCore::broadcast`.
- **Calls**: [`HistoryDb::count_user_messages_since`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-count_user_messages_since-369), [`HistoryDb::recent_user_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-recent_user_messages-354), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-678), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-674), [`resolve_profile_llm_provider`](#fn-src-daemon-rs-resolve_profile_llm_provider-1761)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195)

<a id="fn-src-daemon-rs-resolve_prompt_provider-1873"></a>

#### `resolve_prompt_provider` — `private` ([L1873–L1906](../../../../src/hyprpilot/daemon.rs.html#1873))

```rust,ignore
fn resolve_prompt_provider( config: &AppConfig, ) -> Result<crate::storage::config::ProviderProfile, String>
```

- **What it does**: Executes `resolve prompt provider`; calls `ProviderProfile::is_loopback_endpoint`, `ProviderProfile::is_configured`, `AppConfig::active_provider`.
- **Calls**: [`ProviderProfile::is_loopback_endpoint`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-570)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2066), [`[test] agent_routing_uses_only_configured_loopback_providers`](#fn-src-daemon-rs-agent_routing_uses_only_configured_loopback_providers-3902)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-1908"></a>

#### `start_prompt_in_daemon` — `private` ([L1908–L2064](../../../../src/hyprpilot/daemon.rs.html#1908))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`, `DaemonCore::record_telemetry`, `HistoryDb::get_conversation`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-427), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-678), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-493), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-218), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-695), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-619), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-683), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-674), [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1873), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-645), [`history_for_model`](#fn-src-daemon-rs-history_for_model-3505), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4150)

<a id="fn-src-daemon-rs-regenerate_in_daemon-2066"></a>

#### `regenerate_in_daemon` — `private` ([L2066–L2159](../../../../src/hyprpilot/daemon.rs.html#2066))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-427), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-678), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-674), [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1873), [`history_for_model`](#fn-src-daemon-rs-history_for_model-3505), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195)

<a id="fn-src-daemon-rs-tooltagstreamfilter-find_ci-2176"></a>

#### `ToolTagStreamFilter::find_ci` — `private` ([L2176–L2189](../../../../src/hyprpilot/daemon.rs.html#2176))

```rust,ignore
fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize>
```

- **What it does**: Executes `find ci` on `ToolTagStreamFilter`; calls `nb_or_empty`.
- **Calls**: [`nb_or_empty`](#fn-src-daemon-rs-nb_or_empty-2307)
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-pending_open_prefix_len-2191"></a>

#### `ToolTagStreamFilter::pending_open_prefix_len` — `private` ([L2191–L2219](../../../../src/hyprpilot/daemon.rs.html#2191))

```rust,ignore
fn pending_open_prefix_len(buf: &str) -> Option<usize>
```

- **What it does**: Executes `pending open prefix len` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-push-2221"></a>

#### `ToolTagStreamFilter::push` — `private` ([L2221–L2295](../../../../src/hyprpilot/daemon.rs.html#2221))

```rust,ignore
fn push(&mut self, chunk: &str) -> String
```

- **What it does**: Executes `push` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-finish-2297"></a>

#### `ToolTagStreamFilter::finish` — `private` ([L2297–L2304](../../../../src/hyprpilot/daemon.rs.html#2297))

```rust,ignore
fn finish(&mut self) -> String
```

- **What it does**: Executes `finish` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371), [`[test] tool_tag_stream_filter_strips_split_chunks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-4124), [`[test] tool_tag_stream_filter_strips_fenced_blocks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-4137), [`render_markdown_lines_cached_with_options`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached_with_options-24)

<a id="fn-src-daemon-rs-nb_or_empty-2307"></a>

#### `nb_or_empty` — `private` ([L2307–L2309](../../../../src/hyprpilot/daemon.rs.html#2307))

```rust,ignore
fn nb_or_empty(b: &[u8]) -> &[u8]
```

- **What it does**: Executes `nb or empty`.
- **Calls**: *none (leaf)*
- **Called by**: [`ToolTagStreamFilter::find_ci`](#fn-src-daemon-rs-tooltagstreamfilter-find_ci-2176)

<a id="fn-src-daemon-rs-default_search_limit-2311"></a>

#### `default_search_limit` — `private` ([L2311–L2313](../../../../src/hyprpilot/daemon.rs.html#2311))

```rust,ignore
fn default_search_limit() -> usize
```

- **What it does**: Executes `default search limit`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true_flag-2315"></a>

#### `default_true_flag` — `private` ([L2315–L2317](../../../../src/hyprpilot/daemon.rs.html#2315))

```rust,ignore
fn default_true_flag() -> bool
```

- **What it does**: Executes `default true flag`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-build_failover_candidates-2319"></a>

#### `build_failover_candidates` — `private` ([L2319–L2368](../../../../src/hyprpilot/daemon.rs.html#2319))

```rust,ignore
fn build_failover_candidates( config: &AppConfig, current_provider_id: &str, tried_provider_ids: &std::collections::HashSet<String>, local_only: bool, ) -> Vec<crate::storage::config::ProviderProfile>
```

- **What it does**: Constructs and wires `build failover candidates`; calls `ProviderProfile::is_configured`, `ProviderProfile::is_loopback_endpoint`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`ProviderProfile::is_loopback_endpoint`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)

<a id="fn-src-daemon-rs-spawn_stream_task-2371"></a>

#### `spawn_stream_task` — `private` ([L2371–L3285](../../../../src/hyprpilot/daemon.rs.html#2371))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `DaemonCore::broadcast_global`, `ToolTagStreamFilter::finish`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-674), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-678), [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2297), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-493), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-427), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-218), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-266), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-499), [`stream_chat_with_tools`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat_with_tools-151), [`is_output_token_cutoff`](../ai_and_preview/index.html#fn-src-ai-mod-rs-is_output_token_cutoff-318), [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29), [`compact_history_for_context_limit`](../ai_and_preview/index.html#fn-src-ai-mod-rs-compact_history_for_context_limit-354), [`extract_retry_after_secs`](../ai_and_preview/index.html#fn-src-ai-mod-rs-extract_retry_after_secs-326), [`build_failover_candidates`](#fn-src-daemon-rs-build_failover_candidates-2319), [`publish_tool_trace`](#fn-src-daemon-rs-publish_tool_trace-3326), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-3287), [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3307), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3336)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2066), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4150), [`[test] daemon_executes_native_openai_tool_call_end_to_end`](#fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-4342), [`[test] daemon_runs_more_than_eight_tool_steps_without_stopping`](#fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4533), [`[test] run_failover_test_stream`](#fn-src-daemon-rs-run_failover_test_stream-4820)

<a id="fn-src-daemon-rs-resolve_conv_title-3287"></a>

#### `resolve_conv_title` — `private` ([L3287–L3298](../../../../src/hyprpilot/daemon.rs.html#3287))

```rust,ignore
fn resolve_conv_title(core: &DaemonCore, conv_id: i64) -> String
```

- **What it does**: Executes `resolve conv title`; calls `HistoryDb::get_conversation`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3336)

<a id="fn-src-daemon-rs-wait_for_agent_prompt-3307"></a>

#### `wait_for_agent_prompt` — `private` ([L3307–L3322](../../../../src/hyprpilot/daemon.rs.html#3307))

```rust,ignore
async fn wait_for_agent_prompt<T>( abort_rx: &mut oneshot::Receiver<()>, response_rx: oneshot::Receiver<T>, timeout: Duration, ) -> AgentPromptWait<T>
```

- **What it does**: Executes `wait for agent prompt`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3336), [`[test] agent_prompt_wait_times_out_without_a_response`](#fn-src-daemon-rs-agent_prompt_wait_times_out_without_a_response-3842), [`[test] agent_prompt_wait_returns_a_response`](#fn-src-daemon-rs-agent_prompt_wait_returns_a_response-3853)

<a id="fn-src-daemon-rs-publish_tool_trace-3326"></a>

#### `publish_tool_trace` — `private` ([L3326–L3334](../../../../src/hyprpilot/daemon.rs.html#3326))

```rust,ignore
fn publish_tool_trace( core: &Arc<Mutex<DaemonCore>>, conversation_id: i64, node: &crate::agent::ToolTraceNode, )
```

- **What it does**: Runs a single agent tool call, transparently pausing for an interactive SSH password prompt (up to 3 attempts) if a remote host rejects passwordless (`BatchMode=yes`) authentication.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3336)

<a id="fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3336"></a>

#### `run_agent_tool_with_ssh_prompt` — `private` ([L3336–L3500](../../../../src/hyprpilot/daemon.rs.html#3336))

```rust,ignore
async fn run_agent_tool_with_ssh_prompt( st: &Arc<Mutex<DaemonCore>>, conv_id: i64, call: &crate::agent::ToolCall, summary: &str, trace_node: &mut crate::agent::ToolTraceNode, abort_rx: &mut oneshot::Receiver<()>, stopped_early: &mut bool, ) -> (&'static str, String, String)
```

- **What it does**: Executes `run agent tool with ssh prompt`; calls `DaemonCore::broadcast_global`, `publish_tool_trace`, `resolve_conv_title`, `wait_for_agent_prompt`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-678), [`publish_tool_trace`](#fn-src-daemon-rs-publish_tool_trace-3326), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-3287), [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3307)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)

<a id="fn-src-daemon-rs-history_for_model-3505"></a>

#### `history_for_model` — `private` ([L3505–L3518](../../../../src/hyprpilot/daemon.rs.html#3505))

```rust,ignore
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage>
```

- **What it does**: Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]` placeholders and empty turns, then merges consecutive same-role turns (left behind by failed or stopped requests) so every provider receives a strictly alternating conversation.
- **Calls**: [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2066), [`[test] history_for_model_drops_placeholders_and_alternates_roles`](#fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-3877)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-3526"></a>

#### `DaemonHandle::from_sender` — `pub` ([L3526–L3528](../../../../src/hyprpilot/daemon.rs.html#3526))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-10294)

<a id="fn-src-daemon-rs-daemonhandle-send-3530"></a>

#### `DaemonHandle::send` — `pub` ([L3530–L3532](../../../../src/hyprpilot/daemon.rs.html#3530))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true-3535"></a>

#### `default_true` — `private` ([L3535–L3537](../../../../src/hyprpilot/daemon.rs.html#3535))

```rust,ignore
fn default_true() -> bool
```

- **What it does**: Executes `default true`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-daemon_binary_replaced-3542"></a>

#### `daemon_binary_replaced` — `private` ([L3542–L3557](../../../../src/hyprpilot/daemon.rs.html#3542))

```rust,ignore
fn daemon_binary_replaced() -> bool
```

- **What it does**: True when the running daemon's executable was replaced or removed on disk since startup (an upgrade), so a newer client may restart it even while it is busy. The first call records the binary's identity.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-805), [`run_daemon`](#fn-src-daemon-rs-run_daemon-834)

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-3559"></a>

#### `connect_or_spawn_daemon` — `pub` ([L3559–L3646](../../../../src/hyprpilot/daemon.rs.html#3559))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-366), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-798), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-3669), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-764), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-3769)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1312), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-905), [`TuiClient::poll_connection`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1265)

<a id="fn-src-daemon-rs-read_line_unbuffered-3649"></a>

#### `read_line_unbuffered` — `private` ([L3649–L3667](../../../../src/hyprpilot/daemon.rs.html#3649))

```rust,ignore
fn read_line_unbuffered(stream: &mut LocalStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `LocalStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-3669), [`stop_running_daemon_for_upgrade`](#fn-src-daemon-rs-stop_running_daemon_for_upgrade-3713)

<a id="fn-src-daemon-rs-try_connect_matching_build-3669"></a>

#### `try_connect_matching_build` — `private` ([L3669–L3709](../../../../src/hyprpilot/daemon.rs.html#3669))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<LocalStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-3649)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3559)

<a id="fn-src-daemon-rs-stop_running_daemon_for_upgrade-3713"></a>

#### `stop_running_daemon_for_upgrade` — `pub` ([L3713–L3733](../../../../src/hyprpilot/daemon.rs.html#3713))

```rust,ignore
pub fn stop_running_daemon_for_upgrade()
```

- **What it does**: Asks a running `hyprpilotd` instance to checkpoint and shut down so a newly updated daemon binary can launch cleanly on next connect or restart. Best-effort and never blocks long.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-366), [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-3649)
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-143), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-10017)

<a id="fn-src-daemon-rs-open_daemon_log-3735"></a>

#### `open_daemon_log` — `private` ([L3735–L3762](../../../../src/hyprpilot/daemon.rs.html#3735))

```rust,ignore
fn open_daemon_log(dir: &Path) -> Result<fs::File>
```

- **What it does**: Opens modal/resource for `open daemon log`.
- **Calls**: *none (leaf)*
- **Called by**: [`daemon_log_stderr`](#fn-src-daemon-rs-daemon_log_stderr-3764), [`[test] daemon_log_is_private_and_rotates_above_the_size_limit`](#fn-src-daemon-rs-daemon_log_is_private_and_rotates_above_the_size_limit-3803)

<a id="fn-src-daemon-rs-daemon_log_stderr-3764"></a>

#### `daemon_log_stderr` — `private` ([L3764–L3767](../../../../src/hyprpilot/daemon.rs.html#3764))

```rust,ignore
fn daemon_log_stderr() -> Result<Stdio>
```

- **What it does**: Executes `daemon log stderr`; calls `open_daemon_log`, `state_dir`.
- **Calls**: [`open_daemon_log`](#fn-src-daemon-rs-open_daemon_log-3735), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-350)
- **Called by**: [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-3769)

<a id="fn-src-daemon-rs-spawn_daemon_process-3769"></a>

#### `spawn_daemon_process` — `private` ([L3769–L3795](../../../../src/hyprpilot/daemon.rs.html#3769))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`; calls `daemon_log_stderr`.
- **Calls**: [`daemon_log_stderr`](#fn-src-daemon-rs-daemon_log_stderr-3764)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3559)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-daemon_log_is_private_and_rotates_above_the_size_limit-3803"></a>
- **`daemon_log_is_private_and_rotates_above_the_size_limit`** ([L3803–L3839](../../../../src/hyprpilot/daemon.rs.html#3803)) — Automated test verifying: daemon log is private and rotates above the size limit. Exercises: [`open_daemon_log`](#fn-src-daemon-rs-open_daemon_log-3735)
<a id="fn-src-daemon-rs-agent_prompt_wait_times_out_without_a_response-3842"></a>
- **`agent_prompt_wait_times_out_without_a_response`** ([L3842–L3850](../../../../src/hyprpilot/daemon.rs.html#3842)) — Automated test verifying: agent prompt wait times out without a response. Exercises: [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3307)
<a id="fn-src-daemon-rs-agent_prompt_wait_returns_a_response-3853"></a>
- **`agent_prompt_wait_returns_a_response`** ([L3853–L3862](../../../../src/hyprpilot/daemon.rs.html#3853)) — Automated test verifying: agent prompt wait returns a response. Exercises: [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3307)
<a id="fn-src-daemon-rs-row-3864"></a>
- **`row`** ([L3864–L3874](../../../../src/hyprpilot/daemon.rs.html#3864)) — Automated test verifying: row. Exercises: *self-contained*
<a id="fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-3877"></a>
- **`history_for_model_drops_placeholders_and_alternates_roles`** ([L3877–L3899](../../../../src/hyprpilot/daemon.rs.html#3877)) — Automated test verifying: history for model drops placeholders and alternates roles. Exercises: [`history_for_model`](#fn-src-daemon-rs-history_for_model-3505)
<a id="fn-src-daemon-rs-agent_routing_uses_only_configured_loopback_providers-3902"></a>
- **`agent_routing_uses_only_configured_loopback_providers`** ([L3902–L3931](../../../../src/hyprpilot/daemon.rs.html#3902)) — Automated test verifying: agent routing uses only configured loopback providers. Exercises: [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1873)
<a id="fn-src-daemon-rs-config_mutating_commands_are_flagged-3934"></a>
- **`config_mutating_commands_are_flagged`** ([L3934–L3939](../../../../src/hyprpilot/daemon.rs.html#3934)) — Automated test verifying: config mutating commands are flagged. Exercises: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-282)
<a id="fn-src-daemon-rs-hello_without_replaceable_field_defaults_to_replaceable-3942"></a>
- **`hello_without_replaceable_field_defaults_to_replaceable`** ([L3942–L3952](../../../../src/hyprpilot/daemon.rs.html#3942)) — Automated test verifying: hello without replaceable field defaults to replaceable. Exercises: *self-contained*
<a id="fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-3955"></a>
- **`unforced_quit_from_a_stale_client_spares_a_shared_daemon`** ([L3955–L3984](../../../../src/hyprpilot/daemon.rs.html#3955)) — Automated test verifying: unforced quit from a stale client spares a shared daemon. Exercises: [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-452), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-805)
<a id="fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3987"></a>
- **`tui_relaunch_restores_last_selected_conversation`** ([L3987–L4010](../../../../src/hyprpilot/daemon.rs.html#3987)) — Automated test verifying: tui relaunch restores last selected conversation. Exercises: [`DaemonCore::restore_client_view`](#fn-src-daemon-rs-daemoncore-restore_client_view-707), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-695), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-452)
<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4013"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L4013–L4121](../../../../src/hyprpilot/daemon.rs.html#4013)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-695), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-619), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-683), [`DaemonCore::update_tool_trace`](#fn-src-daemon-rs-daemoncore-update_tool_trace-411), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-452)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-4124"></a>
- **`tool_tag_stream_filter_strips_split_chunks`** ([L4124–L4134](../../../../src/hyprpilot/daemon.rs.html#4124)) — Automated test verifying: tool tag stream filter strips split chunks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2297)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-4137"></a>
- **`tool_tag_stream_filter_strips_fenced_blocks`** ([L4137–L4147](../../../../src/hyprpilot/daemon.rs.html#4137)) — Automated test verifying: tool tag stream filter strips fenced blocks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2297)
<a id="fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4150"></a>
- **`empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`** ([L4150–L4339](../../../../src/hyprpilot/daemon.rs.html#4150)) — Automated test verifying: empty turn and malformed tool call surface error instead of silent drop. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-452), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1908), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)
<a id="fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-4342"></a>
- **`daemon_executes_native_openai_tool_call_end_to_end`** ([L4342–L4530](../../../../src/hyprpilot/daemon.rs.html#4342)) — Automated test verifying: daemon executes native openai tool call end to end. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-452), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)
<a id="fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4533"></a>
- **`daemon_runs_more_than_eight_tool_steps_without_stopping`** ([L4533–L4713](../../../../src/hyprpilot/daemon.rs.html#4533)) — Automated test verifying: daemon runs more than eight tool steps without stopping. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-452), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)
<a id="fn-src-daemon-rs-read_full_http_request-4715"></a>
- **`read_full_http_request`** ([L4715–L4744](../../../../src/hyprpilot/daemon.rs.html#4715)) — Automated test verifying: read full http request. Exercises: *self-contained*
<a id="fn-src-daemon-rs-spawn_mock_provider-4746"></a>
- **`spawn_mock_provider`** ([L4746–L4797](../../../../src/hyprpilot/daemon.rs.html#4746)) — Automated test verifying: spawn mock provider. Exercises: *self-contained*
<a id="fn-src-daemon-rs-make_test_provider-4799"></a>
- **`make_test_provider`** ([L4799–L4818](../../../../src/hyprpilot/daemon.rs.html#4799)) — Automated test verifying: make test provider. Exercises: *self-contained*
<a id="fn-src-daemon-rs-run_failover_test_stream-4820"></a>
- **`run_failover_test_stream`** ([L4820–L4902](../../../../src/hyprpilot/daemon.rs.html#4820)) — Automated test verifying: run failover test stream. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-452), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2371)
<a id="fn-src-daemon-rs-auto_failover_retries_same_model_and_succeeds_without_switching-4905"></a>
- **`auto_failover_retries_same_model_and_succeeds_without_switching`** ([L4905–L4951](../../../../src/hyprpilot/daemon.rs.html#4905)) — Automated test verifying: auto failover retries same model and succeeds without switching. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_retries_same_model_then_switches_provider_mid_task-4954"></a>
- **`auto_failover_retries_same_model_then_switches_provider_mid_task`** ([L4954–L5002](../../../../src/hyprpilot/daemon.rs.html#4954)) — Automated test verifying: auto failover retries same model then switches provider mid task. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_respects_local_only_agent_routing-5005"></a>
- **`auto_failover_respects_local_only_agent_routing`** ([L5005–L5037](../../../../src/hyprpilot/daemon.rs.html#5005)) — Automated test verifying: auto failover respects local only agent routing. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_disabled_does_not_retry_or_switch-5040"></a>
- **`auto_failover_disabled_does_not_retry_or_switch`** ([L5040–L5065](../../../../src/hyprpilot/daemon.rs.html#5040)) — Automated test verifying: auto failover disabled does not retry or switch. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_handles_output_token_cutoff-5068"></a>
- **`auto_failover_handles_output_token_cutoff`** ([L5068–L5098](../../../../src/hyprpilot/daemon.rs.html#5068)) — Automated test verifying: auto failover handles output token cutoff. Exercises: *self-contained*
<a id="fn-src-daemon-rs-refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt-5101"></a>
- **`refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt`** ([L5101–L5165](../../../../src/hyprpilot/daemon.rs.html#5101)) — Automated test verifying: refresh user profile builds profile emits notice and injects into next prompt. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-452), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1195)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (26 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L26](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-834)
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

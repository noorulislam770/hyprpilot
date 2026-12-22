# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 5290 | 19 | 57 | 27 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (5290 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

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
- **`struct GlobalState`** (`pub`, [L107–L136](../../../../src/hyprpilot/daemon.rs.html#107))
  - *Fields*: `active_provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `web_search_enabled: bool`, `auto_failover: bool`, `smart_context: bool`, `adaptive_profile: bool`, `user_profile_summary: String`, `pending_agent_prompt: Option<crate::agent::AgentPromptRequest>`, `providers: Vec<(String, String, String)>`, `models: Vec<String>`, `tui_config: TuiConfig`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `status: String`
- **`struct ConversationView`** (`pub`, [L139–L148](../../../../src/hyprpilot/daemon.rs.html#139))
  - *Fields*: `conversation_id: Option<i64>`, `title: String`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_model: Option<String>`, `streaming_reply: String`, `tool_trace: Vec<crate::agent::ToolTraceNode>`
- **`enum DaemonCmd`** (`pub`, [L152–L277](../../../../src/hyprpilot/daemon.rs.html#152))
  - *Variants*: `Handshake`, `GetState`, `SelectConversation`, `SendPrompt`, `RegenerateLast`, `StopStream`, `BranchFrom`, `DeleteConversation`, `SearchConversations`, `RenameConversation`, `SetConversationPinned`, `SelectProvider`, `SelectModel`, `FetchModels`, `ToggleLinuxQuick`, `SetLinuxQuick`, `ToggleAgentMode`, `SetAgentMode`, `ToggleWebSearch`, `SetWebSearch`, `ToggleAutoFailover`, `SetAutoFailover`, `SetAdaptiveProfile`, `RefreshUserProfile`
- **`enum DaemonEvent`** (`pub`, [L313–L367](../../../../src/hyprpilot/daemon.rs.html#313))
  - *Variants*: `Hello`, `GlobalSnapshot`, `ConversationSync`, `StreamStarted`, `StreamDelta`, `StreamProviderSwitched`, `ToolTraceUpdated`, `StreamFinished`, `ProfileUpdated`, `SearchResults`, `Shutdown`, `Disconnected`
- **`struct ActiveStream`** (`private`, [L369–L377](../../../../src/hyprpilot/daemon.rs.html#369))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`, `accumulated_reply: String`, `tool_trace: Vec<crate::agent::ToolTraceNode>`, `is_regenerate: bool`, `abort_tx: Option<oneshot::Sender<()>>`
- **`struct ClientSlot`** (`private`, [L379–L384](../../../../src/hyprpilot/daemon.rs.html#379))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`, `kind: Option<ClientKind>`
- **`struct DaemonCore`** (`private`, [L386–L407](../../../../src/hyprpilot/daemon.rs.html#386))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`, `next_agent_prompt_id: u64`, `last_tui_conversation_id: Option<i64>`, `pending_agent_prompts: Vec<(`, `crate: :agent::AgentPromptRequest`, `oneshot: :Sender<(bool, Option<String>)>`, `persist_config: bool`, `last_client_kind: Option<ClientKind>`, `telemetry: Arc<crate::telemetry::TelemetryClient>`, `user_profile: Option<crate::profile::UserProfile>`, `last_stream_finished_at: Option<std::time::Instant>`, `profile_refresh_in_flight: bool`
- **`struct LockFileGuard`** (`private`, [L721–L724](../../../../src/hyprpilot/daemon.rs.html#721))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`enum FilterTagState`** (`private`, [L2196–L2201](../../../../src/hyprpilot/daemon.rs.html#2196))
  - *Variants*: `Outside`, `XmlToolTag`, `FencedToolTag`
- **`struct ToolTagStreamFilter`** (`private`, [L2204–L2207](../../../../src/hyprpilot/daemon.rs.html#2204))
  - *Fields*: `state: FilterTagState`, `buf: String`
- **`enum AgentPromptWait`** (`private`, [L3334–L3339](../../../../src/hyprpilot/daemon.rs.html#3334))
  - *Variants*: `Response`, `ResponderDropped`, `TimedOut`, `Aborted`
- **`struct DaemonHandle`** (`pub`, [L3592–L3594](../../../../src/hyprpilot/daemon.rs.html#3592))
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
- **Called by**: [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-618), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2820)

<a id="fn-src-daemon-rs-daemoncmd-mutates_config-281"></a>

#### `DaemonCmd::mutates_config` — `private` ([L281–L308](../../../../src/hyprpilot/daemon.rs.html#281))

```rust,ignore
fn mutates_config(&self) -> bool
```

- **What it does**: Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225), [`[test] config_mutating_commands_are_flagged`](#fn-src-daemon-rs-config_mutating_commands_are_flagged-3987)

<a id="fn-src-daemon-rs-daemoncore-update_tool_trace-410"></a>

#### `DaemonCore::update_tool_trace` — `private` ([L410–L423](../../../../src/hyprpilot/daemon.rs.html#410))

```rust,ignore
fn update_tool_trace(&mut self, conversation_id: i64, node: crate::agent::ToolTraceNode)
```

- **What it does**: Executes `update tool trace` on `DaemonCore`; calls `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-673)
- **Called by**: [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4066)

<a id="fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-426"></a>

#### `DaemonCore::refresh_configs_from_disk` — `private` ([L426–L437](../../../../src/hyprpilot/daemon.rs.html#426))

```rust,ignore
fn refresh_configs_from_disk(&mut self)
```

- **What it does**: Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-522), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-475)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1168), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2100), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)

<a id="fn-src-daemon-rs-daemoncore-save_app_config-439"></a>

#### `DaemonCore::save_app_config` — `private` ([L439–L443](../../../../src/hyprpilot/daemon.rs.html#439))

```rust,ignore
fn save_app_config(&self)
```

- **What it does**: Persists configuration/state for `save app config` on `DaemonCore`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-585)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1168), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225)

<a id="fn-src-daemon-rs-daemoncore-save_tui_config-445"></a>

#### `DaemonCore::save_tui_config` — `private` ([L445–L449](../../../../src/hyprpilot/daemon.rs.html#445))

```rust,ignore
fn save_tui_config(&self)
```

- **What it does**: Persists configuration/state for `save tui config` on `DaemonCore`; calls `TuiConfig::save`.
- **Calls**: [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-511)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225)

<a id="fn-src-daemon-rs-daemoncore-new-451"></a>

#### `DaemonCore::new` — `private` ([L451–L490](../../../../src/hyprpilot/daemon.rs.html#451))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`; calls `AppConfig::ensure_telemetry_install_id`, `AppConfig::save`.
- **Calls**: [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-605), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-585)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-4008), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-4040), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4066), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4203), [`[test] daemon_executes_native_openai_tool_call_end_to_end`](#fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-4395), [`[test] daemon_runs_more_than_eight_tool_steps_without_stopping`](#fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4586), [`[test] run_failover_test_stream`](#fn-src-daemon-rs-run_failover_test_stream-4873), [`[test] refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt`](#fn-src-daemon-rs-refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt-5154), [`[test] daemon_select_conversation_stays_responsive_during_active_stream_and_prompt`](#fn-src-daemon-rs-daemon_select_conversation_stays_responsive_during_active_stream_and_prompt-5221)

<a id="fn-src-daemon-rs-daemoncore-record_telemetry-492"></a>

#### `DaemonCore::record_telemetry` — `private` ([L492–L496](../../../../src/hyprpilot/daemon.rs.html#492))

```rust,ignore
fn record_telemetry(&self, event: &str, props: BTreeMap<String, String>)
```

- **What it does**: Executes `record telemetry` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)

<a id="fn-src-daemon-rs-daemoncore-telemetry_flush_target-498"></a>

#### `DaemonCore::telemetry_flush_target` — `private` ([L498–L524](../../../../src/hyprpilot/daemon.rs.html#498))

```rust,ignore
fn telemetry_flush_target( &self, ) -> Option<( Arc<crate::telemetry::TelemetryClient>, String, String, &'static str, )>
```

- **What it does**: Executes `telemetry flush target` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)

<a id="fn-src-daemon-rs-daemoncore-global_state-526"></a>

#### `DaemonCore::global_state` — `private` ([L526–L616](../../../../src/hyprpilot/daemon.rs.html#526))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-593), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-277)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-677), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-618"></a>

#### `DaemonCore::conversation_view` — `private` ([L618–L671](../../../../src/hyprpilot/daemon.rs.html#618))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `wire_messages_from_db`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`wire_messages_from_db`](#fn-src-daemon-rs-wire_messages_from_db-82)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4066)

<a id="fn-src-daemon-rs-daemoncore-broadcast-673"></a>

#### `DaemonCore::broadcast` — `private` ([L673–L675](../../../../src/hyprpilot/daemon.rs.html#673))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::update_tool_trace`](#fn-src-daemon-rs-daemoncore-update_tool_trace-410), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-677), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-809), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-1817), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2100), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-677"></a>

#### `DaemonCore::broadcast_global` — `private` ([L677–L680](../../../../src/hyprpilot/daemon.rs.html#677))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-526), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-673)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1168), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-1817), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2100), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3370)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-682"></a>

#### `DaemonCore::send_to_client` — `private` ([L682–L692](../../../../src/hyprpilot/daemon.rs.html#682))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4066)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-694"></a>

#### `DaemonCore::set_client_view` — `private` ([L694–L704](../../../../src/hyprpilot/daemon.rs.html#694))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-4040), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4066)

<a id="fn-src-daemon-rs-daemoncore-restore_client_view-706"></a>

#### `DaemonCore::restore_client_view` — `private` ([L706–L718](../../../../src/hyprpilot/daemon.rs.html#706))

```rust,ignore
fn restore_client_view(&mut self, client_id: u64, kind: ClientKind) -> Option<i64>
```

- **What it does**: Executes `restore client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-4040)

<a id="fn-src-daemon-rs-lockfileguard-drop-727"></a>

#### `LockFileGuard::drop` — `private` ([L727–L732](../../../../src/hyprpilot/daemon.rs.html#727))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-735"></a>

#### `pid_is_alive` — `private` ([L735–L761](../../../../src/hyprpilot/daemon.rs.html#735))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-763)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-763"></a>

#### `try_acquire_pid_lock` — `private` ([L763–L795](../../../../src/hyprpilot/daemon.rs.html#763))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-735)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3630)

<a id="fn-src-daemon-rs-ensure_private_dir-797"></a>

#### `ensure_private_dir` — `private` ([L797–L801](../../../../src/hyprpilot/daemon.rs.html#797))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3630)

<a id="fn-src-daemon-rs-quit_allowed-804"></a>

#### `quit_allowed` — `private` ([L804–L807](../../../../src/hyprpilot/daemon.rs.html#804))

```rust,ignore
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool
```

- **What it does**: Whether an unforced `DaemonCmd::QuitDaemon` from `requester` may stop the daemon.
- **Calls**: [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-3613)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-4008)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-809"></a>

#### `trigger_daemon_shutdown` — `private` ([L809–L831](../../../../src/hyprpilot/daemon.rs.html#809))

```rust,ignore
fn trigger_daemon_shutdown(core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path)
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-673), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833)

<a id="fn-src-daemon-rs-run_daemon-833"></a>

#### `run_daemon` — `pub` ([L833–L1145](../../../../src/hyprpilot/daemon.rs.html#833))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `AppConfig::active_provider`, `DaemonCore::record_telemetry`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-593), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-492), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-426), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-677), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-498), [`daemon_log_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_log_dir-355), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-389), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-797), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-763), [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-3613), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-575), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-501), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-451), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1147), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-1817), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-809), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-804), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-1147"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L1147–L1166](../../../../src/hyprpilot/daemon.rs.html#1147))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `AuthMode::requires_token`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-593), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1168)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-1168"></a>

#### `spawn_daemon_fetch` — `private` ([L1168–L1223](../../../../src/hyprpilot/daemon.rs.html#1168))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::save_app_config`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-677), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-426), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-439), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1147), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225)

<a id="fn-src-daemon-rs-handle_daemon_cmd-1225"></a>

#### `handle_daemon_cmd` — `private` ([L1225–L1793](../../../../src/hyprpilot/daemon.rs.html#1225))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCmd::mutates_config`, `DaemonCore::global_state`, `DaemonCore::restore_client_view`, `DaemonCore::conversation_view`.
- **Calls**: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-281), [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-526), [`DaemonCore::restore_client_view`](#fn-src-daemon-rs-daemoncore-restore_client_view-706), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-618), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-682), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-694), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::branch_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-branch_conversation-381), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-677), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-405), [`HistoryDb::list_conversations_paged`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations_paged-284), [`HistoryDb::rename_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-rename_conversation-198), [`HistoryDb::set_conversation_pinned`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-set_conversation_pinned-210), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-439), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-426), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-593), [`DaemonCore::save_tui_config`](#fn-src-daemon-rs-daemoncore-save_tui_config-445), [`TuiConfig::current_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-current_layout-437), [`TuiConfig::apply_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-apply_layout-445), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-492), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2100), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1147), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1168), [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-1817), [`TuiConfig::normalize_layout_name`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-428), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833), [`[test] refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt`](#fn-src-daemon-rs-refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt-5154), [`[test] daemon_select_conversation_stays_responsive_during_active_stream_and_prompt`](#fn-src-daemon-rs-daemon_select_conversation_stays_responsive_during_active_stream_and_prompt-5221)

<a id="fn-src-daemon-rs-resolve_profile_llm_provider-1795"></a>

#### `resolve_profile_llm_provider` — `private` ([L1795–L1815](../../../../src/hyprpilot/daemon.rs.html#1795))

```rust,ignore
fn resolve_profile_llm_provider( config: &AppConfig, ) -> Option<crate::storage::config::ProviderProfile>
```

- **What it does**: Executes `resolve profile llm provider`; calls `ProviderProfile::is_loopback_endpoint`, `ProviderProfile::is_configured`, `AppConfig::active_provider`.
- **Calls**: [`ProviderProfile::is_loopback_endpoint`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-593)
- **Called by**: [`spawn_user_profile_refresh`](#fn-src-daemon-rs-spawn_user_profile_refresh-1817)

<a id="fn-src-daemon-rs-spawn_user_profile_refresh-1817"></a>

#### `spawn_user_profile_refresh` — `private` ([L1817–L1905](../../../../src/hyprpilot/daemon.rs.html#1817))

```rust,ignore
fn spawn_user_profile_refresh( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, force_now: bool, )
```

- **What it does**: Spawns background async/OS task for `spawn user profile refresh`; calls `HistoryDb::count_user_messages_since`, `HistoryDb::recent_user_messages`, `DaemonCore::broadcast_global`, `DaemonCore::broadcast`.
- **Calls**: [`HistoryDb::count_user_messages_since`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-count_user_messages_since-369), [`HistoryDb::recent_user_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-recent_user_messages-354), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-677), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-673), [`resolve_profile_llm_provider`](#fn-src-daemon-rs-resolve_profile_llm_provider-1795)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225)

<a id="fn-src-daemon-rs-resolve_prompt_provider-1907"></a>

#### `resolve_prompt_provider` — `private` ([L1907–L1940](../../../../src/hyprpilot/daemon.rs.html#1907))

```rust,ignore
fn resolve_prompt_provider( config: &AppConfig, ) -> Result<crate::storage::config::ProviderProfile, String>
```

- **What it does**: Executes `resolve prompt provider`; calls `ProviderProfile::is_loopback_endpoint`, `ProviderProfile::is_configured`, `AppConfig::active_provider`.
- **Calls**: [`ProviderProfile::is_loopback_endpoint`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-593)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2100), [`[test] agent_routing_uses_only_configured_loopback_providers`](#fn-src-daemon-rs-agent_routing_uses_only_configured_loopback_providers-3955)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-1942"></a>

#### `start_prompt_in_daemon` — `private` ([L1942–L2098](../../../../src/hyprpilot/daemon.rs.html#1942))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`, `DaemonCore::record_telemetry`, `HistoryDb::get_conversation`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-426), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-677), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-492), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-218), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-694), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-618), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-682), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-673), [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1907), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-645), [`history_for_model`](#fn-src-daemon-rs-history_for_model-3576), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4203)

<a id="fn-src-daemon-rs-regenerate_in_daemon-2100"></a>

#### `regenerate_in_daemon` — `private` ([L2100–L2193](../../../../src/hyprpilot/daemon.rs.html#2100))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-426), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-677), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-673), [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1907), [`history_for_model`](#fn-src-daemon-rs-history_for_model-3576), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225)

<a id="fn-src-daemon-rs-tooltagstreamfilter-find_ci-2210"></a>

#### `ToolTagStreamFilter::find_ci` — `private` ([L2210–L2223](../../../../src/hyprpilot/daemon.rs.html#2210))

```rust,ignore
fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize>
```

- **What it does**: Executes `find ci` on `ToolTagStreamFilter`; calls `nb_or_empty`.
- **Calls**: [`nb_or_empty`](#fn-src-daemon-rs-nb_or_empty-2341)
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-pending_open_prefix_len-2225"></a>

#### `ToolTagStreamFilter::pending_open_prefix_len` — `private` ([L2225–L2253](../../../../src/hyprpilot/daemon.rs.html#2225))

```rust,ignore
fn pending_open_prefix_len(buf: &str) -> Option<usize>
```

- **What it does**: Executes `pending open prefix len` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-push-2255"></a>

#### `ToolTagStreamFilter::push` — `private` ([L2255–L2329](../../../../src/hyprpilot/daemon.rs.html#2255))

```rust,ignore
fn push(&mut self, chunk: &str) -> String
```

- **What it does**: Executes `push` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-finish-2331"></a>

#### `ToolTagStreamFilter::finish` — `private` ([L2331–L2338](../../../../src/hyprpilot/daemon.rs.html#2331))

```rust,ignore
fn finish(&mut self) -> String
```

- **What it does**: Executes `finish` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405), [`[test] tool_tag_stream_filter_strips_split_chunks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-4177), [`[test] tool_tag_stream_filter_strips_fenced_blocks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-4190), [`render_markdown_lines_cached_with_options`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached_with_options-24)

<a id="fn-src-daemon-rs-nb_or_empty-2341"></a>

#### `nb_or_empty` — `private` ([L2341–L2343](../../../../src/hyprpilot/daemon.rs.html#2341))

```rust,ignore
fn nb_or_empty(b: &[u8]) -> &[u8]
```

- **What it does**: Executes `nb or empty`.
- **Calls**: *none (leaf)*
- **Called by**: [`ToolTagStreamFilter::find_ci`](#fn-src-daemon-rs-tooltagstreamfilter-find_ci-2210)

<a id="fn-src-daemon-rs-default_search_limit-2345"></a>

#### `default_search_limit` — `private` ([L2345–L2347](../../../../src/hyprpilot/daemon.rs.html#2345))

```rust,ignore
fn default_search_limit() -> usize
```

- **What it does**: Executes `default search limit`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true_flag-2349"></a>

#### `default_true_flag` — `private` ([L2349–L2351](../../../../src/hyprpilot/daemon.rs.html#2349))

```rust,ignore
fn default_true_flag() -> bool
```

- **What it does**: Executes `default true flag`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-build_failover_candidates-2353"></a>

#### `build_failover_candidates` — `private` ([L2353–L2402](../../../../src/hyprpilot/daemon.rs.html#2353))

```rust,ignore
fn build_failover_candidates( config: &AppConfig, current_provider_id: &str, tried_provider_ids: &std::collections::HashSet<String>, local_only: bool, ) -> Vec<crate::storage::config::ProviderProfile>
```

- **What it does**: Constructs and wires `build failover candidates`; calls `ProviderProfile::is_configured`, `ProviderProfile::is_loopback_endpoint`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`ProviderProfile::is_loopback_endpoint`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)

<a id="fn-src-daemon-rs-spawn_stream_task-2405"></a>

#### `spawn_stream_task` — `private` ([L2405–L3319](../../../../src/hyprpilot/daemon.rs.html#2405))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `DaemonCore::broadcast_global`, `ToolTagStreamFilter::finish`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-673), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-677), [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2331), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-492), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-426), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-218), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-266), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-498), [`stream_chat_with_tools`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat_with_tools-151), [`is_output_token_cutoff`](../ai_and_preview/index.html#fn-src-ai-mod-rs-is_output_token_cutoff-318), [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29), [`compact_history_for_context_limit`](../ai_and_preview/index.html#fn-src-ai-mod-rs-compact_history_for_context_limit-354), [`extract_retry_after_secs`](../ai_and_preview/index.html#fn-src-ai-mod-rs-extract_retry_after_secs-326), [`build_failover_candidates`](#fn-src-daemon-rs-build_failover_candidates-2353), [`publish_tool_trace`](#fn-src-daemon-rs-publish_tool_trace-3360), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-3321), [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3341), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3370)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2100), [`[test] empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`](#fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4203), [`[test] daemon_executes_native_openai_tool_call_end_to_end`](#fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-4395), [`[test] daemon_runs_more_than_eight_tool_steps_without_stopping`](#fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4586), [`[test] run_failover_test_stream`](#fn-src-daemon-rs-run_failover_test_stream-4873)

<a id="fn-src-daemon-rs-resolve_conv_title-3321"></a>

#### `resolve_conv_title` — `private` ([L3321–L3332](../../../../src/hyprpilot/daemon.rs.html#3321))

```rust,ignore
fn resolve_conv_title(core: &DaemonCore, conv_id: i64) -> String
```

- **What it does**: Executes `resolve conv title`; calls `HistoryDb::get_conversation`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3370)

<a id="fn-src-daemon-rs-wait_for_agent_prompt-3341"></a>

#### `wait_for_agent_prompt` — `private` ([L3341–L3356](../../../../src/hyprpilot/daemon.rs.html#3341))

```rust,ignore
async fn wait_for_agent_prompt<T>( abort_rx: &mut oneshot::Receiver<()>, response_rx: oneshot::Receiver<T>, timeout: Duration, ) -> AgentPromptWait<T>
```

- **What it does**: Executes `wait for agent prompt`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3370), [`[test] agent_prompt_wait_times_out_without_a_response`](#fn-src-daemon-rs-agent_prompt_wait_times_out_without_a_response-3895), [`[test] agent_prompt_wait_returns_a_response`](#fn-src-daemon-rs-agent_prompt_wait_returns_a_response-3906)

<a id="fn-src-daemon-rs-publish_tool_trace-3360"></a>

#### `publish_tool_trace` — `private` ([L3360–L3368](../../../../src/hyprpilot/daemon.rs.html#3360))

```rust,ignore
fn publish_tool_trace( core: &Arc<Mutex<DaemonCore>>, conversation_id: i64, node: &crate::agent::ToolTraceNode, )
```

- **What it does**: Runs a single agent tool call, transparently pausing for an interactive SSH password prompt (up to 3 attempts) if a remote host rejects passwordless (`BatchMode=yes`) authentication.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3370)

<a id="fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-3370"></a>

#### `run_agent_tool_with_ssh_prompt` — `private` ([L3370–L3571](../../../../src/hyprpilot/daemon.rs.html#3370))

```rust,ignore
async fn run_agent_tool_with_ssh_prompt( st: &Arc<Mutex<DaemonCore>>, conv_id: i64, call: &crate::agent::ToolCall, summary: &str, trace_node: &mut crate::agent::ToolTraceNode, abort_rx: &mut oneshot::Receiver<()>, stopped_early: &mut bool, ) -> (&'static str, String, String)
```

- **What it does**: Executes `run agent tool with ssh prompt`; calls `DaemonCore::broadcast_global`, `publish_tool_trace`, `resolve_conv_title`, `wait_for_agent_prompt`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-677), [`publish_tool_trace`](#fn-src-daemon-rs-publish_tool_trace-3360), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-3321), [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3341)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)

<a id="fn-src-daemon-rs-history_for_model-3576"></a>

#### `history_for_model` — `private` ([L3576–L3589](../../../../src/hyprpilot/daemon.rs.html#3576))

```rust,ignore
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage>
```

- **What it does**: Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]` placeholders and empty turns, then merges consecutive same-role turns (left behind by failed or stopped requests) so every provider receives a strictly alternating conversation.
- **Calls**: [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-2100), [`[test] history_for_model_drops_placeholders_and_alternates_roles`](#fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-3930)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-3597"></a>

#### `DaemonHandle::from_sender` — `pub` ([L3597–L3599](../../../../src/hyprpilot/daemon.rs.html#3597))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-10294)

<a id="fn-src-daemon-rs-daemonhandle-send-3601"></a>

#### `DaemonHandle::send` — `pub` ([L3601–L3603](../../../../src/hyprpilot/daemon.rs.html#3601))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true-3606"></a>

#### `default_true` — `private` ([L3606–L3608](../../../../src/hyprpilot/daemon.rs.html#3606))

```rust,ignore
fn default_true() -> bool
```

- **What it does**: Executes `default true`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-daemon_binary_replaced-3613"></a>

#### `daemon_binary_replaced` — `private` ([L3613–L3628](../../../../src/hyprpilot/daemon.rs.html#3613))

```rust,ignore
fn daemon_binary_replaced() -> bool
```

- **What it does**: True when the running daemon's executable was replaced or removed on disk since startup (an upgrade), so a newer client may restart it even while it is busy. The first call records the binary's identity.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-804), [`run_daemon`](#fn-src-daemon-rs-run_daemon-833)

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-3630"></a>

#### `connect_or_spawn_daemon` — `pub` ([L3630–L3717](../../../../src/hyprpilot/daemon.rs.html#3630))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-389), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-797), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-3740), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-763), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-3815)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1312), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-905), [`TuiClient::poll_connection`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1265)

<a id="fn-src-daemon-rs-read_line_unbuffered-3720"></a>

#### `read_line_unbuffered` — `private` ([L3720–L3738](../../../../src/hyprpilot/daemon.rs.html#3720))

```rust,ignore
fn read_line_unbuffered(stream: &mut LocalStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `LocalStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-3740), [`stop_running_daemon_for_upgrade`](#fn-src-daemon-rs-stop_running_daemon_for_upgrade-3784)

<a id="fn-src-daemon-rs-try_connect_matching_build-3740"></a>

#### `try_connect_matching_build` — `private` ([L3740–L3780](../../../../src/hyprpilot/daemon.rs.html#3740))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<LocalStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-3720)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3630)

<a id="fn-src-daemon-rs-stop_running_daemon_for_upgrade-3784"></a>

#### `stop_running_daemon_for_upgrade` — `pub` ([L3784–L3804](../../../../src/hyprpilot/daemon.rs.html#3784))

```rust,ignore
pub fn stop_running_daemon_for_upgrade()
```

- **What it does**: Asks a running `hyprpilotd` instance to checkpoint and shut down so a newly updated daemon binary can launch cleanly on next connect or restart. Best-effort and never blocks long.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-389), [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-3720)
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-143), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-10017)

<a id="fn-src-daemon-rs-open_daemon_log-3806"></a>

#### `open_daemon_log` — `private` ([L3806–L3808](../../../../src/hyprpilot/daemon.rs.html#3806))

```rust,ignore
fn open_daemon_log(dir: &Path) -> Result<fs::File>
```

- **What it does**: Opens modal/resource for `open daemon log`.
- **Calls**: *none (leaf)*
- **Called by**: [`daemon_log_stderr`](#fn-src-daemon-rs-daemon_log_stderr-3810), [`[test] daemon_log_is_private_and_rotates_above_the_size_limit`](#fn-src-daemon-rs-daemon_log_is_private_and_rotates_above_the_size_limit-3849)

<a id="fn-src-daemon-rs-daemon_log_stderr-3810"></a>

#### `daemon_log_stderr` — `private` ([L3810–L3813](../../../../src/hyprpilot/daemon.rs.html#3810))

```rust,ignore
fn daemon_log_stderr() -> Result<Stdio>
```

- **What it does**: Executes `daemon log stderr`; calls `open_daemon_log`, `daemon_log_dir`.
- **Calls**: [`open_daemon_log`](#fn-src-daemon-rs-open_daemon_log-3806), [`daemon_log_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_log_dir-355)
- **Called by**: [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-3815)

<a id="fn-src-daemon-rs-spawn_daemon_process-3815"></a>

#### `spawn_daemon_process` — `private` ([L3815–L3841](../../../../src/hyprpilot/daemon.rs.html#3815))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`; calls `daemon_log_stderr`.
- **Calls**: [`daemon_log_stderr`](#fn-src-daemon-rs-daemon_log_stderr-3810)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-3630)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-daemon_log_is_private_and_rotates_above_the_size_limit-3849"></a>
- **`daemon_log_is_private_and_rotates_above_the_size_limit`** ([L3849–L3892](../../../../src/hyprpilot/daemon.rs.html#3849)) — Automated test verifying: daemon log is private and rotates above the size limit. Exercises: [`open_daemon_log`](#fn-src-daemon-rs-open_daemon_log-3806)
<a id="fn-src-daemon-rs-agent_prompt_wait_times_out_without_a_response-3895"></a>
- **`agent_prompt_wait_times_out_without_a_response`** ([L3895–L3903](../../../../src/hyprpilot/daemon.rs.html#3895)) — Automated test verifying: agent prompt wait times out without a response. Exercises: [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3341)
<a id="fn-src-daemon-rs-agent_prompt_wait_returns_a_response-3906"></a>
- **`agent_prompt_wait_returns_a_response`** ([L3906–L3915](../../../../src/hyprpilot/daemon.rs.html#3906)) — Automated test verifying: agent prompt wait returns a response. Exercises: [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-3341)
<a id="fn-src-daemon-rs-row-3917"></a>
- **`row`** ([L3917–L3927](../../../../src/hyprpilot/daemon.rs.html#3917)) — Automated test verifying: row. Exercises: *self-contained*
<a id="fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-3930"></a>
- **`history_for_model_drops_placeholders_and_alternates_roles`** ([L3930–L3952](../../../../src/hyprpilot/daemon.rs.html#3930)) — Automated test verifying: history for model drops placeholders and alternates roles. Exercises: [`history_for_model`](#fn-src-daemon-rs-history_for_model-3576)
<a id="fn-src-daemon-rs-agent_routing_uses_only_configured_loopback_providers-3955"></a>
- **`agent_routing_uses_only_configured_loopback_providers`** ([L3955–L3984](../../../../src/hyprpilot/daemon.rs.html#3955)) — Automated test verifying: agent routing uses only configured loopback providers. Exercises: [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1907)
<a id="fn-src-daemon-rs-config_mutating_commands_are_flagged-3987"></a>
- **`config_mutating_commands_are_flagged`** ([L3987–L3992](../../../../src/hyprpilot/daemon.rs.html#3987)) — Automated test verifying: config mutating commands are flagged. Exercises: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-281)
<a id="fn-src-daemon-rs-hello_without_replaceable_field_defaults_to_replaceable-3995"></a>
- **`hello_without_replaceable_field_defaults_to_replaceable`** ([L3995–L4005](../../../../src/hyprpilot/daemon.rs.html#3995)) — Automated test verifying: hello without replaceable field defaults to replaceable. Exercises: *self-contained*
<a id="fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-4008"></a>
- **`unforced_quit_from_a_stale_client_spares_a_shared_daemon`** ([L4008–L4037](../../../../src/hyprpilot/daemon.rs.html#4008)) — Automated test verifying: unforced quit from a stale client spares a shared daemon. Exercises: [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-451), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-804)
<a id="fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-4040"></a>
- **`tui_relaunch_restores_last_selected_conversation`** ([L4040–L4063](../../../../src/hyprpilot/daemon.rs.html#4040)) — Automated test verifying: tui relaunch restores last selected conversation. Exercises: [`DaemonCore::restore_client_view`](#fn-src-daemon-rs-daemoncore-restore_client_view-706), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-694), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-451)
<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-4066"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L4066–L4174](../../../../src/hyprpilot/daemon.rs.html#4066)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-694), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-618), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-682), [`DaemonCore::update_tool_trace`](#fn-src-daemon-rs-daemoncore-update_tool_trace-410), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-451)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-4177"></a>
- **`tool_tag_stream_filter_strips_split_chunks`** ([L4177–L4187](../../../../src/hyprpilot/daemon.rs.html#4177)) — Automated test verifying: tool tag stream filter strips split chunks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2331)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-4190"></a>
- **`tool_tag_stream_filter_strips_fenced_blocks`** ([L4190–L4200](../../../../src/hyprpilot/daemon.rs.html#4190)) — Automated test verifying: tool tag stream filter strips fenced blocks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2331)
<a id="fn-src-daemon-rs-empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop-4203"></a>
- **`empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop`** ([L4203–L4392](../../../../src/hyprpilot/daemon.rs.html#4203)) — Automated test verifying: empty turn and malformed tool call surface error instead of silent drop. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-451), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1942), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)
<a id="fn-src-daemon-rs-daemon_executes_native_openai_tool_call_end_to_end-4395"></a>
- **`daemon_executes_native_openai_tool_call_end_to_end`** ([L4395–L4583](../../../../src/hyprpilot/daemon.rs.html#4395)) — Automated test verifying: daemon executes native openai tool call end to end. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-451), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)
<a id="fn-src-daemon-rs-daemon_runs_more_than_eight_tool_steps_without_stopping-4586"></a>
- **`daemon_runs_more_than_eight_tool_steps_without_stopping`** ([L4586–L4766](../../../../src/hyprpilot/daemon.rs.html#4586)) — Automated test verifying: daemon runs more than eight tool steps without stopping. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-451), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)
<a id="fn-src-daemon-rs-read_full_http_request-4768"></a>
- **`read_full_http_request`** ([L4768–L4797](../../../../src/hyprpilot/daemon.rs.html#4768)) — Automated test verifying: read full http request. Exercises: *self-contained*
<a id="fn-src-daemon-rs-spawn_mock_provider-4799"></a>
- **`spawn_mock_provider`** ([L4799–L4850](../../../../src/hyprpilot/daemon.rs.html#4799)) — Automated test verifying: spawn mock provider. Exercises: *self-contained*
<a id="fn-src-daemon-rs-make_test_provider-4852"></a>
- **`make_test_provider`** ([L4852–L4871](../../../../src/hyprpilot/daemon.rs.html#4852)) — Automated test verifying: make test provider. Exercises: *self-contained*
<a id="fn-src-daemon-rs-run_failover_test_stream-4873"></a>
- **`run_failover_test_stream`** ([L4873–L4955](../../../../src/hyprpilot/daemon.rs.html#4873)) — Automated test verifying: run failover test stream. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-451), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2405)
<a id="fn-src-daemon-rs-auto_failover_retries_same_model_and_succeeds_without_switching-4958"></a>
- **`auto_failover_retries_same_model_and_succeeds_without_switching`** ([L4958–L5004](../../../../src/hyprpilot/daemon.rs.html#4958)) — Automated test verifying: auto failover retries same model and succeeds without switching. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_retries_same_model_then_switches_provider_mid_task-5007"></a>
- **`auto_failover_retries_same_model_then_switches_provider_mid_task`** ([L5007–L5055](../../../../src/hyprpilot/daemon.rs.html#5007)) — Automated test verifying: auto failover retries same model then switches provider mid task. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_respects_local_only_agent_routing-5058"></a>
- **`auto_failover_respects_local_only_agent_routing`** ([L5058–L5090](../../../../src/hyprpilot/daemon.rs.html#5058)) — Automated test verifying: auto failover respects local only agent routing. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_disabled_does_not_retry_or_switch-5093"></a>
- **`auto_failover_disabled_does_not_retry_or_switch`** ([L5093–L5118](../../../../src/hyprpilot/daemon.rs.html#5093)) — Automated test verifying: auto failover disabled does not retry or switch. Exercises: *self-contained*
<a id="fn-src-daemon-rs-auto_failover_handles_output_token_cutoff-5121"></a>
- **`auto_failover_handles_output_token_cutoff`** ([L5121–L5151](../../../../src/hyprpilot/daemon.rs.html#5121)) — Automated test verifying: auto failover handles output token cutoff. Exercises: *self-contained*
<a id="fn-src-daemon-rs-refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt-5154"></a>
- **`refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt`** ([L5154–L5218](../../../../src/hyprpilot/daemon.rs.html#5154)) — Automated test verifying: refresh user profile builds profile emits notice and injects into next prompt. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-451), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225)
<a id="fn-src-daemon-rs-daemon_select_conversation_stays_responsive_during_active_stream_and_prompt-5221"></a>
- **`daemon_select_conversation_stays_responsive_during_active_stream_and_prompt`** ([L5221–L5289](../../../../src/hyprpilot/daemon.rs.html#5221)) — Automated test verifying: daemon select conversation stays responsive during active stream and prompt. Exercises: [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-451), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1225)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (26 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L26](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-833)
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

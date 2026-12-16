# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 3373 | 20 | 52 | 13 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (3373 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

> Shared multi-chat session daemon (`hyprpilotd`) and client connector. Owns `HistoryDb`, `AppConfig`, `TuiConfig`, per-client viewports, and concurrent per-conversation Tokio streaming tasks. See `crate::manual::daemon_and_ipc` for wire schemas and sequence diagrams.

### Data Structures, Enums & Constants

- **`const BUILD_ID`** (`pub`, [L27–L27](../../../../src/hyprpilot/daemon.rs.html#27))
- **`const TELEMETRY_FLUSH_INTERVAL_SECS`** (`pub`, [L30–L30](../../../../src/hyprpilot/daemon.rs.html#30))
  - *Purpose*: How often `hyprpilotd` ships queued anonymous telemetry (in addition to the flush after each reply).
- **`const AGENT_PROMPT_TIMEOUT_SECS`** (`private`, [L31–L31](../../../../src/hyprpilot/daemon.rs.html#31))
- **`const MAX_DAEMON_LOG_BYTES`** (`private`, [L32–L32](../../../../src/hyprpilot/daemon.rs.html#32))
- **`enum ClientKind`** (`pub`, [L36–L39](../../../../src/hyprpilot/daemon.rs.html#36))
  - *Variants*: `Gui`, `Tui`
- **`struct WireMessage`** (`pub`, [L42–L49](../../../../src/hyprpilot/daemon.rs.html#42))
  - *Fields*: `role: String`, `content: String`, `model: Option<String>`, `stats: Option<ResponseStats>`
- **`struct WireConversation`** (`pub`, [L52–L63](../../../../src/hyprpilot/daemon.rs.html#52))
  - *Fields*: `id: i64`, `title: String`, `model: String`, `updated_at: String`, `pinned: bool`, `is_branch: bool`
- **`struct ActiveStreamSummary`** (`pub`, [L98–L102](../../../../src/hyprpilot/daemon.rs.html#98))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`
- **`struct GlobalState`** (`pub`, [L105–L128](../../../../src/hyprpilot/daemon.rs.html#105))
  - *Fields*: `active_provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `web_search_enabled: bool`, `smart_context: bool`, `pending_agent_prompt: Option<crate::agent::AgentPromptRequest>`, `providers: Vec<(String, String, String)>`, `models: Vec<String>`, `tui_config: TuiConfig`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `status: String`
- **`struct ConversationView`** (`pub`, [L131–L138](../../../../src/hyprpilot/daemon.rs.html#131))
  - *Fields*: `conversation_id: Option<i64>`, `title: String`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_model: Option<String>`, `streaming_reply: String`
- **`enum DaemonCmd`** (`pub`, [L142–L258](../../../../src/hyprpilot/daemon.rs.html#142))
  - *Variants*: `Handshake`, `GetState`, `SelectConversation`, `SendPrompt`, `RegenerateLast`, `StopStream`, `BranchFrom`, `DeleteConversation`, `SearchConversations`, `RenameConversation`, `SetConversationPinned`, `SelectProvider`, `SelectModel`, `FetchModels`, `ToggleLinuxQuick`, `SetLinuxQuick`, `ToggleAgentMode`, `SetAgentMode`, `ToggleWebSearch`, `SetWebSearch`, `RespondAgentPrompt`, `SetActivePortal`, `FetchModelsForProvider`, `SetPreviewSide`
- **`enum DaemonEvent`** (`pub`, [L291–L331](../../../../src/hyprpilot/daemon.rs.html#291))
  - *Variants*: `Hello`, `GlobalSnapshot`, `ConversationSync`, `StreamStarted`, `StreamDelta`, `StreamFinished`, `SearchResults`, `Shutdown`, `Disconnected`
- **`struct ActiveStream`** (`private`, [L333–L340](../../../../src/hyprpilot/daemon.rs.html#333))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`, `accumulated_reply: String`, `is_regenerate: bool`, `abort_tx: Option<oneshot::Sender<()>>`
- **`struct ClientSlot`** (`private`, [L342–L347](../../../../src/hyprpilot/daemon.rs.html#342))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`, `kind: Option<ClientKind>`
- **`struct DaemonCore`** (`private`, [L349–L367](../../../../src/hyprpilot/daemon.rs.html#349))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`, `next_agent_prompt_id: u64`, `last_tui_conversation_id: Option<i64>`, `pending_agent_prompts: Vec<(`, `crate: :agent::AgentPromptRequest`, `oneshot: :Sender<(bool, Option<String>)>`, `persist_config: bool`, `last_client_kind: Option<ClientKind>`, `telemetry: Arc<crate::telemetry::TelemetryClient>`
- **`struct LockFileGuard`** (`private`, [L648–L651](../../../../src/hyprpilot/daemon.rs.html#648))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`enum FilterTagState`** (`private`, [L1893–L1898](../../../../src/hyprpilot/daemon.rs.html#1893))
  - *Variants*: `Outside`, `XmlToolTag`, `FencedToolTag`
- **`struct ToolTagStreamFilter`** (`private`, [L1901–L1904](../../../../src/hyprpilot/daemon.rs.html#1901))
  - *Fields*: `state: FilterTagState`, `buf: String`
- **`enum AgentPromptWait`** (`private`, [L2575–L2580](../../../../src/hyprpilot/daemon.rs.html#2575))
  - *Variants*: `Response`, `ResponderDropped`, `TimedOut`, `Aborted`
- **`struct DaemonHandle`** (`pub`, [L2781–L2783](../../../../src/hyprpilot/daemon.rs.html#2781))
  - *Fields*: `tx: mpsc::UnboundedSender<DaemonCmd>`

### Functions & Methods (with Call Graph)

<a id="fn-src-daemon-rs-wireconversation-from-66"></a>

#### `WireConversation::from` — `private` ([L66–L76](../../../../src/hyprpilot/daemon.rs.html#66))

```rust,ignore
fn from(c: ConversationSummary) -> Self
```

- **What it does**: Executes `from` on `WireConversation`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-wire_messages_from_db-80"></a>

#### `wire_messages_from_db` — `pub` ([L80–L95](../../../../src/hyprpilot/daemon.rs.html#80))

```rust,ignore
pub fn wire_messages_from_db(msgs: Vec<ChatMessage>) -> Vec<WireMessage>
```

- **What it does**: Converts stored messages into wire messages, decoding per-response stats.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-548), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2723)

<a id="fn-src-daemon-rs-daemoncmd-mutates_config-262"></a>

#### `DaemonCmd::mutates_config` — `private` ([L262–L286](../../../../src/hyprpilot/daemon.rs.html#262))

```rust,ignore
fn mutates_config(&self) -> bool
```

- **What it does**: Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100), [`[test] config_mutating_commands_are_flagged`](#fn-src-daemon-rs-config_mutating_commands_are_flagged-3185)

<a id="fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-371"></a>

#### `DaemonCore::refresh_configs_from_disk` — `private` ([L371–L381](../../../../src/hyprpilot/daemon.rs.html#371))

```rust,ignore
fn refresh_configs_from_disk(&mut self)
```

- **What it does**: Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-495), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-448)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1043), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1654), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1799)

<a id="fn-src-daemon-rs-daemoncore-save_app_config-383"></a>

#### `DaemonCore::save_app_config` — `private` ([L383–L387](../../../../src/hyprpilot/daemon.rs.html#383))

```rust,ignore
fn save_app_config(&self)
```

- **What it does**: Persists configuration/state for `save app config` on `DaemonCore`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-558)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1043), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100)

<a id="fn-src-daemon-rs-daemoncore-save_tui_config-389"></a>

#### `DaemonCore::save_tui_config` — `private` ([L389–L393](../../../../src/hyprpilot/daemon.rs.html#389))

```rust,ignore
fn save_tui_config(&self)
```

- **What it does**: Persists configuration/state for `save tui config` on `DaemonCore`; calls `TuiConfig::save`.
- **Calls**: [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-484)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100)

<a id="fn-src-daemon-rs-daemoncore-new-395"></a>

#### `DaemonCore::new` — `private` ([L395–L427](../../../../src/hyprpilot/daemon.rs.html#395))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`; calls `AppConfig::ensure_telemetry_install_id`, `AppConfig::save`.
- **Calls**: [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-578), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-558)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-3206), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3238), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-3264)

<a id="fn-src-daemon-rs-daemoncore-record_telemetry-429"></a>

#### `DaemonCore::record_telemetry` — `private` ([L429–L433](../../../../src/hyprpilot/daemon.rs.html#429))

```rust,ignore
fn record_telemetry(&self, event: &str, props: BTreeMap<String, String>)
```

- **What it does**: Executes `record telemetry` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1654), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2051)

<a id="fn-src-daemon-rs-daemoncore-telemetry_flush_target-435"></a>

#### `DaemonCore::telemetry_flush_target` — `private` ([L435–L461](../../../../src/hyprpilot/daemon.rs.html#435))

```rust,ignore
fn telemetry_flush_target( &self, ) -> Option<( Arc<crate::telemetry::TelemetryClient>, String, String, &'static str, )>
```

- **What it does**: Executes `telemetry flush target` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2051)

<a id="fn-src-daemon-rs-daemoncore-global_state-463"></a>

#### `DaemonCore::global_state` — `private` ([L463–L546](../../../../src/hyprpilot/daemon.rs.html#463))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-277)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-604), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-548"></a>

#### `DaemonCore::conversation_view` — `private` ([L548–L598](../../../../src/hyprpilot/daemon.rs.html#548))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `wire_messages_from_db`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`wire_messages_from_db`](#fn-src-daemon-rs-wire_messages_from_db-80)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1654), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-3264)

<a id="fn-src-daemon-rs-daemoncore-broadcast-600"></a>

#### `DaemonCore::broadcast` — `private` ([L600–L602](../../../../src/hyprpilot/daemon.rs.html#600))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-604), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-736), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1654), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1799), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2051)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-604"></a>

#### `DaemonCore::broadcast_global` — `private` ([L604–L607](../../../../src/hyprpilot/daemon.rs.html#604))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-463), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-600)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1043), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1654), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1799), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2051), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2601)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-609"></a>

#### `DaemonCore::send_to_client` — `private` ([L609–L619](../../../../src/hyprpilot/daemon.rs.html#609))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1654), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-3264)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-621"></a>

#### `DaemonCore::set_client_view` — `private` ([L621–L631](../../../../src/hyprpilot/daemon.rs.html#621))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1654), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3238), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-3264)

<a id="fn-src-daemon-rs-daemoncore-restore_client_view-633"></a>

#### `DaemonCore::restore_client_view` — `private` ([L633–L645](../../../../src/hyprpilot/daemon.rs.html#633))

```rust,ignore
fn restore_client_view(&mut self, client_id: u64, kind: ClientKind) -> Option<i64>
```

- **What it does**: Executes `restore client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100), [`[test] tui_relaunch_restores_last_selected_conversation`](#fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3238)

<a id="fn-src-daemon-rs-lockfileguard-drop-654"></a>

#### `LockFileGuard::drop` — `private` ([L654–L659](../../../../src/hyprpilot/daemon.rs.html#654))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-662"></a>

#### `pid_is_alive` — `private` ([L662–L688](../../../../src/hyprpilot/daemon.rs.html#662))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-690)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-690"></a>

#### `try_acquire_pid_lock` — `private` ([L690–L722](../../../../src/hyprpilot/daemon.rs.html#690))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-662)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2819)

<a id="fn-src-daemon-rs-ensure_private_dir-724"></a>

#### `ensure_private_dir` — `private` ([L724–L728](../../../../src/hyprpilot/daemon.rs.html#724))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2819)

<a id="fn-src-daemon-rs-quit_allowed-731"></a>

#### `quit_allowed` — `private` ([L731–L734](../../../../src/hyprpilot/daemon.rs.html#731))

```rust,ignore
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool
```

- **What it does**: Whether an unforced `DaemonCmd::QuitDaemon` from `requester` may stop the daemon.
- **Calls**: [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-2802)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-3206)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-736"></a>

#### `trigger_daemon_shutdown` — `private` ([L736–L758](../../../../src/hyprpilot/daemon.rs.html#736))

```rust,ignore
fn trigger_daemon_shutdown(core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path)
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-600), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760)

<a id="fn-src-daemon-rs-run_daemon-760"></a>

#### `run_daemon` — `pub` ([L760–L1020](../../../../src/hyprpilot/daemon.rs.html#760))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `AppConfig::active_provider`, `DaemonCore::record_telemetry`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-429), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-371), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-604), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-435), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-362), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-724), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-690), [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-2802), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-548), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-474), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-395), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1022), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-736), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-731), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-1022"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L1022–L1041](../../../../src/hyprpilot/daemon.rs.html#1022))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `AuthMode::requires_token`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1043)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-1043"></a>

#### `spawn_daemon_fetch` — `private` ([L1043–L1098](../../../../src/hyprpilot/daemon.rs.html#1043))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::save_app_config`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-604), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-371), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-383), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1022), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100)

<a id="fn-src-daemon-rs-handle_daemon_cmd-1100"></a>

#### `handle_daemon_cmd` — `private` ([L1100–L1617](../../../../src/hyprpilot/daemon.rs.html#1100))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCmd::mutates_config`, `DaemonCore::global_state`, `DaemonCore::restore_client_view`, `DaemonCore::conversation_view`.
- **Calls**: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-262), [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-463), [`DaemonCore::restore_client_view`](#fn-src-daemon-rs-daemoncore-restore_client_view-633), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-548), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-609), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-621), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::branch_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-branch_conversation-356), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-604), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-380), [`HistoryDb::list_conversations_paged`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations_paged-284), [`HistoryDb::rename_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-rename_conversation-198), [`HistoryDb::set_conversation_pinned`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-set_conversation_pinned-210), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-383), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-371), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566), [`DaemonCore::save_tui_config`](#fn-src-daemon-rs-daemoncore-save_tui_config-389), [`TuiConfig::current_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-current_layout-410), [`TuiConfig::apply_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-apply_layout-418), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-429), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1654), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1799), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-1022), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1043), [`TuiConfig::normalize_layout_name`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-401), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760)

<a id="fn-src-daemon-rs-resolve_prompt_provider-1619"></a>

#### `resolve_prompt_provider` — `private` ([L1619–L1652](../../../../src/hyprpilot/daemon.rs.html#1619))

```rust,ignore
fn resolve_prompt_provider( config: &AppConfig, ) -> Result<crate::storage::config::ProviderProfile, String>
```

- **What it does**: Executes `resolve prompt provider`; calls `ProviderProfile::is_loopback_endpoint`, `ProviderProfile::is_configured`, `AppConfig::active_provider`.
- **Calls**: [`ProviderProfile::is_loopback_endpoint`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_loopback_endpoint-70), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1654), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1799), [`[test] agent_routing_uses_only_configured_loopback_providers`](#fn-src-daemon-rs-agent_routing_uses_only_configured_loopback_providers-3153)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-1654"></a>

#### `start_prompt_in_daemon` — `private` ([L1654–L1797](../../../../src/hyprpilot/daemon.rs.html#1654))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`, `DaemonCore::record_telemetry`, `HistoryDb::get_conversation`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-371), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-604), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-429), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-218), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-621), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-548), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-609), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-600), [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1619), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-620), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2765), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2051)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100)

<a id="fn-src-daemon-rs-regenerate_in_daemon-1799"></a>

#### `regenerate_in_daemon` — `private` ([L1799–L1890](../../../../src/hyprpilot/daemon.rs.html#1799))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-371), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-604), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-600), [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1619), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2765), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2051)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1100)

<a id="fn-src-daemon-rs-tooltagstreamfilter-find_ci-1907"></a>

#### `ToolTagStreamFilter::find_ci` — `private` ([L1907–L1920](../../../../src/hyprpilot/daemon.rs.html#1907))

```rust,ignore
fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize>
```

- **What it does**: Executes `find ci` on `ToolTagStreamFilter`; calls `nb_or_empty`.
- **Calls**: [`nb_or_empty`](#fn-src-daemon-rs-nb_or_empty-2038)
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-pending_open_prefix_len-1922"></a>

#### `ToolTagStreamFilter::pending_open_prefix_len` — `private` ([L1922–L1950](../../../../src/hyprpilot/daemon.rs.html#1922))

```rust,ignore
fn pending_open_prefix_len(buf: &str) -> Option<usize>
```

- **What it does**: Executes `pending open prefix len` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-push-1952"></a>

#### `ToolTagStreamFilter::push` — `private` ([L1952–L2026](../../../../src/hyprpilot/daemon.rs.html#1952))

```rust,ignore
fn push(&mut self, chunk: &str) -> String
```

- **What it does**: Executes `push` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-finish-2028"></a>

#### `ToolTagStreamFilter::finish` — `private` ([L2028–L2035](../../../../src/hyprpilot/daemon.rs.html#2028))

```rust,ignore
fn finish(&mut self) -> String
```

- **What it does**: Executes `finish` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2051), [`[test] tool_tag_stream_filter_strips_split_chunks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-3349), [`[test] tool_tag_stream_filter_strips_fenced_blocks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-3362), [`render_markdown_lines_cached`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached-16)

<a id="fn-src-daemon-rs-nb_or_empty-2038"></a>

#### `nb_or_empty` — `private` ([L2038–L2040](../../../../src/hyprpilot/daemon.rs.html#2038))

```rust,ignore
fn nb_or_empty(b: &[u8]) -> &[u8]
```

- **What it does**: Executes `nb or empty`.
- **Calls**: *none (leaf)*
- **Called by**: [`ToolTagStreamFilter::find_ci`](#fn-src-daemon-rs-tooltagstreamfilter-find_ci-1907)

<a id="fn-src-daemon-rs-default_search_limit-2042"></a>

#### `default_search_limit` — `private` ([L2042–L2044](../../../../src/hyprpilot/daemon.rs.html#2042))

```rust,ignore
fn default_search_limit() -> usize
```

- **What it does**: Executes `default search limit`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true_flag-2046"></a>

#### `default_true_flag` — `private` ([L2046–L2048](../../../../src/hyprpilot/daemon.rs.html#2046))

```rust,ignore
fn default_true_flag() -> bool
```

- **What it does**: Executes `default true flag`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-spawn_stream_task-2051"></a>

#### `spawn_stream_task` — `private` ([L2051–L2560](../../../../src/hyprpilot/daemon.rs.html#2051))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `DaemonCore::broadcast_global`, `ToolTagStreamFilter::finish`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-600), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-604), [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2028), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-429), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-266), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-435), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-2562), [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-2582), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2601), [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1654), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1799)

<a id="fn-src-daemon-rs-resolve_conv_title-2562"></a>

#### `resolve_conv_title` — `private` ([L2562–L2573](../../../../src/hyprpilot/daemon.rs.html#2562))

```rust,ignore
fn resolve_conv_title(core: &DaemonCore, conv_id: i64) -> String
```

- **What it does**: Executes `resolve conv title`; calls `HistoryDb::get_conversation`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2051), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2601)

<a id="fn-src-daemon-rs-wait_for_agent_prompt-2582"></a>

#### `wait_for_agent_prompt` — `private` ([L2582–L2597](../../../../src/hyprpilot/daemon.rs.html#2582))

```rust,ignore
async fn wait_for_agent_prompt<T>( abort_rx: &mut oneshot::Receiver<()>, response_rx: oneshot::Receiver<T>, timeout: Duration, ) -> AgentPromptWait<T>
```

- **What it does**: Executes `wait for agent prompt`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2051), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2601), [`[test] agent_prompt_wait_times_out_without_a_response`](#fn-src-daemon-rs-agent_prompt_wait_times_out_without_a_response-3102), [`[test] agent_prompt_wait_returns_a_response`](#fn-src-daemon-rs-agent_prompt_wait_returns_a_response-3113)

<a id="fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2601"></a>

#### `run_agent_tool_with_ssh_prompt` — `private` ([L2601–L2760](../../../../src/hyprpilot/daemon.rs.html#2601))

```rust,ignore
async fn run_agent_tool_with_ssh_prompt( st: &Arc<Mutex<DaemonCore>>, conv_id: i64, call: &crate::agent::ToolCall, summary: &str, abort_rx: &mut oneshot::Receiver<()>, stopped_early: &mut bool, ) -> (&'static str, String, String)
```

- **What it does**: Runs a single agent tool call, transparently pausing for an interactive SSH password prompt (up to 3 attempts) if a remote host rejects passwordless (`BatchMode=yes`) authentication.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-604), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-2562), [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-2582)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-2051)

<a id="fn-src-daemon-rs-history_for_model-2765"></a>

#### `history_for_model` — `private` ([L2765–L2778](../../../../src/hyprpilot/daemon.rs.html#2765))

```rust,ignore
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage>
```

- **What it does**: Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]` placeholders and empty turns, then merges consecutive same-role turns (left behind by failed or stopped requests) so every provider receives a strictly alternating conversation.
- **Calls**: [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1654), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1799), [`[test] history_for_model_drops_placeholders_and_alternates_roles`](#fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-3137)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-2786"></a>

#### `DaemonHandle::from_sender` — `pub` ([L2786–L2788](../../../../src/hyprpilot/daemon.rs.html#2786))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-9408)

<a id="fn-src-daemon-rs-daemonhandle-send-2790"></a>

#### `DaemonHandle::send` — `pub` ([L2790–L2792](../../../../src/hyprpilot/daemon.rs.html#2790))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true-2795"></a>

#### `default_true` — `private` ([L2795–L2797](../../../../src/hyprpilot/daemon.rs.html#2795))

```rust,ignore
fn default_true() -> bool
```

- **What it does**: Executes `default true`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-daemon_binary_replaced-2802"></a>

#### `daemon_binary_replaced` — `private` ([L2802–L2817](../../../../src/hyprpilot/daemon.rs.html#2802))

```rust,ignore
fn daemon_binary_replaced() -> bool
```

- **What it does**: True when the running daemon's executable was replaced or removed on disk since startup (an upgrade), so a newer client may restart it even while it is busy. The first call records the binary's identity.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-731), [`run_daemon`](#fn-src-daemon-rs-run_daemon-760)

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-2819"></a>

#### `connect_or_spawn_daemon` — `pub` ([L2819–L2906](../../../../src/hyprpilot/daemon.rs.html#2819))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-362), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-724), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2929), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-690), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-3029)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1274), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-878), [`TuiClient::poll_connection`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1233)

<a id="fn-src-daemon-rs-read_line_unbuffered-2909"></a>

#### `read_line_unbuffered` — `private` ([L2909–L2927](../../../../src/hyprpilot/daemon.rs.html#2909))

```rust,ignore
fn read_line_unbuffered(stream: &mut LocalStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `LocalStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2929), [`stop_running_daemon_for_upgrade`](#fn-src-daemon-rs-stop_running_daemon_for_upgrade-2973)

<a id="fn-src-daemon-rs-try_connect_matching_build-2929"></a>

#### `try_connect_matching_build` — `private` ([L2929–L2969](../../../../src/hyprpilot/daemon.rs.html#2929))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<LocalStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-2909)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2819)

<a id="fn-src-daemon-rs-stop_running_daemon_for_upgrade-2973"></a>

#### `stop_running_daemon_for_upgrade` — `pub` ([L2973–L2993](../../../../src/hyprpilot/daemon.rs.html#2973))

```rust,ignore
pub fn stop_running_daemon_for_upgrade()
```

- **What it does**: Asks a running `hyprpilotd` instance to checkpoint and shut down so a newly updated daemon binary can launch cleanly on next connect or restart. Best-effort and never blocks long.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-362), [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-2909)
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-143), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-9158)

<a id="fn-src-daemon-rs-open_daemon_log-2995"></a>

#### `open_daemon_log` — `private` ([L2995–L3022](../../../../src/hyprpilot/daemon.rs.html#2995))

```rust,ignore
fn open_daemon_log(dir: &Path) -> Result<fs::File>
```

- **What it does**: Opens modal/resource for `open daemon log`.
- **Calls**: *none (leaf)*
- **Called by**: [`daemon_log_stderr`](#fn-src-daemon-rs-daemon_log_stderr-3024), [`[test] daemon_log_is_private_and_rotates_above_the_size_limit`](#fn-src-daemon-rs-daemon_log_is_private_and_rotates_above_the_size_limit-3063)

<a id="fn-src-daemon-rs-daemon_log_stderr-3024"></a>

#### `daemon_log_stderr` — `private` ([L3024–L3027](../../../../src/hyprpilot/daemon.rs.html#3024))

```rust,ignore
fn daemon_log_stderr() -> Result<Stdio>
```

- **What it does**: Executes `daemon log stderr`; calls `open_daemon_log`, `state_dir`.
- **Calls**: [`open_daemon_log`](#fn-src-daemon-rs-open_daemon_log-2995), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-346)
- **Called by**: [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-3029)

<a id="fn-src-daemon-rs-spawn_daemon_process-3029"></a>

#### `spawn_daemon_process` — `private` ([L3029–L3055](../../../../src/hyprpilot/daemon.rs.html#3029))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`; calls `daemon_log_stderr`.
- **Calls**: [`daemon_log_stderr`](#fn-src-daemon-rs-daemon_log_stderr-3024)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2819)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-daemon_log_is_private_and_rotates_above_the_size_limit-3063"></a>
- **`daemon_log_is_private_and_rotates_above_the_size_limit`** ([L3063–L3099](../../../../src/hyprpilot/daemon.rs.html#3063)) — Automated test verifying: daemon log is private and rotates above the size limit. Exercises: [`open_daemon_log`](#fn-src-daemon-rs-open_daemon_log-2995)
<a id="fn-src-daemon-rs-agent_prompt_wait_times_out_without_a_response-3102"></a>
- **`agent_prompt_wait_times_out_without_a_response`** ([L3102–L3110](../../../../src/hyprpilot/daemon.rs.html#3102)) — Automated test verifying: agent prompt wait times out without a response. Exercises: [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-2582)
<a id="fn-src-daemon-rs-agent_prompt_wait_returns_a_response-3113"></a>
- **`agent_prompt_wait_returns_a_response`** ([L3113–L3122](../../../../src/hyprpilot/daemon.rs.html#3113)) — Automated test verifying: agent prompt wait returns a response. Exercises: [`wait_for_agent_prompt`](#fn-src-daemon-rs-wait_for_agent_prompt-2582)
<a id="fn-src-daemon-rs-row-3124"></a>
- **`row`** ([L3124–L3134](../../../../src/hyprpilot/daemon.rs.html#3124)) — Automated test verifying: row. Exercises: *self-contained*
<a id="fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-3137"></a>
- **`history_for_model_drops_placeholders_and_alternates_roles`** ([L3137–L3150](../../../../src/hyprpilot/daemon.rs.html#3137)) — Automated test verifying: history for model drops placeholders and alternates roles. Exercises: [`history_for_model`](#fn-src-daemon-rs-history_for_model-2765)
<a id="fn-src-daemon-rs-agent_routing_uses_only_configured_loopback_providers-3153"></a>
- **`agent_routing_uses_only_configured_loopback_providers`** ([L3153–L3182](../../../../src/hyprpilot/daemon.rs.html#3153)) — Automated test verifying: agent routing uses only configured loopback providers. Exercises: [`resolve_prompt_provider`](#fn-src-daemon-rs-resolve_prompt_provider-1619)
<a id="fn-src-daemon-rs-config_mutating_commands_are_flagged-3185"></a>
- **`config_mutating_commands_are_flagged`** ([L3185–L3190](../../../../src/hyprpilot/daemon.rs.html#3185)) — Automated test verifying: config mutating commands are flagged. Exercises: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-262)
<a id="fn-src-daemon-rs-hello_without_replaceable_field_defaults_to_replaceable-3193"></a>
- **`hello_without_replaceable_field_defaults_to_replaceable`** ([L3193–L3203](../../../../src/hyprpilot/daemon.rs.html#3193)) — Automated test verifying: hello without replaceable field defaults to replaceable. Exercises: *self-contained*
<a id="fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-3206"></a>
- **`unforced_quit_from_a_stale_client_spares_a_shared_daemon`** ([L3206–L3235](../../../../src/hyprpilot/daemon.rs.html#3206)) — Automated test verifying: unforced quit from a stale client spares a shared daemon. Exercises: [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-395), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-731)
<a id="fn-src-daemon-rs-tui_relaunch_restores_last_selected_conversation-3238"></a>
- **`tui_relaunch_restores_last_selected_conversation`** ([L3238–L3261](../../../../src/hyprpilot/daemon.rs.html#3238)) — Automated test verifying: tui relaunch restores last selected conversation. Exercises: [`DaemonCore::restore_client_view`](#fn-src-daemon-rs-daemoncore-restore_client_view-633), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-621), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-395)
<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-3264"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L3264–L3346](../../../../src/hyprpilot/daemon.rs.html#3264)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-621), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-548), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-609), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-395)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-3349"></a>
- **`tool_tag_stream_filter_strips_split_chunks`** ([L3349–L3359](../../../../src/hyprpilot/daemon.rs.html#3349)) — Automated test verifying: tool tag stream filter strips split chunks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2028)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-3362"></a>
- **`tool_tag_stream_filter_strips_fenced_blocks`** ([L3362–L3372](../../../../src/hyprpilot/daemon.rs.html#3362)) — Automated test verifying: tool tag stream filter strips fenced blocks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-2028)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (26 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L26](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-760)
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

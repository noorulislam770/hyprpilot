# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 3003 | 17 | 47 | 8 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (3003 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

> Shared multi-chat session daemon (`hyprpilotd`) and client connector. Owns `HistoryDb`, `AppConfig`, `TuiConfig`, per-client viewports, and concurrent per-conversation Tokio streaming tasks. See `crate::manual::daemon_and_ipc` for wire schemas and sequence diagrams.

### Data Structures, Enums & Constants

- **`const BUILD_ID`** (`pub`, [L29–L29](../../../../src/hyprpilot/daemon.rs.html#29))
- **`const TELEMETRY_FLUSH_INTERVAL_SECS`** (`pub`, [L32–L32](../../../../src/hyprpilot/daemon.rs.html#32))
  - *Purpose*: How often `hyprpilotd` ships queued anonymous telemetry (in addition to the flush after each reply).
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
- **`struct ClientSlot`** (`private`, [L342–L346](../../../../src/hyprpilot/daemon.rs.html#342))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`
- **`struct DaemonCore`** (`private`, [L348–L365](../../../../src/hyprpilot/daemon.rs.html#348))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`, `next_agent_prompt_id: u64`, `pending_agent_prompts: Vec<(`, `crate: :agent::AgentPromptRequest`, `oneshot: :Sender<(bool, Option<String>)>`, `persist_config: bool`, `last_client_kind: Option<ClientKind>`, `telemetry: Arc<crate::telemetry::TelemetryClient>`
- **`struct LockFileGuard`** (`private`, [L617–L620](../../../../src/hyprpilot/daemon.rs.html#617))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`enum FilterTagState`** (`private`, [L1780–L1785](../../../../src/hyprpilot/daemon.rs.html#1780))
  - *Variants*: `Outside`, `XmlToolTag`, `FencedToolTag`
- **`struct ToolTagStreamFilter`** (`private`, [L1788–L1791](../../../../src/hyprpilot/daemon.rs.html#1788))
  - *Fields*: `state: FilterTagState`, `buf: String`
- **`struct DaemonHandle`** (`pub`, [L2581–L2583](../../../../src/hyprpilot/daemon.rs.html#2581))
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
- **Called by**: [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-537), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2725)

<a id="fn-src-daemon-rs-daemoncmd-mutates_config-262"></a>

#### `DaemonCmd::mutates_config` — `private` ([L262–L286](../../../../src/hyprpilot/daemon.rs.html#262))

```rust,ignore
fn mutates_config(&self) -> bool
```

- **What it does**: Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055), [`[test] config_mutating_commands_are_flagged`](#fn-src-daemon-rs-config_mutating_commands_are_flagged-2857)

<a id="fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-369"></a>

#### `DaemonCore::refresh_configs_from_disk` — `private` ([L369–L379](../../../../src/hyprpilot/daemon.rs.html#369))

```rust,ignore
fn refresh_configs_from_disk(&mut self)
```

- **What it does**: Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-475), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-428)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1003), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1566), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1702)

<a id="fn-src-daemon-rs-daemoncore-save_app_config-381"></a>

#### `DaemonCore::save_app_config` — `private` ([L381–L385](../../../../src/hyprpilot/daemon.rs.html#381))

```rust,ignore
fn save_app_config(&self)
```

- **What it does**: Persists configuration/state for `save app config` on `DaemonCore`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-538)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1003), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055)

<a id="fn-src-daemon-rs-daemoncore-save_tui_config-387"></a>

#### `DaemonCore::save_tui_config` — `private` ([L387–L391](../../../../src/hyprpilot/daemon.rs.html#387))

```rust,ignore
fn save_tui_config(&self)
```

- **What it does**: Persists configuration/state for `save tui config` on `DaemonCore`; calls `TuiConfig::save`.
- **Calls**: [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-464)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055)

<a id="fn-src-daemon-rs-daemoncore-new-393"></a>

#### `DaemonCore::new` — `private` ([L393–L424](../../../../src/hyprpilot/daemon.rs.html#393))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`; calls `AppConfig::ensure_telemetry_install_id`, `AppConfig::save`.
- **Calls**: [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-558), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-538)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2872), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2896)

<a id="fn-src-daemon-rs-daemoncore-record_telemetry-426"></a>

#### `DaemonCore::record_telemetry` — `private` ([L426–L430](../../../../src/hyprpilot/daemon.rs.html#426))

```rust,ignore
fn record_telemetry(&self, event: &str, props: BTreeMap<String, String>)
```

- **What it does**: Executes `record telemetry` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1566), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1938)

<a id="fn-src-daemon-rs-daemoncore-telemetry_flush_target-432"></a>

#### `DaemonCore::telemetry_flush_target` — `private` ([L432–L453](../../../../src/hyprpilot/daemon.rs.html#432))

```rust,ignore
fn telemetry_flush_target( &self, ) -> Option<(Arc<crate::telemetry::TelemetryClient>, String, String, &'static str)>
```

- **What it does**: Executes `telemetry flush target` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1938)

<a id="fn-src-daemon-rs-daemoncore-global_state-455"></a>

#### `DaemonCore::global_state` — `private` ([L455–L535](../../../../src/hyprpilot/daemon.rs.html#455))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-546), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-277)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-593), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-537"></a>

#### `DaemonCore::conversation_view` — `private` ([L537–L587](../../../../src/hyprpilot/daemon.rs.html#537))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `wire_messages_from_db`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`wire_messages_from_db`](#fn-src-daemon-rs-wire_messages_from_db-80)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1566), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2896)

<a id="fn-src-daemon-rs-daemoncore-broadcast-589"></a>

#### `DaemonCore::broadcast` — `private` ([L589–L591](../../../../src/hyprpilot/daemon.rs.html#589))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-593), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-705), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1566), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1702), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1938)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-593"></a>

#### `DaemonCore::broadcast_global` — `private` ([L593–L596](../../../../src/hyprpilot/daemon.rs.html#593))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-455), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-589)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1003), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1566), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1702), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1938), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2434)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-598"></a>

#### `DaemonCore::send_to_client` — `private` ([L598–L608](../../../../src/hyprpilot/daemon.rs.html#598))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1566), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2896)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-610"></a>

#### `DaemonCore::set_client_view` — `private` ([L610–L614](../../../../src/hyprpilot/daemon.rs.html#610))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1566), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2896)

<a id="fn-src-daemon-rs-lockfileguard-drop-623"></a>

#### `LockFileGuard::drop` — `private` ([L623–L628](../../../../src/hyprpilot/daemon.rs.html#623))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-631"></a>

#### `pid_is_alive` — `private` ([L631–L657](../../../../src/hyprpilot/daemon.rs.html#631))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-659)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-659"></a>

#### `try_acquire_pid_lock` — `private` ([L659–L691](../../../../src/hyprpilot/daemon.rs.html#659))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-631)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2619)

<a id="fn-src-daemon-rs-ensure_private_dir-693"></a>

#### `ensure_private_dir` — `private` ([L693–L697](../../../../src/hyprpilot/daemon.rs.html#693))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2619)

<a id="fn-src-daemon-rs-quit_allowed-700"></a>

#### `quit_allowed` — `private` ([L700–L703](../../../../src/hyprpilot/daemon.rs.html#700))

```rust,ignore
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool
```

- **What it does**: Whether an unforced `DaemonCmd::QuitDaemon` from `requester` may stop the daemon.
- **Calls**: [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-2602)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2872)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-705"></a>

#### `trigger_daemon_shutdown` — `private` ([L705–L731](../../../../src/hyprpilot/daemon.rs.html#705))

```rust,ignore
fn trigger_daemon_shutdown( core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path, )
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-589), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733)

<a id="fn-src-daemon-rs-run_daemon-733"></a>

#### `run_daemon` — `pub` ([L733–L980](../../../../src/hyprpilot/daemon.rs.html#733))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `AppConfig::active_provider`, `DaemonCore::record_telemetry`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::broadcast_global`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-546), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-426), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-369), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-593), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-169), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-432), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-343), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-693), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-659), [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-2602), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-528), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-454), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-393), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-982), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-705), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-700), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-982"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L982–L1001](../../../../src/hyprpilot/daemon.rs.html#982))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `AuthMode::requires_token`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-546), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1003)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-1003"></a>

#### `spawn_daemon_fetch` — `private` ([L1003–L1053](../../../../src/hyprpilot/daemon.rs.html#1003))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::save_app_config`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-593), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-369), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-381), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-982), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055)

<a id="fn-src-daemon-rs-handle_daemon_cmd-1055"></a>

#### `handle_daemon_cmd` — `private` ([L1055–L1564](../../../../src/hyprpilot/daemon.rs.html#1055))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCmd::mutates_config`, `DaemonCore::global_state`, `DaemonCore::conversation_view`, `DaemonCore::send_to_client`.
- **Calls**: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-262), [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-455), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-537), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-598), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-610), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::branch_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-branch_conversation-356), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-593), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-380), [`HistoryDb::list_conversations_paged`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations_paged-284), [`HistoryDb::rename_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-rename_conversation-198), [`HistoryDb::set_conversation_pinned`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-set_conversation_pinned-210), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-381), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-369), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-546), [`DaemonCore::save_tui_config`](#fn-src-daemon-rs-daemoncore-save_tui_config-387), [`TuiConfig::current_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-current_layout-390), [`TuiConfig::apply_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-apply_layout-398), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-426), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1566), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1702), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-982), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-1003), [`TuiConfig::normalize_layout_name`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-382), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-1566"></a>

#### `start_prompt_in_daemon` — `private` ([L1566–L1700](../../../../src/hyprpilot/daemon.rs.html#1566))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `DaemonCore::broadcast_global`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-369), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-546), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-593), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-426), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-218), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-610), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-537), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-598), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-589), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-620), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2565), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1938)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055)

<a id="fn-src-daemon-rs-regenerate_in_daemon-1702"></a>

#### `regenerate_in_daemon` — `private` ([L1702–L1777](../../../../src/hyprpilot/daemon.rs.html#1702))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-369), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-546), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-328), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-593), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-589), [`history_for_model`](#fn-src-daemon-rs-history_for_model-2565), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1938)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-1055)

<a id="fn-src-daemon-rs-tooltagstreamfilter-find_ci-1794"></a>

#### `ToolTagStreamFilter::find_ci` — `private` ([L1794–L1807](../../../../src/hyprpilot/daemon.rs.html#1794))

```rust,ignore
fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize>
```

- **What it does**: Executes `find ci` on `ToolTagStreamFilter`; calls `nb_or_empty`.
- **Calls**: [`nb_or_empty`](#fn-src-daemon-rs-nb_or_empty-1925)
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-pending_open_prefix_len-1809"></a>

#### `ToolTagStreamFilter::pending_open_prefix_len` — `private` ([L1809–L1837](../../../../src/hyprpilot/daemon.rs.html#1809))

```rust,ignore
fn pending_open_prefix_len(buf: &str) -> Option<usize>
```

- **What it does**: Executes `pending open prefix len` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-push-1839"></a>

#### `ToolTagStreamFilter::push` — `private` ([L1839–L1913](../../../../src/hyprpilot/daemon.rs.html#1839))

```rust,ignore
fn push(&mut self, chunk: &str) -> String
```

- **What it does**: Executes `push` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-tooltagstreamfilter-finish-1915"></a>

#### `ToolTagStreamFilter::finish` — `private` ([L1915–L1922](../../../../src/hyprpilot/daemon.rs.html#1915))

```rust,ignore
fn finish(&mut self) -> String
```

- **What it does**: Executes `finish` on `ToolTagStreamFilter`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1938), [`[test] tool_tag_stream_filter_strips_split_chunks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-2979), [`[test] tool_tag_stream_filter_strips_fenced_blocks`](#fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-2992), [`render_markdown_lines_cached`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached-16)

<a id="fn-src-daemon-rs-nb_or_empty-1925"></a>

#### `nb_or_empty` — `private` ([L1925–L1927](../../../../src/hyprpilot/daemon.rs.html#1925))

```rust,ignore
fn nb_or_empty(b: &[u8]) -> &[u8]
```

- **What it does**: Executes `nb or empty`.
- **Calls**: *none (leaf)*
- **Called by**: [`ToolTagStreamFilter::find_ci`](#fn-src-daemon-rs-tooltagstreamfilter-find_ci-1794)

<a id="fn-src-daemon-rs-default_search_limit-1929"></a>

#### `default_search_limit` — `private` ([L1929–L1931](../../../../src/hyprpilot/daemon.rs.html#1929))

```rust,ignore
fn default_search_limit() -> usize
```

- **What it does**: Executes `default search limit`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true_flag-1933"></a>

#### `default_true_flag` — `private` ([L1933–L1935](../../../../src/hyprpilot/daemon.rs.html#1933))

```rust,ignore
fn default_true_flag() -> bool
```

- **What it does**: Executes `default true flag`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-spawn_stream_task-1938"></a>

#### `spawn_stream_task` — `private` ([L1938–L2417](../../../../src/hyprpilot/daemon.rs.html#1938))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `DaemonCore::broadcast_global`, `ToolTagStreamFilter::finish`, `DaemonCore::record_telemetry`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-589), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-593), [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-1915), [`DaemonCore::record_telemetry`](#fn-src-daemon-rs-daemoncore-record_telemetry-426), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-266), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-244), [`DaemonCore::telemetry_flush_target`](#fn-src-daemon-rs-daemoncore-telemetry_flush_target-432), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-2419), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2434), [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1566), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1702)

<a id="fn-src-daemon-rs-resolve_conv_title-2419"></a>

#### `resolve_conv_title` — `private` ([L2419–L2430](../../../../src/hyprpilot/daemon.rs.html#2419))

```rust,ignore
fn resolve_conv_title(core: &DaemonCore, conv_id: i64) -> String
```

- **What it does**: Executes `resolve conv title`; calls `HistoryDb::get_conversation`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-189)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1938), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2434)

<a id="fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-2434"></a>

#### `run_agent_tool_with_ssh_prompt` — `private` ([L2434–L2560](../../../../src/hyprpilot/daemon.rs.html#2434))

```rust,ignore
async fn run_agent_tool_with_ssh_prompt( st: &Arc<Mutex<DaemonCore>>, conv_id: i64, call: &crate::agent::ToolCall, summary: &str, abort_rx: &mut oneshot::Receiver<()>, stopped_early: &mut bool, ) -> (&'static str, String, String)
```

- **What it does**: Runs a single agent tool call, transparently pausing for an interactive SSH password prompt (up to 3 attempts) if a remote host rejects passwordless (`BatchMode=yes`) authentication.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-593), [`resolve_conv_title`](#fn-src-daemon-rs-resolve_conv_title-2419)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1938)

<a id="fn-src-daemon-rs-history_for_model-2565"></a>

#### `history_for_model` — `private` ([L2565–L2578](../../../../src/hyprpilot/daemon.rs.html#2565))

```rust,ignore
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage>
```

- **What it does**: Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]` placeholders and empty turns, then merges consecutive same-role turns (left behind by failed or stopped requests) so every provider receives a strictly alternating conversation.
- **Calls**: [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1566), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1702), [`[test] history_for_model_drops_placeholders_and_alternates_roles`](#fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-2841)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-2586"></a>

#### `DaemonHandle::from_sender` — `pub` ([L2586–L2588](../../../../src/hyprpilot/daemon.rs.html#2586))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-9153)

<a id="fn-src-daemon-rs-daemonhandle-send-2590"></a>

#### `DaemonHandle::send` — `pub` ([L2590–L2592](../../../../src/hyprpilot/daemon.rs.html#2590))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true-2595"></a>

#### `default_true` — `private` ([L2595–L2597](../../../../src/hyprpilot/daemon.rs.html#2595))

```rust,ignore
fn default_true() -> bool
```

- **What it does**: Executes `default true`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-daemon_binary_replaced-2602"></a>

#### `daemon_binary_replaced` — `private` ([L2602–L2617](../../../../src/hyprpilot/daemon.rs.html#2602))

```rust,ignore
fn daemon_binary_replaced() -> bool
```

- **What it does**: True when the running daemon's executable was replaced or removed on disk since startup (an upgrade), so a newer client may restart it even while it is busy. The first call records the binary's identity.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-700), [`run_daemon`](#fn-src-daemon-rs-run_daemon-733)

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-2619"></a>

#### `connect_or_spawn_daemon` — `pub` ([L2619–L2706](../../../../src/hyprpilot/daemon.rs.html#2619))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-343), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-693), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2729), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-659), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-2795)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1271), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-841), [`TuiClient::poll_connection`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1172)

<a id="fn-src-daemon-rs-read_line_unbuffered-2709"></a>

#### `read_line_unbuffered` — `private` ([L2709–L2727](../../../../src/hyprpilot/daemon.rs.html#2709))

```rust,ignore
fn read_line_unbuffered(stream: &mut LocalStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `LocalStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2729), [`stop_running_daemon_for_upgrade`](#fn-src-daemon-rs-stop_running_daemon_for_upgrade-2773)

<a id="fn-src-daemon-rs-try_connect_matching_build-2729"></a>

#### `try_connect_matching_build` — `private` ([L2729–L2769](../../../../src/hyprpilot/daemon.rs.html#2729))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<LocalStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-2709)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2619)

<a id="fn-src-daemon-rs-stop_running_daemon_for_upgrade-2773"></a>

#### `stop_running_daemon_for_upgrade` — `pub` ([L2773–L2793](../../../../src/hyprpilot/daemon.rs.html#2773))

```rust,ignore
pub fn stop_running_daemon_for_upgrade()
```

- **What it does**: Asks a running `hyprpilotd` instance to checkpoint and shut down so a newly updated daemon binary can launch cleanly on next connect or restart. Best-effort and never blocks long.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-343), [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-2709)
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-102), [`build_general_page`](../gui/index.html#fn-src-ui-settings-rs-build_general_page-177), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-8910)

<a id="fn-src-daemon-rs-spawn_daemon_process-2795"></a>

#### `spawn_daemon_process` — `private` ([L2795–L2821](../../../../src/hyprpilot/daemon.rs.html#2795))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`.
- **Calls**: *none (leaf)*
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-2619)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-row-2828"></a>
- **`row`** ([L2828–L2838](../../../../src/hyprpilot/daemon.rs.html#2828)) — Automated test verifying: row. Exercises: *self-contained*
<a id="fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-2841"></a>
- **`history_for_model_drops_placeholders_and_alternates_roles`** ([L2841–L2854](../../../../src/hyprpilot/daemon.rs.html#2841)) — Automated test verifying: history for model drops placeholders and alternates roles. Exercises: [`history_for_model`](#fn-src-daemon-rs-history_for_model-2565)
<a id="fn-src-daemon-rs-config_mutating_commands_are_flagged-2857"></a>
- **`config_mutating_commands_are_flagged`** ([L2857–L2862](../../../../src/hyprpilot/daemon.rs.html#2857)) — Automated test verifying: config mutating commands are flagged. Exercises: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-262)
<a id="fn-src-daemon-rs-hello_without_replaceable_field_defaults_to_replaceable-2865"></a>
- **`hello_without_replaceable_field_defaults_to_replaceable`** ([L2865–L2869](../../../../src/hyprpilot/daemon.rs.html#2865)) — Automated test verifying: hello without replaceable field defaults to replaceable. Exercises: *self-contained*
<a id="fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2872"></a>
- **`unforced_quit_from_a_stale_client_spares_a_shared_daemon`** ([L2872–L2893](../../../../src/hyprpilot/daemon.rs.html#2872)) — Automated test verifying: unforced quit from a stale client spares a shared daemon. Exercises: [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-393), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-700)
<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2896"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L2896–L2976](../../../../src/hyprpilot/daemon.rs.html#2896)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-610), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-537), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-598), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-393)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_split_chunks-2979"></a>
- **`tool_tag_stream_filter_strips_split_chunks`** ([L2979–L2989](../../../../src/hyprpilot/daemon.rs.html#2979)) — Automated test verifying: tool tag stream filter strips split chunks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-1915)
<a id="fn-src-daemon-rs-tool_tag_stream_filter_strips_fenced_blocks-2992"></a>
- **`tool_tag_stream_filter_strips_fenced_blocks`** ([L2992–L3002](../../../../src/hyprpilot/daemon.rs.html#2992)) — Automated test verifying: tool tag stream filter strips fenced blocks. Exercises: [`ToolTagStreamFilter::finish`](#fn-src-daemon-rs-tooltagstreamfilter-finish-1915)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (26 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L26](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-733)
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

# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 2329 | 14 | 36 | 6 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 26 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (2329 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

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
- **`struct GlobalState`** (`pub`, [L102–L121](../../../../src/hyprpilot/daemon.rs.html#102))
  - *Fields*: `active_provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `pending_agent_prompt: Option<crate::agent::AgentPromptRequest>`, `providers: Vec<(String, String, String)>`, `models: Vec<String>`, `tui_config: TuiConfig`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `status: String`
- **`struct ConversationView`** (`pub`, [L124–L131](../../../../src/hyprpilot/daemon.rs.html#124))
  - *Fields*: `conversation_id: Option<i64>`, `title: String`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_model: Option<String>`, `streaming_reply: String`
- **`enum DaemonCmd`** (`pub`, [L135–L233](../../../../src/hyprpilot/daemon.rs.html#135))
  - *Variants*: `Handshake`, `GetState`, `SelectConversation`, `SendPrompt`, `RegenerateLast`, `StopStream`, `BranchFrom`, `DeleteConversation`, `RenameConversation`, `SetConversationPinned`, `SelectProvider`, `SelectModel`, `FetchModels`, `ToggleLinuxQuick`, `SetLinuxQuick`, `ToggleAgentMode`, `SetAgentMode`, `RespondAgentPrompt`, `SetActivePortal`, `FetchModelsForProvider`, `SetPreviewSide`, `SetPaneRatios`, `UpdateKeybind`, `ResetKeybinds`
- **`enum DaemonEvent`** (`pub`, [L264–L298](../../../../src/hyprpilot/daemon.rs.html#264))
  - *Variants*: `Hello`, `GlobalSnapshot`, `ConversationSync`, `StreamStarted`, `StreamDelta`, `StreamFinished`, `Shutdown`, `Disconnected`
- **`struct ActiveStream`** (`private`, [L300–L307](../../../../src/hyprpilot/daemon.rs.html#300))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`, `accumulated_reply: String`, `is_regenerate: bool`, `abort_tx: Option<oneshot::Sender<()>>`
- **`struct ClientSlot`** (`private`, [L309–L313](../../../../src/hyprpilot/daemon.rs.html#309))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`
- **`struct DaemonCore`** (`private`, [L315–L330](../../../../src/hyprpilot/daemon.rs.html#315))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`, `next_agent_prompt_id: u64`, `pending_agent_prompts: Vec<(`, `crate: :agent::AgentPromptRequest`, `oneshot: :Sender<(bool, Option<String>)>`, `persist_config: bool`
- **`struct LockFileGuard`** (`private`, [L539–L542](../../../../src/hyprpilot/daemon.rs.html#539))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`struct DaemonHandle`** (`pub`, [L1957–L1959](../../../../src/hyprpilot/daemon.rs.html#1957))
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
- **Called by**: [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-459), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-2126)

<a id="fn-src-daemon-rs-daemoncmd-mutates_config-237"></a>

#### `DaemonCmd::mutates_config` — `private` ([L237–L259](../../../../src/hyprpilot/daemon.rs.html#237))

```rust,ignore
fn mutates_config(&self) -> bool
```

- **What it does**: Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898), [`[test] config_mutating_commands_are_flagged`](#fn-src-daemon-rs-config_mutating_commands_are_flagged-2209)

<a id="fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-334"></a>

#### `DaemonCore::refresh_configs_from_disk` — `private` ([L334–L344](../../../../src/hyprpilot/daemon.rs.html#334))

```rust,ignore
fn refresh_configs_from_disk(&mut self)
```

- **What it does**: Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-449), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-402)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-846), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1324), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1447)

<a id="fn-src-daemon-rs-daemoncore-save_app_config-346"></a>

#### `DaemonCore::save_app_config` — `private` ([L346–L350](../../../../src/hyprpilot/daemon.rs.html#346))

```rust,ignore
fn save_app_config(&self)
```

- **What it does**: Persists configuration/state for `save app config` on `DaemonCore`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-500)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-846), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898)

<a id="fn-src-daemon-rs-daemoncore-save_tui_config-352"></a>

#### `DaemonCore::save_tui_config` — `private` ([L352–L356](../../../../src/hyprpilot/daemon.rs.html#352))

```rust,ignore
fn save_tui_config(&self)
```

- **What it does**: Persists configuration/state for `save tui config` on `DaemonCore`; calls `TuiConfig::save`.
- **Calls**: [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-438)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898)

<a id="fn-src-daemon-rs-daemoncore-new-358"></a>

#### `DaemonCore::new` — `private` ([L358–L377](../../../../src/hyprpilot/daemon.rs.html#358))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-655), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2224), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2248)

<a id="fn-src-daemon-rs-daemoncore-global_state-379"></a>

#### `DaemonCore::global_state` — `private` ([L379–L457](../../../../src/hyprpilot/daemon.rs.html#379))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-508), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-237)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-515), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-459"></a>

#### `DaemonCore::conversation_view` — `private` ([L459–L509](../../../../src/hyprpilot/daemon.rs.html#459))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `wire_messages_from_db`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-269), [`wire_messages_from_db`](#fn-src-daemon-rs-wire_messages_from_db-77)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1324), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2248)

<a id="fn-src-daemon-rs-daemoncore-broadcast-511"></a>

#### `DaemonCore::broadcast` — `private` ([L511–L513](../../../../src/hyprpilot/daemon.rs.html#511))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-515), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-627), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1324), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1447), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1516)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-515"></a>

#### `DaemonCore::broadcast_global` — `private` ([L515–L518](../../../../src/hyprpilot/daemon.rs.html#515))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-379), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-511)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-846), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1324), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1447), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1516), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-1831)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-520"></a>

#### `DaemonCore::send_to_client` — `private` ([L520–L530](../../../../src/hyprpilot/daemon.rs.html#520))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1324), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2248)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-532"></a>

#### `DaemonCore::set_client_view` — `private` ([L532–L536](../../../../src/hyprpilot/daemon.rs.html#532))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1324), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2248)

<a id="fn-src-daemon-rs-lockfileguard-drop-545"></a>

#### `LockFileGuard::drop` — `private` ([L545–L550](../../../../src/hyprpilot/daemon.rs.html#545))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-553"></a>

#### `pid_is_alive` — `private` ([L553–L579](../../../../src/hyprpilot/daemon.rs.html#553))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-581)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-581"></a>

#### `try_acquire_pid_lock` — `private` ([L581–L613](../../../../src/hyprpilot/daemon.rs.html#581))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-553)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-655), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1995)

<a id="fn-src-daemon-rs-ensure_private_dir-615"></a>

#### `ensure_private_dir` — `private` ([L615–L619](../../../../src/hyprpilot/daemon.rs.html#615))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-655), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1995)

<a id="fn-src-daemon-rs-quit_allowed-622"></a>

#### `quit_allowed` — `private` ([L622–L625](../../../../src/hyprpilot/daemon.rs.html#622))

```rust,ignore
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool
```

- **What it does**: Whether an unforced `DaemonCmd::QuitDaemon` from `requester` may stop the daemon.
- **Calls**: [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-1978)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-655), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2224)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-627"></a>

#### `trigger_daemon_shutdown` — `private` ([L627–L653](../../../../src/hyprpilot/daemon.rs.html#627))

```rust,ignore
fn trigger_daemon_shutdown( core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path, )
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-511), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-130)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-655)

<a id="fn-src-daemon-rs-run_daemon-655"></a>

#### `run_daemon` — `pub` ([L655–L823](../../../../src/hyprpilot/daemon.rs.html#655))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `HistoryDb::checkpoint_wal`, `daemon_socket_path`, `ensure_private_dir`, `try_acquire_pid_lock`.
- **Calls**: [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-130), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-317), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-615), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-581), [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-1978), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-490), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-428), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-358), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-825), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-627), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-622), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-825"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L825–L844](../../../../src/hyprpilot/daemon.rs.html#825))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `AuthMode::requires_token`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-508), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-846)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-655), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-846"></a>

#### `spawn_daemon_fetch` — `private` ([L846–L896](../../../../src/hyprpilot/daemon.rs.html#846))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::save_app_config`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-515), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-334), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-346), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-825), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898)

<a id="fn-src-daemon-rs-handle_daemon_cmd-898"></a>

#### `handle_daemon_cmd` — `private` ([L898–L1322](../../../../src/hyprpilot/daemon.rs.html#898))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCmd::mutates_config`, `DaemonCore::global_state`, `DaemonCore::conversation_view`, `DaemonCore::send_to_client`.
- **Calls**: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-237), [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-379), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-459), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-520), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-532), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::branch_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-branch_conversation-297), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-515), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-321), [`HistoryDb::rename_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-rename_conversation-158), [`HistoryDb::set_conversation_pinned`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-set_conversation_pinned-170), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-346), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-334), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-508), [`DaemonCore::save_tui_config`](#fn-src-daemon-rs-daemoncore-save_tui_config-352), [`TuiConfig::current_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-current_layout-364), [`TuiConfig::apply_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-apply_layout-372), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1324), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1447), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-825), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-846), [`TuiConfig::normalize_layout_name`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-356)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-655)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-1324"></a>

#### `start_prompt_in_daemon` — `private` ([L1324–L1445](../../../../src/hyprpilot/daemon.rs.html#1324))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `DaemonCore::broadcast_global`, `HistoryDb::get_conversation`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-334), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-508), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-515), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-178), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-532), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-459), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-520), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-204), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-269), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-511), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-515), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-359), [`history_for_model`](#fn-src-daemon-rs-history_for_model-1941), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1516)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898)

<a id="fn-src-daemon-rs-regenerate_in_daemon-1447"></a>

#### `regenerate_in_daemon` — `private` ([L1447–L1513](../../../../src/hyprpilot/daemon.rs.html#1447))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-334), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-508), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-149), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-269), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-515), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-511), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-515), [`history_for_model`](#fn-src-daemon-rs-history_for_model-1941), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1516)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-898)

<a id="fn-src-daemon-rs-spawn_stream_task-1516"></a>

#### `spawn_stream_task` — `private` ([L1516–L1827](../../../../src/hyprpilot/daemon.rs.html#1516))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `DaemonCore::broadcast_global`, `ResponseStats::format_compact`, `HistoryDb::upsert_regenerated_assistant`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-511), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-515), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-226), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-204), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117), [`run_agent_tool_with_ssh_prompt`](#fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-1831), [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1324), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1447)

<a id="fn-src-daemon-rs-run_agent_tool_with_ssh_prompt-1831"></a>

#### `run_agent_tool_with_ssh_prompt` — `private` ([L1831–L1936](../../../../src/hyprpilot/daemon.rs.html#1831))

```rust,ignore
async fn run_agent_tool_with_ssh_prompt( st: &Arc<Mutex<DaemonCore>>, conv_id: i64, call: &crate::agent::ToolCall, summary: &str, abort_rx: &mut oneshot::Receiver<()>, stopped_early: &mut bool, ) -> String
```

- **What it does**: Runs a single agent tool call, transparently pausing for an interactive SSH password prompt if a remote host rejects passwordless (`BatchMode=yes`) authentication.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-515)
- **Called by**: [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1516)

<a id="fn-src-daemon-rs-history_for_model-1941"></a>

#### `history_for_model` — `private` ([L1941–L1954](../../../../src/hyprpilot/daemon.rs.html#1941))

```rust,ignore
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage>
```

- **What it does**: Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]` placeholders and empty turns, then merges consecutive same-role turns (left behind by failed or stopped requests) so every provider receives a strictly alternating conversation.
- **Calls**: [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1324), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1447), [`[test] history_for_model_drops_placeholders_and_alternates_roles`](#fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-2193)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-1962"></a>

#### `DaemonHandle::from_sender` — `pub` ([L1962–L1964](../../../../src/hyprpilot/daemon.rs.html#1962))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-8467)

<a id="fn-src-daemon-rs-daemonhandle-send-1966"></a>

#### `DaemonHandle::send` — `pub` ([L1966–L1968](../../../../src/hyprpilot/daemon.rs.html#1966))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true-1971"></a>

#### `default_true` — `private` ([L1971–L1973](../../../../src/hyprpilot/daemon.rs.html#1971))

```rust,ignore
fn default_true() -> bool
```

- **What it does**: Executes `default true`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-daemon_binary_replaced-1978"></a>

#### `daemon_binary_replaced` — `private` ([L1978–L1993](../../../../src/hyprpilot/daemon.rs.html#1978))

```rust,ignore
fn daemon_binary_replaced() -> bool
```

- **What it does**: True when the running daemon's executable was replaced or removed on disk since startup (an upgrade), so a newer client may restart it even while it is busy. The first call records the binary's identity.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-622), [`run_daemon`](#fn-src-daemon-rs-run_daemon-655)

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-1995"></a>

#### `connect_or_spawn_daemon` — `pub` ([L1995–L2082](../../../../src/hyprpilot/daemon.rs.html#1995))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-317), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-615), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2105), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-581), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-2147)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-1034), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-821), [`TuiClient::poll_connection`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1100)

<a id="fn-src-daemon-rs-read_line_unbuffered-2085"></a>

#### `read_line_unbuffered` — `private` ([L2085–L2103](../../../../src/hyprpilot/daemon.rs.html#2085))

```rust,ignore
fn read_line_unbuffered(stream: &mut LocalStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `LocalStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-2105)

<a id="fn-src-daemon-rs-try_connect_matching_build-2105"></a>

#### `try_connect_matching_build` — `private` ([L2105–L2145](../../../../src/hyprpilot/daemon.rs.html#2105))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<LocalStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-2085)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1995)

<a id="fn-src-daemon-rs-spawn_daemon_process-2147"></a>

#### `spawn_daemon_process` — `private` ([L2147–L2173](../../../../src/hyprpilot/daemon.rs.html#2147))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`.
- **Calls**: *none (leaf)*
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1995)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-row-2180"></a>
- **`row`** ([L2180–L2190](../../../../src/hyprpilot/daemon.rs.html#2180)) — Automated test verifying: row. Exercises: *self-contained*
<a id="fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-2193"></a>
- **`history_for_model_drops_placeholders_and_alternates_roles`** ([L2193–L2206](../../../../src/hyprpilot/daemon.rs.html#2193)) — Automated test verifying: history for model drops placeholders and alternates roles. Exercises: [`history_for_model`](#fn-src-daemon-rs-history_for_model-1941)
<a id="fn-src-daemon-rs-config_mutating_commands_are_flagged-2209"></a>
- **`config_mutating_commands_are_flagged`** ([L2209–L2214](../../../../src/hyprpilot/daemon.rs.html#2209)) — Automated test verifying: config mutating commands are flagged. Exercises: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-237)
<a id="fn-src-daemon-rs-hello_without_replaceable_field_defaults_to_replaceable-2217"></a>
- **`hello_without_replaceable_field_defaults_to_replaceable`** ([L2217–L2221](../../../../src/hyprpilot/daemon.rs.html#2217)) — Automated test verifying: hello without replaceable field defaults to replaceable. Exercises: *self-contained*
<a id="fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-2224"></a>
- **`unforced_quit_from_a_stale_client_spares_a_shared_daemon`** ([L2224–L2245](../../../../src/hyprpilot/daemon.rs.html#2224)) — Automated test verifying: unforced quit from a stale client spares a shared daemon. Exercises: [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-358), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-622)
<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-2248"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L2248–L2328](../../../../src/hyprpilot/daemon.rs.html#2248)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-532), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-459), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-520), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-358)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (26 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L26](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-655)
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

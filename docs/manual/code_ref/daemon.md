# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 1591 | 14 | 25 | 1 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 14 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (1591 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

> Shared multi-chat session daemon (`hyprpilotd`) and client connector. Owns `HistoryDb`, `AppConfig`, `TuiConfig`, per-client viewports, and concurrent per-conversation Tokio streaming tasks. See `crate::manual::daemon_and_ipc` for wire schemas and sequence diagrams.

### Data Structures, Enums & Constants

- **`const BUILD_ID`** (`pub`, [L29–L29](../../../../src/hyprpilot/daemon.rs.html#29))
- **`enum ClientKind`** (`pub`, [L33–L36](../../../../src/hyprpilot/daemon.rs.html#33))
  - *Variants*: `Gui`, `Tui`
- **`struct WireMessage`** (`pub`, [L39–L46](../../../../src/hyprpilot/daemon.rs.html#39))
  - *Fields*: `role: String`, `content: String`, `model: Option<String>`, `stats: Option<ResponseStats>`
- **`struct WireConversation`** (`pub`, [L49–L53](../../../../src/hyprpilot/daemon.rs.html#49))
  - *Fields*: `id: i64`, `title: String`, `model: String`
- **`struct ActiveStreamSummary`** (`pub`, [L56–L60](../../../../src/hyprpilot/daemon.rs.html#56))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`
- **`struct GlobalState`** (`pub`, [L63–L78](../../../../src/hyprpilot/daemon.rs.html#63))
  - *Fields*: `active_provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `providers: Vec<(String, String, String)>`, `models: Vec<String>`, `tui_config: TuiConfig`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `status: String`
- **`struct ConversationView`** (`pub`, [L81–L88](../../../../src/hyprpilot/daemon.rs.html#81))
  - *Fields*: `conversation_id: Option<i64>`, `title: String`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_model: Option<String>`, `streaming_reply: String`
- **`enum DaemonCmd`** (`pub`, [L92–L148](../../../../src/hyprpilot/daemon.rs.html#92))
  - *Variants*: `Handshake`, `GetState`, `SelectConversation`, `SendPrompt`, `RegenerateLast`, `StopStream`, `DeleteConversation`, `SelectProvider`, `SelectModel`, `FetchModels`, `ToggleLinuxQuick`, `SetLinuxQuick`, `SetActivePortal`, `FetchModelsForProvider`, `SetPreviewSide`, `SetPaneRatios`, `UpdateKeybind`, `ResetKeybinds`, `ToggleAutoPreview`, `ToggleZenMode`, `ToggleStartMode`, `ToggleShowTips`, `ReloadConfig`, `QuitDaemon`
- **`enum DaemonEvent`** (`pub`, [L152–L181](../../../../src/hyprpilot/daemon.rs.html#152))
  - *Variants*: `Hello`, `GlobalSnapshot`, `ConversationSync`, `StreamStarted`, `StreamDelta`, `StreamFinished`, `Shutdown`, `Disconnected`
- **`struct ActiveStream`** (`private`, [L183–L190](../../../../src/hyprpilot/daemon.rs.html#183))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`, `accumulated_reply: String`, `is_regenerate: bool`, `abort_tx: Option<oneshot::Sender<()>>`
- **`struct ClientSlot`** (`private`, [L192–L196](../../../../src/hyprpilot/daemon.rs.html#192))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`
- **`struct DaemonCore`** (`private`, [L198–L206](../../../../src/hyprpilot/daemon.rs.html#198))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`
- **`struct LockFileGuard`** (`private`, [L402–L405](../../../../src/hyprpilot/daemon.rs.html#402))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`struct DaemonHandle`** (`pub`, [L1322–L1324](../../../../src/hyprpilot/daemon.rs.html#1322))
  - *Fields*: `tx: mpsc::UnboundedSender<DaemonCmd>`

### Functions & Methods (with Call Graph)

<a id="fn-src-daemon-rs-daemoncore-new-209"></a>

#### `DaemonCore::new` — `private` ([L209–L224](../../../../src/hyprpilot/daemon.rs.html#209))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-500), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1510)

<a id="fn-src-daemon-rs-daemoncore-global_state-226"></a>

#### `DaemonCore::global_state` — `private` ([L226–L306](../../../../src/hyprpilot/daemon.rs.html#226))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-420), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-189)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-378), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-725)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-308"></a>

#### `DaemonCore::conversation_view` — `private` ([L308–L372](../../../../src/hyprpilot/daemon.rs.html#308))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-122), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-221)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-725), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-990), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1510)

<a id="fn-src-daemon-rs-daemoncore-broadcast-374"></a>

#### `DaemonCore::broadcast` — `private` ([L374–L376](../../../../src/hyprpilot/daemon.rs.html#374))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-378), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-472), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-990), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1119), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1196)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-378"></a>

#### `DaemonCore::broadcast_global` — `private` ([L378–L381](../../../../src/hyprpilot/daemon.rs.html#378))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-226), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-374)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-674), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-725), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-990), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1119), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1196)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-383"></a>

#### `DaemonCore::send_to_client` — `private` ([L383–L393](../../../../src/hyprpilot/daemon.rs.html#383))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-725), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-990), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1510)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-395"></a>

#### `DaemonCore::set_client_view` — `private` ([L395–L399](../../../../src/hyprpilot/daemon.rs.html#395))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-725), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-990), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1510)

<a id="fn-src-daemon-rs-lockfileguard-drop-408"></a>

#### `LockFileGuard::drop` — `private` ([L408–L413](../../../../src/hyprpilot/daemon.rs.html#408))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-416"></a>

#### `pid_is_alive` — `private` ([L416–L426](../../../../src/hyprpilot/daemon.rs.html#416))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-428)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-428"></a>

#### `try_acquire_pid_lock` — `private` ([L428–L460](../../../../src/hyprpilot/daemon.rs.html#428))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-416)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-500), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1336)

<a id="fn-src-daemon-rs-ensure_private_dir-462"></a>

#### `ensure_private_dir` — `private` ([L462–L470](../../../../src/hyprpilot/daemon.rs.html#462))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-500), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1336)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-472"></a>

#### `trigger_daemon_shutdown` — `private` ([L472–L498](../../../../src/hyprpilot/daemon.rs.html#472))

```rust,ignore
fn trigger_daemon_shutdown( core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path, )
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-374), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-103)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-500)

<a id="fn-src-daemon-rs-run_daemon-500"></a>

#### `run_daemon` — `pub` ([L500–L651](../../../../src/hyprpilot/daemon.rs.html#500))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `HistoryDb::checkpoint_wal`, `daemon_socket_path`, `ensure_private_dir`, `try_acquire_pid_lock`.
- **Calls**: [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-103), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-273), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-462), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-428), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-402), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-340), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-34), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-209), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-653), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-472), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-725)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-653"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L653–L672](../../../../src/hyprpilot/daemon.rs.html#653))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-420), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-674)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-500), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-725)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-674"></a>

#### `spawn_daemon_fetch` — `private` ([L674–L723](../../../../src/hyprpilot/daemon.rs.html#674))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `AppConfig::save`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-378), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-412), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-653), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-725)

<a id="fn-src-daemon-rs-handle_daemon_cmd-725"></a>

#### `handle_daemon_cmd` — `private` ([L725–L988](../../../../src/hyprpilot/daemon.rs.html#725))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCore::global_state`, `DaemonCore::conversation_view`, `DaemonCore::send_to_client`, `DaemonCore::set_client_view`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-226), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-308), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-383), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-395), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-246), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-378), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-412), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-420), [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-350), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-990), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1119), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-653), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-674), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-361)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-500)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-990"></a>

#### `start_prompt_in_daemon` — `private` ([L990–L1117](../../../../src/hyprpilot/daemon.rs.html#990))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `AppConfig::active_provider`, `DaemonCore::broadcast_global`, `HistoryDb::get_conversation`, `HistoryDb::update_conversation_meta`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-420), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-378), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-122), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-130), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-395), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-308), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-383), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-107), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-156), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-221), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-374), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-427), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-361), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-282), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1196)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-725)

<a id="fn-src-daemon-rs-regenerate_in_daemon-1119"></a>

#### `regenerate_in_daemon` — `private` ([L1119–L1193](../../../../src/hyprpilot/daemon.rs.html#1119))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `AppConfig::active_provider`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `DaemonCore::broadcast_global`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-420), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-122), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-221), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-378), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-374), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-427), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-361), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1196)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-725)

<a id="fn-src-daemon-rs-spawn_stream_task-1196"></a>

#### `spawn_stream_task` — `private` ([L1196–L1319](../../../../src/hyprpilot/daemon.rs.html#1196))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `ResponseStats::format_compact`, `HistoryDb::upsert_regenerated_assistant`, `HistoryDb::add_message_with_meta`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-374), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-86), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-178), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-156), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-378), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-115)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-990), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1119)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-1327"></a>

#### `DaemonHandle::from_sender` — `pub` ([L1327–L1329](../../../../src/hyprpilot/daemon.rs.html#1327))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-6855)

<a id="fn-src-daemon-rs-daemonhandle-send-1331"></a>

#### `DaemonHandle::send` — `pub` ([L1331–L1333](../../../../src/hyprpilot/daemon.rs.html#1331))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-1336"></a>

#### `connect_or_spawn_daemon` — `pub` ([L1336–L1423](../../../../src/hyprpilot/daemon.rs.html#1336))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-273), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-462), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-1446), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-428), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-1478)
- **Called by**: [`NativeChatPane::new_with_sync`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-74), [`NativeChatPane::schedule_daemon_reconnect`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-schedule_daemon_reconnect-414), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-695), [`TuiClient::poll_server`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-823)

<a id="fn-src-daemon-rs-read_line_unbuffered-1426"></a>

#### `read_line_unbuffered` — `private` ([L1426–L1444](../../../../src/hyprpilot/daemon.rs.html#1426))

```rust,ignore
fn read_line_unbuffered(stream: &mut UnixStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `UnixStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-1446)

<a id="fn-src-daemon-rs-try_connect_matching_build-1446"></a>

#### `try_connect_matching_build` — `private` ([L1446–L1476](../../../../src/hyprpilot/daemon.rs.html#1446))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<UnixStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-1426)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1336)

<a id="fn-src-daemon-rs-spawn_daemon_process-1478"></a>

#### `spawn_daemon_process` — `private` ([L1478–L1502](../../../../src/hyprpilot/daemon.rs.html#1478))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`.
- **Calls**: *none (leaf)*
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1336)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1510"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L1510–L1590](../../../../src/hyprpilot/daemon.rs.html#1510)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-395), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-308), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-383), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-209)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (14 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L14](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-500)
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

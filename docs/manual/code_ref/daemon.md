# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 1905 | 14 | 35 | 6 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 14 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 46 | 0 | 3 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (1905 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

> Shared multi-chat session daemon (`hyprpilotd`) and client connector. Owns `HistoryDb`, `AppConfig`, `TuiConfig`, per-client viewports, and concurrent per-conversation Tokio streaming tasks. See `crate::manual::daemon_and_ipc` for wire schemas and sequence diagrams.

### Data Structures, Enums & Constants

- **`const BUILD_ID`** (`pub`, [L29–L29](../../../../src/hyprpilot/daemon.rs.html#29))
- **`enum ClientKind`** (`pub`, [L33–L36](../../../../src/hyprpilot/daemon.rs.html#33))
  - *Variants*: `Gui`, `Tui`
- **`struct WireMessage`** (`pub`, [L39–L46](../../../../src/hyprpilot/daemon.rs.html#39))
  - *Fields*: `role: String`, `content: String`, `model: Option<String>`, `stats: Option<ResponseStats>`
- **`struct WireConversation`** (`pub`, [L49–L56](../../../../src/hyprpilot/daemon.rs.html#49))
  - *Fields*: `id: i64`, `title: String`, `model: String`, `updated_at: String`
- **`struct ActiveStreamSummary`** (`pub`, [L88–L92](../../../../src/hyprpilot/daemon.rs.html#88))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`
- **`struct GlobalState`** (`pub`, [L95–L110](../../../../src/hyprpilot/daemon.rs.html#95))
  - *Fields*: `active_provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `providers: Vec<(String, String, String)>`, `models: Vec<String>`, `tui_config: TuiConfig`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `status: String`
- **`struct ConversationView`** (`pub`, [L113–L120](../../../../src/hyprpilot/daemon.rs.html#113))
  - *Fields*: `conversation_id: Option<i64>`, `title: String`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_model: Option<String>`, `streaming_reply: String`
- **`enum DaemonCmd`** (`pub`, [L124–L204](../../../../src/hyprpilot/daemon.rs.html#124))
  - *Variants*: `Handshake`, `GetState`, `SelectConversation`, `SendPrompt`, `RegenerateLast`, `StopStream`, `BranchFrom`, `DeleteConversation`, `SelectProvider`, `SelectModel`, `FetchModels`, `ToggleLinuxQuick`, `SetLinuxQuick`, `SetActivePortal`, `FetchModelsForProvider`, `SetPreviewSide`, `SetPaneRatios`, `UpdateKeybind`, `ResetKeybinds`, `SaveLayout`, `LoadLayout`, `DeleteLayout`, `ToggleAutoPreview`, `ToggleZenMode`
- **`enum DaemonEvent`** (`pub`, [L233–L267](../../../../src/hyprpilot/daemon.rs.html#233))
  - *Variants*: `Hello`, `GlobalSnapshot`, `ConversationSync`, `StreamStarted`, `StreamDelta`, `StreamFinished`, `Shutdown`, `Disconnected`
- **`struct ActiveStream`** (`private`, [L269–L276](../../../../src/hyprpilot/daemon.rs.html#269))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`, `accumulated_reply: String`, `is_regenerate: bool`, `abort_tx: Option<oneshot::Sender<()>>`
- **`struct ClientSlot`** (`private`, [L278–L282](../../../../src/hyprpilot/daemon.rs.html#278))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`
- **`struct DaemonCore`** (`private`, [L284–L294](../../../../src/hyprpilot/daemon.rs.html#284))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`, `persist_config: bool`
- **`struct LockFileGuard`** (`private`, [L499–L502](../../../../src/hyprpilot/daemon.rs.html#499))
  - *Fields*: `lock_path: PathBuf`, `sock_path: Option<PathBuf>`
- **`struct DaemonHandle`** (`pub`, [L1530–L1532](../../../../src/hyprpilot/daemon.rs.html#1530))
  - *Fields*: `tx: mpsc::UnboundedSender<DaemonCmd>`

### Functions & Methods (with Call Graph)

<a id="fn-src-daemon-rs-wireconversation-from-59"></a>

#### `WireConversation::from` — `private` ([L59–L66](../../../../src/hyprpilot/daemon.rs.html#59))

```rust,ignore
fn from(c: ConversationSummary) -> Self
```

- **What it does**: Executes `from` on `WireConversation`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-wire_messages_from_db-70"></a>

#### `wire_messages_from_db` — `pub` ([L70–L85](../../../../src/hyprpilot/daemon.rs.html#70))

```rust,ignore
pub fn wire_messages_from_db(msgs: Vec<ChatMessage>) -> Vec<WireMessage>
```

- **What it does**: Converts stored messages into wire messages, decoding per-response stats.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-419), [`NativeChatPane::conversation_view_from_local_db`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-conversation_view_from_local_db-1300)

<a id="fn-src-daemon-rs-daemoncmd-mutates_config-208"></a>

#### `DaemonCmd::mutates_config` — `private` ([L208–L228](../../../../src/hyprpilot/daemon.rs.html#208))

```rust,ignore
fn mutates_config(&self) -> bool
```

- **What it does**: Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841), [`[test] config_mutating_commands_are_flagged`](#fn-src-daemon-rs-config_mutating_commands_are_flagged-1785)

<a id="fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-298"></a>

#### `DaemonCore::refresh_configs_from_disk` — `private` ([L298–L308](../../../../src/hyprpilot/daemon.rs.html#298))

```rust,ignore
fn refresh_configs_from_disk(&mut self)
```

- **What it does**: Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
- **Calls**: [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-427), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-380)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-789), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1191), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1314)

<a id="fn-src-daemon-rs-daemoncore-save_app_config-310"></a>

#### `DaemonCore::save_app_config` — `private` ([L310–L314](../../../../src/hyprpilot/daemon.rs.html#310))

```rust,ignore
fn save_app_config(&self)
```

- **What it does**: Persists configuration/state for `save app config` on `DaemonCore`; calls `AppConfig::save`.
- **Calls**: [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-478)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-789), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841)

<a id="fn-src-daemon-rs-daemoncore-save_tui_config-316"></a>

#### `DaemonCore::save_tui_config` — `private` ([L316–L320](../../../../src/hyprpilot/daemon.rs.html#316))

```rust,ignore
fn save_tui_config(&self)
```

- **What it does**: Persists configuration/state for `save tui config` on `DaemonCore`; calls `TuiConfig::save`.
- **Calls**: [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-416)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841)

<a id="fn-src-daemon-rs-daemoncore-new-322"></a>

#### `DaemonCore::new` — `private` ([L322–L339](../../../../src/hyprpilot/daemon.rs.html#322))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-603), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-1800), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1824)

<a id="fn-src-daemon-rs-daemoncore-global_state-341"></a>

#### `DaemonCore::global_state` — `private` ([L341–L417](../../../../src/hyprpilot/daemon.rs.html#341))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-486), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-189)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-475), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-419"></a>

#### `DaemonCore::conversation_view` — `private` ([L419–L469](../../../../src/hyprpilot/daemon.rs.html#419))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::get_conversation`, `HistoryDb::get_messages`, `wire_messages_from_db`.
- **Calls**: [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-122), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-221), [`wire_messages_from_db`](#fn-src-daemon-rs-wire_messages_from_db-70)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1191), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1824)

<a id="fn-src-daemon-rs-daemoncore-broadcast-471"></a>

#### `DaemonCore::broadcast` — `private` ([L471–L473](../../../../src/hyprpilot/daemon.rs.html#471))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-475), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-575), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1191), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1314), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1383)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-475"></a>

#### `DaemonCore::broadcast_global` — `private` ([L475–L478](../../../../src/hyprpilot/daemon.rs.html#475))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-341), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-471)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-789), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1191), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1314), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1383)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-480"></a>

#### `DaemonCore::send_to_client` — `private` ([L480–L490](../../../../src/hyprpilot/daemon.rs.html#480))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1191), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1824)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-492"></a>

#### `DaemonCore::set_client_view` — `private` ([L492–L496](../../../../src/hyprpilot/daemon.rs.html#492))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1191), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1824)

<a id="fn-src-daemon-rs-lockfileguard-drop-505"></a>

#### `LockFileGuard::drop` — `private` ([L505–L510](../../../../src/hyprpilot/daemon.rs.html#505))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `LockFileGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-pid_is_alive-513"></a>

#### `pid_is_alive` — `private` ([L513–L523](../../../../src/hyprpilot/daemon.rs.html#513))

```rust,ignore
fn pid_is_alive(pid: u32) -> bool
```

- **What it does**: Executes `pid is alive`.
- **Calls**: *none (leaf)*
- **Called by**: [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-525)

<a id="fn-src-daemon-rs-try_acquire_pid_lock-525"></a>

#### `try_acquire_pid_lock` — `private` ([L525–L557](../../../../src/hyprpilot/daemon.rs.html#525))

```rust,ignore
fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool>
```

- **What it does**: Executes `try acquire pid lock`; calls `pid_is_alive`.
- **Calls**: [`pid_is_alive`](#fn-src-daemon-rs-pid_is_alive-513)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-603), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1568)

<a id="fn-src-daemon-rs-ensure_private_dir-559"></a>

#### `ensure_private_dir` — `private` ([L559–L567](../../../../src/hyprpilot/daemon.rs.html#559))

```rust,ignore
fn ensure_private_dir(dir: &Path) -> Result<()>
```

- **What it does**: Executes `ensure private dir`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-603), [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1568)

<a id="fn-src-daemon-rs-quit_allowed-570"></a>

#### `quit_allowed` — `private` ([L570–L573](../../../../src/hyprpilot/daemon.rs.html#570))

```rust,ignore
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool
```

- **What it does**: Whether an unforced `DaemonCmd::QuitDaemon` from `requester` may stop the daemon.
- **Calls**: [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-1551)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-603), [`[test] unforced_quit_from_a_stale_client_spares_a_shared_daemon`](#fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-1800)

<a id="fn-src-daemon-rs-trigger_daemon_shutdown-575"></a>

#### `trigger_daemon_shutdown` — `private` ([L575–L601](../../../../src/hyprpilot/daemon.rs.html#575))

```rust,ignore
fn trigger_daemon_shutdown( core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path, )
```

- **What it does**: Executes `trigger daemon shutdown`; calls `DaemonCore::broadcast`, `HistoryDb::checkpoint_wal`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-471), [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-103)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-603)

<a id="fn-src-daemon-rs-run_daemon-603"></a>

#### `run_daemon` — `pub` ([L603–L766](../../../../src/hyprpilot/daemon.rs.html#603))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `HistoryDb::checkpoint_wal`, `daemon_socket_path`, `ensure_private_dir`, `try_acquire_pid_lock`.
- **Calls**: [`HistoryDb::checkpoint_wal`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-checkpoint_wal-103), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-295), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-559), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-525), [`daemon_binary_replaced`](#fn-src-daemon-rs-daemon_binary_replaced-1551), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-468), [`TuiConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load_or_recover-406), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-34), [`build_http_client`](../ai_and_preview/index.html#fn-src-ai-mod-rs-build_http_client-18), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-322), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-768), [`trigger_daemon_shutdown`](#fn-src-daemon-rs-trigger_daemon_shutdown-575), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-570), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-768"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L768–L787](../../../../src/hyprpilot/daemon.rs.html#768))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `AuthMode::requires_token`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-486), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-38), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-789)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-603), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-789"></a>

#### `spawn_daemon_fetch` — `private` ([L789–L839](../../../../src/hyprpilot/daemon.rs.html#789))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `DaemonCore::refresh_configs_from_disk`, `DaemonCore::save_app_config`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-475), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-298), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-310), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-768), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841)

<a id="fn-src-daemon-rs-handle_daemon_cmd-841"></a>

#### `handle_daemon_cmd` — `private` ([L841–L1189](../../../../src/hyprpilot/daemon.rs.html#841))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCmd::mutates_config`, `DaemonCore::global_state`, `DaemonCore::conversation_view`, `DaemonCore::send_to_client`.
- **Calls**: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-208), [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-341), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-419), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-480), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-492), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-122), [`HistoryDb::branch_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-branch_conversation-249), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-475), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-269), [`DaemonCore::save_app_config`](#fn-src-daemon-rs-daemoncore-save_app_config-310), [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-38), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-486), [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-298), [`DaemonCore::save_tui_config`](#fn-src-daemon-rs-daemoncore-save_tui_config-316), [`TuiConfig::current_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-current_layout-342), [`TuiConfig::apply_layout`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-apply_layout-350), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1191), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1314), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-768), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-789), [`TuiConfig::normalize_layout_name`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-normalize_layout_name-334)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-603)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-1191"></a>

#### `start_prompt_in_daemon` — `private` ([L1191–L1312](../../../../src/hyprpilot/daemon.rs.html#1191))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `DaemonCore::broadcast_global`, `HistoryDb::get_conversation`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-298), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-486), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-475), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-122), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-130), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-492), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-419), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-480), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-107), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-156), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-221), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-471), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-493), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-305), [`history_for_model`](#fn-src-daemon-rs-history_for_model-1514), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1383)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841)

<a id="fn-src-daemon-rs-regenerate_in_daemon-1314"></a>

#### `regenerate_in_daemon` — `private` ([L1314–L1380](../../../../src/hyprpilot/daemon.rs.html#1314))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `DaemonCore::refresh_configs_from_disk`, `AppConfig::active_provider`, `HistoryDb::get_conversation`, `HistoryDb::get_messages`.
- **Calls**: [`DaemonCore::refresh_configs_from_disk`](#fn-src-daemon-rs-daemoncore-refresh_configs_from_disk-298), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-486), [`HistoryDb::get_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_conversation-122), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-221), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-475), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-471), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-493), [`history_for_model`](#fn-src-daemon-rs-history_for_model-1514), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-1383)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-841)

<a id="fn-src-daemon-rs-spawn_stream_task-1383"></a>

#### `spawn_stream_task` — `private` ([L1383–L1509](../../../../src/hyprpilot/daemon.rs.html#1383))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `ResponseStats::format_compact`, `HistoryDb::upsert_regenerated_assistant`, `HistoryDb::add_message_with_meta`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-471), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`HistoryDb::upsert_regenerated_assistant`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-upsert_regenerated_assistant-178), [`HistoryDb::add_message_with_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message_with_meta-156), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-475), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1191), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1314)

<a id="fn-src-daemon-rs-history_for_model-1514"></a>

#### `history_for_model` — `private` ([L1514–L1527](../../../../src/hyprpilot/daemon.rs.html#1514))

```rust,ignore
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage>
```

- **What it does**: Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]` placeholders and empty turns, then merges consecutive same-role turns (left behind by failed or stopped requests) so every provider receives a strictly alternating conversation.
- **Calls**: [`coalesce_same_role_messages`](../ai_and_preview/index.html#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-1191), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-1314), [`[test] history_for_model_drops_placeholders_and_alternates_roles`](#fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-1769)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-1535"></a>

#### `DaemonHandle::from_sender` — `pub` ([L1535–L1537](../../../../src/hyprpilot/daemon.rs.html#1535))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-7086)

<a id="fn-src-daemon-rs-daemonhandle-send-1539"></a>

#### `DaemonHandle::send` — `pub` ([L1539–L1541](../../../../src/hyprpilot/daemon.rs.html#1539))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-default_true-1544"></a>

#### `default_true` — `private` ([L1544–L1546](../../../../src/hyprpilot/daemon.rs.html#1544))

```rust,ignore
fn default_true() -> bool
```

- **What it does**: Executes `default true`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-daemon_binary_replaced-1551"></a>

#### `daemon_binary_replaced` — `private` ([L1551–L1566](../../../../src/hyprpilot/daemon.rs.html#1551))

```rust,ignore
fn daemon_binary_replaced() -> bool
```

- **What it does**: True when the running daemon's executable was replaced or removed on disk since startup (an upgrade), so a newer client may restart it even while it is busy. The first call records the binary's identity.
- **Calls**: *none (leaf)*
- **Called by**: [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-570), [`run_daemon`](#fn-src-daemon-rs-run_daemon-603)

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-1568"></a>

#### `connect_or_spawn_daemon` — `pub` ([L1568–L1655](../../../../src/hyprpilot/daemon.rs.html#1568))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `ensure_private_dir`, `try_connect_matching_build`, `try_acquire_pid_lock`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-295), [`ensure_private_dir`](#fn-src-daemon-rs-ensure_private_dir-559), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-1678), [`try_acquire_pid_lock`](#fn-src-daemon-rs-try_acquire_pid_lock-525), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-1720)
- **Called by**: [`NativeChatPane::connect_daemon_in_background`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-connect_daemon_in_background-665), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-766), [`TuiClient::poll_connection`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-899)

<a id="fn-src-daemon-rs-read_line_unbuffered-1658"></a>

#### `read_line_unbuffered` — `private` ([L1658–L1676](../../../../src/hyprpilot/daemon.rs.html#1658))

```rust,ignore
fn read_line_unbuffered(stream: &mut UnixStream) -> Option<String>
```

- **What it does**: Read one newline-delimited line directly from `UnixStream` without `BufReader` over-read.
- **Calls**: *none (leaf)*
- **Called by**: [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-1678)

<a id="fn-src-daemon-rs-try_connect_matching_build-1678"></a>

#### `try_connect_matching_build` — `private` ([L1678–L1718](../../../../src/hyprpilot/daemon.rs.html#1678))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<UnixStream>>
```

- **What it does**: Executes `try connect matching build`; calls `read_line_unbuffered`.
- **Calls**: [`read_line_unbuffered`](#fn-src-daemon-rs-read_line_unbuffered-1658)
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1568)

<a id="fn-src-daemon-rs-spawn_daemon_process-1720"></a>

#### `spawn_daemon_process` — `private` ([L1720–L1749](../../../../src/hyprpilot/daemon.rs.html#1720))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`.
- **Calls**: *none (leaf)*
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1568)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-row-1756"></a>
- **`row`** ([L1756–L1766](../../../../src/hyprpilot/daemon.rs.html#1756)) — Automated test verifying: row. Exercises: *self-contained*
<a id="fn-src-daemon-rs-history_for_model_drops_placeholders_and_alternates_roles-1769"></a>
- **`history_for_model_drops_placeholders_and_alternates_roles`** ([L1769–L1782](../../../../src/hyprpilot/daemon.rs.html#1769)) — Automated test verifying: history for model drops placeholders and alternates roles. Exercises: [`history_for_model`](#fn-src-daemon-rs-history_for_model-1514)
<a id="fn-src-daemon-rs-config_mutating_commands_are_flagged-1785"></a>
- **`config_mutating_commands_are_flagged`** ([L1785–L1790](../../../../src/hyprpilot/daemon.rs.html#1785)) — Automated test verifying: config mutating commands are flagged. Exercises: [`DaemonCmd::mutates_config`](#fn-src-daemon-rs-daemoncmd-mutates_config-208)
<a id="fn-src-daemon-rs-hello_without_replaceable_field_defaults_to_replaceable-1793"></a>
- **`hello_without_replaceable_field_defaults_to_replaceable`** ([L1793–L1797](../../../../src/hyprpilot/daemon.rs.html#1793)) — Automated test verifying: hello without replaceable field defaults to replaceable. Exercises: *self-contained*
<a id="fn-src-daemon-rs-unforced_quit_from_a_stale_client_spares_a_shared_daemon-1800"></a>
- **`unforced_quit_from_a_stale_client_spares_a_shared_daemon`** ([L1800–L1821](../../../../src/hyprpilot/daemon.rs.html#1800)) — Automated test verifying: unforced quit from a stale client spares a shared daemon. Exercises: [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-322), [`quit_allowed`](#fn-src-daemon-rs-quit_allowed-570)
<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1824"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L1824–L1904](../../../../src/hyprpilot/daemon.rs.html#1824)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-492), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-419), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-480), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-322)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (14 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L14](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-603)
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

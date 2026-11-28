# Code Reference: Shared Daemon & IPC Hub

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/daemon.rs`](#file-src-daemon-rs) ([src](../../../../src/hyprpilot/daemon.rs.html)) | 1308 | 13 | 19 | 1 |
| [`src/bin/hyprpilotd.rs`](#file-src-bin-hyprpilotd-rs) ([src](../../../../src/hyprpilotd/hyprpilotd.rs.html)) | 5 | 0 | 1 | 0 |
| [`build.rs`](#file-build-rs) ([src](../../../../src/hyprpilot_build/build.rs.html)) | 23 | 0 | 2 | 0 |

<a id="file-src-daemon-rs"></a>

## File: `src/daemon.rs` (1308 lines) — [View Full Source](../../../../src/hyprpilot/daemon.rs.html)

> Shared multi-chat session daemon (`hyprpilotd`) and client connector. Owns `HistoryDb`, `AppConfig`, `TuiConfig`, per-client viewports, and concurrent per-conversation Tokio streaming tasks. See `crate::manual::daemon_and_ipc` for wire schemas and sequence diagrams.

### Data Structures, Enums & Constants

- **`const BUILD_ID`** (`pub`, [L27–L27](../../../../src/hyprpilot/daemon.rs.html#27))
- **`enum ClientKind`** (`pub`, [L31–L34](../../../../src/hyprpilot/daemon.rs.html#31))
  - *Variants*: `Gui`, `Tui`
- **`struct WireMessage`** (`pub`, [L37–L42](../../../../src/hyprpilot/daemon.rs.html#37))
  - *Fields*: `role: String`, `content: String`, `stats: Option<ResponseStats>`
- **`struct WireConversation`** (`pub`, [L45–L49](../../../../src/hyprpilot/daemon.rs.html#45))
  - *Fields*: `id: i64`, `title: String`, `model: String`
- **`struct ActiveStreamSummary`** (`pub`, [L52–L56](../../../../src/hyprpilot/daemon.rs.html#52))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`
- **`struct GlobalState`** (`pub`, [L59–L74](../../../../src/hyprpilot/daemon.rs.html#59))
  - *Fields*: `active_provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `providers: Vec<(String, String, String)>`, `models: Vec<String>`, `tui_config: TuiConfig`, `history: Vec<WireConversation>`, `active_streams: Vec<ActiveStreamSummary>`, `status: String`
- **`struct ConversationView`** (`pub`, [L77–L84](../../../../src/hyprpilot/daemon.rs.html#77))
  - *Fields*: `conversation_id: Option<i64>`, `title: String`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_model: Option<String>`, `streaming_reply: String`
- **`enum DaemonCmd`** (`pub`, [L88–L138](../../../../src/hyprpilot/daemon.rs.html#88))
  - *Variants*: `Handshake`, `GetState`, `SelectConversation`, `SendPrompt`, `RegenerateLast`, `StopStream`, `DeleteConversation`, `SelectProvider`, `SelectModel`, `FetchModels`, `ToggleLinuxQuick`, `SetLinuxQuick`, `SetPreviewSide`, `SetPaneRatios`, `UpdateKeybind`, `ResetKeybinds`, `ToggleAutoPreview`, `ToggleZenMode`, `ToggleStartMode`, `ToggleShowTips`, `ReloadConfig`, `QuitDaemon`
- **`enum DaemonEvent`** (`pub`, [L142–L170](../../../../src/hyprpilot/daemon.rs.html#142))
  - *Variants*: `Hello`, `GlobalSnapshot`, `ConversationSync`, `StreamStarted`, `StreamDelta`, `StreamFinished`, `Shutdown`
- **`struct ActiveStream`** (`private`, [L172–L178](../../../../src/hyprpilot/daemon.rs.html#172))
  - *Fields*: `conversation_id: i64`, `title: String`, `model: String`, `accumulated_reply: String`, `abort_tx: Option<oneshot::Sender<()>>`
- **`struct ClientSlot`** (`private`, [L180–L184](../../../../src/hyprpilot/daemon.rs.html#180))
  - *Fields*: `id: u64`, `tx: mpsc::UnboundedSender<DaemonEvent>`, `viewed_conversation_id: Option<i64>`
- **`struct DaemonCore`** (`private`, [L186–L195](../../../../src/hyprpilot/daemon.rs.html#186))
  - *Fields*: `config: AppConfig`, `tui_config: TuiConfig`, `db: Option<HistoryDb>`, `active_streams: HashMap<i64, ActiveStream>`, `message_stats_cache: HashMap<i64, Vec<Option<ResponseStats>>>`, `status: String`, `clients: Vec<ClientSlot>`, `next_client_id: u64`
- **`struct DaemonHandle`** (`pub`, [L1085–L1087](../../../../src/hyprpilot/daemon.rs.html#1085))
  - *Fields*: `tx: mpsc::UnboundedSender<DaemonCmd>`

### Functions & Methods (with Call Graph)

<a id="fn-src-daemon-rs-daemoncore-new-198"></a>

#### `DaemonCore::new` — `private` ([L198–L209](../../../../src/hyprpilot/daemon.rs.html#198))

```rust,ignore
fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self
```

- **What it does**: Constructs a new instance `new` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-377), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1229)

<a id="fn-src-daemon-rs-daemoncore-global_state-211"></a>

#### `DaemonCore::global_state` — `private` ([L211–L291](../../../../src/hyprpilot/daemon.rs.html#211))

```rust,ignore
fn global_state(&self) -> GlobalState
```

- **What it does**: Executes `global state` on `DaemonCore`; calls `AppConfig::active_provider`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-398), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-130)
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-359), [`run_daemon`](#fn-src-daemon-rs-run_daemon-377), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-544)

<a id="fn-src-daemon-rs-daemoncore-conversation_view-293"></a>

#### `DaemonCore::conversation_view` — `private` ([L293–L353](../../../../src/hyprpilot/daemon.rs.html#293))

```rust,ignore
fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView
```

- **What it does**: Executes `conversation view` on `DaemonCore`; calls `HistoryDb::list_conversations`, `HistoryDb::get_messages`.
- **Calls**: [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-130), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-162)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-377), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-544), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1229)

<a id="fn-src-daemon-rs-daemoncore-broadcast-355"></a>

#### `DaemonCore::broadcast` — `private` ([L355–L357](../../../../src/hyprpilot/daemon.rs.html#355))

```rust,ignore
fn broadcast(&mut self, ev: DaemonEvent)
```

- **What it does**: Executes `broadcast` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-359), [`run_daemon`](#fn-src-daemon-rs-run_daemon-377), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-790), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-896), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-978)

<a id="fn-src-daemon-rs-daemoncore-broadcast_global-359"></a>

#### `DaemonCore::broadcast_global` — `private` ([L359–L362](../../../../src/hyprpilot/daemon.rs.html#359))

```rust,ignore
fn broadcast_global(&mut self)
```

- **What it does**: Executes `broadcast global` on `DaemonCore`; calls `DaemonCore::global_state`, `DaemonCore::broadcast`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-211), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-355)
- **Called by**: [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-506), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-544), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-790), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-896), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-978)

<a id="fn-src-daemon-rs-daemoncore-send_to_client-364"></a>

#### `DaemonCore::send_to_client` — `private` ([L364–L368](../../../../src/hyprpilot/daemon.rs.html#364))

```rust,ignore
fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent)
```

- **What it does**: Serializes and transmits `send to client` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-544), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1229)

<a id="fn-src-daemon-rs-daemoncore-set_client_view-370"></a>

#### `DaemonCore::set_client_view` — `private` ([L370–L374](../../../../src/hyprpilot/daemon.rs.html#370))

```rust,ignore
fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>)
```

- **What it does**: Executes `set client view` on `DaemonCore`.
- **Calls**: *none (leaf)*
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-544), [`[test] multi_client_concurrent_chats_and_idle_auto_follow`](#fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1229)

<a id="fn-src-daemon-rs-run_daemon-377"></a>

#### `run_daemon` — `pub` ([L377–L483](../../../../src/hyprpilot/daemon.rs.html#377))

```rust,ignore
pub fn run_daemon() -> Result<()>
```

- **What it does**: Executes `run daemon`; calls `DaemonCore::global_state`, `DaemonCore::conversation_view`, `DaemonCore::broadcast`, `daemon_socket_path`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-211), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-293), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-355), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-273), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349), [`TuiConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-load-314), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-32), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-198), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-485), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-544)
- **Called by**: [`src/bin/hyprpilotd.rs::main`](#fn-src-bin-hyprpilotd-rs-main-3)

<a id="fn-src-daemon-rs-maybe_trigger_daemon_fetch-485"></a>

#### `maybe_trigger_daemon_fetch` — `private` ([L485–L504](../../../../src/hyprpilot/daemon.rs.html#485))

```rust,ignore
fn maybe_trigger_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, )
```

- **What it does**: Executes `maybe trigger daemon fetch`; calls `AppConfig::active_provider`, `spawn_daemon_fetch`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-398), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-506)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-377), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-544)

<a id="fn-src-daemon-rs-spawn_daemon_fetch-506"></a>

#### `spawn_daemon_fetch` — `private` ([L506–L542](../../../../src/hyprpilot/daemon.rs.html#506))

```rust,ignore
fn spawn_daemon_fetch( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, )
```

- **What it does**: Spawns background async/OS task for `spawn daemon fetch`; calls `DaemonCore::broadcast_global`, `AppConfig::save`, `fetch_available_models`.
- **Calls**: [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-359), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-390), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14)
- **Called by**: [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-485), [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-544)

<a id="fn-src-daemon-rs-handle_daemon_cmd-544"></a>

#### `handle_daemon_cmd` — `private` ([L544–L788](../../../../src/hyprpilot/daemon.rs.html#544))

```rust,ignore
fn handle_daemon_cmd( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, client_id: u64, cmd: DaemonCmd, )
```

- **What it does**: Dispatches and processes `handle daemon cmd`; calls `DaemonCore::global_state`, `DaemonCore::conversation_view`, `DaemonCore::send_to_client`, `DaemonCore::set_client_view`.
- **Calls**: [`DaemonCore::global_state`](#fn-src-daemon-rs-daemoncore-global_state-211), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-293), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-364), [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-370), [`HistoryDb::delete_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_conversation-185), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-359), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-390), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-398), [`TuiConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tuiconfig-save-337), [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-790), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-896), [`maybe_trigger_daemon_fetch`](#fn-src-daemon-rs-maybe_trigger_daemon_fetch-485), [`spawn_daemon_fetch`](#fn-src-daemon-rs-spawn_daemon_fetch-506), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349)
- **Called by**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-377)

<a id="fn-src-daemon-rs-start_prompt_in_daemon-790"></a>

#### `start_prompt_in_daemon` — `private` ([L790–L894](../../../../src/hyprpilot/daemon.rs.html#790))

```rust,ignore
fn start_prompt_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, requested_conv_id: Option<i64>, raw_prompt: String, )
```

- **What it does**: Executes `start prompt in daemon`; calls `AppConfig::active_provider`, `DaemonCore::broadcast_global`, `HistoryDb::update_conversation_meta`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-398), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-359), [`HistoryDb::update_conversation_meta`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-update_conversation_meta-93), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-130), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-78), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-115), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-162), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-355), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-405), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-221), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-978)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-544)

<a id="fn-src-daemon-rs-regenerate_in_daemon-896"></a>

#### `regenerate_in_daemon` — `private` ([L896–L975](../../../../src/hyprpilot/daemon.rs.html#896))

```rust,ignore
fn regenerate_in_daemon( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, sender_client_id: u64, conv_id: i64, )
```

- **What it does**: Executes `regenerate in daemon`; calls `AppConfig::active_provider`, `HistoryDb::delete_last_message_if_role`, `HistoryDb::get_messages`, `HistoryDb::list_conversations`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-398), [`HistoryDb::delete_last_message_if_role`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-delete_last_message_if_role-191), [`HistoryDb::get_messages`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-get_messages-162), [`HistoryDb::list_conversations`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-list_conversations-130), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-359), [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-355), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-405), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349), [`spawn_stream_task`](#fn-src-daemon-rs-spawn_stream_task-978)
- **Called by**: [`handle_daemon_cmd`](#fn-src-daemon-rs-handle_daemon_cmd-544)

<a id="fn-src-daemon-rs-spawn_stream_task-978"></a>

#### `spawn_stream_task` — `private` ([L978–L1082](../../../../src/hyprpilot/daemon.rs.html#978))

```rust,ignore
fn spawn_stream_task( core: &Arc<Mutex<DaemonCore>>, runtime: &Arc<Runtime>, http: &reqwest::Client, provider: crate::storage::config::ProviderProfile, system_prompt: Option<String>, history_msgs: Vec<AiMessage>, conv_id: i64, mut abort_rx: oneshot::Receiver<()>, )
```

- **What it does**: Spawns background async/OS task for `spawn stream task`; calls `DaemonCore::broadcast`, `ResponseStats::format_compact`, `HistoryDb::add_message`, `DaemonCore::broadcast_global`.
- **Calls**: [`DaemonCore::broadcast`](#fn-src-daemon-rs-daemoncore-broadcast-355), [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-58), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-115), [`DaemonCore::broadcast_global`](#fn-src-daemon-rs-daemoncore-broadcast_global-359), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-87)
- **Called by**: [`start_prompt_in_daemon`](#fn-src-daemon-rs-start_prompt_in_daemon-790), [`regenerate_in_daemon`](#fn-src-daemon-rs-regenerate_in_daemon-896)

<a id="fn-src-daemon-rs-daemonhandle-from_sender-1090"></a>

#### `DaemonHandle::from_sender` — `pub` ([L1090–L1092](../../../../src/hyprpilot/daemon.rs.html#1090))

```rust,ignore
pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self
```

- **What it does**: Executes `from sender` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] make_test_client`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-make_test_client-5717)

<a id="fn-src-daemon-rs-daemonhandle-send-1094"></a>

#### `DaemonHandle::send` — `pub` ([L1094–L1096](../../../../src/hyprpilot/daemon.rs.html#1094))

```rust,ignore
pub fn send(&self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send` on `DaemonHandle`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-daemon-rs-connect_or_spawn_daemon-1099"></a>

#### `connect_or_spawn_daemon` — `pub` ([L1099–L1160](../../../../src/hyprpilot/daemon.rs.html#1099))

```rust,ignore
pub fn connect_or_spawn_daemon( role: ClientKind, ) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)>
```

- **What it does**: Establishes connection and initializes client state `connect or spawn daemon`; calls `daemon_socket_path`, `try_connect_matching_build`, `spawn_daemon_process`.
- **Calls**: [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-273), [`try_connect_matching_build`](#fn-src-daemon-rs-try_connect_matching_build-1162), [`spawn_daemon_process`](#fn-src-daemon-rs-spawn_daemon_process-1197)
- **Called by**: [`NativeChatPane::new_with_sync`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-68), [`TuiClient::connect`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-612)

<a id="fn-src-daemon-rs-try_connect_matching_build-1162"></a>

#### `try_connect_matching_build` — `private` ([L1162–L1195](../../../../src/hyprpilot/daemon.rs.html#1162))

```rust,ignore
fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<UnixStream>>
```

- **What it does**: Executes `try connect matching build`.
- **Calls**: *none (leaf)*
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1099)

<a id="fn-src-daemon-rs-spawn_daemon_process-1197"></a>

#### `spawn_daemon_process` — `private` ([L1197–L1221](../../../../src/hyprpilot/daemon.rs.html#1197))

```rust,ignore
fn spawn_daemon_process() -> Result<()>
```

- **What it does**: Spawns background async/OS task for `spawn daemon process`.
- **Calls**: *none (leaf)*
- **Called by**: [`connect_or_spawn_daemon`](#fn-src-daemon-rs-connect_or_spawn_daemon-1099)

### Unit / Integration Tests

<a id="fn-src-daemon-rs-multi_client_concurrent_chats_and_idle_auto_follow-1229"></a>
- **`multi_client_concurrent_chats_and_idle_auto_follow`** ([L1229–L1307](../../../../src/hyprpilot/daemon.rs.html#1229)) — Automated test verifying: multi client concurrent chats and idle auto follow. Exercises: [`DaemonCore::set_client_view`](#fn-src-daemon-rs-daemoncore-set_client_view-370), [`DaemonCore::conversation_view`](#fn-src-daemon-rs-daemoncore-conversation_view-293), [`DaemonCore::send_to_client`](#fn-src-daemon-rs-daemoncore-send_to_client-364), [`DaemonCore::new`](#fn-src-daemon-rs-daemoncore-new-198)

<a id="file-src-bin-hyprpilotd-rs"></a>

## File: `src/bin/hyprpilotd.rs` (5 lines) — [View Full Source](../../../../src/hyprpilotd/hyprpilotd.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilotd-rs-main-3"></a>

#### `main` — `private` ([L3–L5](../../../../src/hyprpilotd/hyprpilotd.rs.html#3))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `run_daemon`.
- **Calls**: [`run_daemon`](#fn-src-daemon-rs-run_daemon-377)
- **Called by**: *entry point / closure / external*

<a id="file-build-rs"></a>

## File: `build.rs` (23 lines) — [View Full Source](../../../../src/hyprpilot_build/build.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-build-rs-fnv1a64-3"></a>

#### `fnv1a64` — `private` ([L3–L9](../../../../src/hyprpilot_build/build.rs.html#3))

```rust,ignore
fn fnv1a64(mut hash: u64, bytes: &[u8]) -> u64
```

- **What it does**: Executes `fnv1a64`.
- **Calls**: *none (leaf)*
- **Called by**: [`build.rs::main`](#fn-build-rs-main-11)

<a id="fn-build-rs-main-11"></a>

#### `main` — `private` ([L11–L23](../../../../src/hyprpilot_build/build.rs.html#11))

```rust,ignore
fn main()
```

- **What it does**: Executes `main`; calls `fnv1a64`.
- **Calls**: [`fnv1a64`](#fn-build-rs-fnv1a64-3)
- **Called by**: *entry point / closure / external*

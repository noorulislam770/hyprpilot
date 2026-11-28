# Shared Daemon (`hyprpilotd`), IPC Sockets & Multi-Chat Protocol

[`crate::daemon`] implements `hyprpilotd`, the central coordinator for conversations, configuration, model discovery, and concurrent AI streaming.

![Multi-Chat Concurrent Streaming Sequence](../assets/daemon-sequence.svg)

## Runtime Socket Inventory

| Socket Path | Helper | Owner | Purpose |
| --- | --- | --- | --- |
| `$XDG_RUNTIME_DIR/hyprpilotd.sock` | [`daemon_socket_path`](crate::storage::config::daemon_socket_path) | `hyprpilotd` (`0600`) | Primary JSON-line bidirectional stream (`DaemonCmd` / `DaemonEvent`) for GUI & TUI |
| `$XDG_RUNTIME_DIR/hyprpilot.sock` | [`socket_path`](crate::storage::config::socket_path) | `hyprpilot` GUI (`0600`) | Window visibility & CLI control (`SHOW`, `HIDE`, `QUIT`, `PREVIEW:<path>`) |
| `$XDG_RUNTIME_DIR/hyprpilot-kitty.sock` | `kitty_socket_path` in [`crate::hyprland`] | `kitty` (`hyprpilot-toggle --tui`) | Kitty `kitty @ ls` query to preserve font zoom across window toggles |

## Daemon Startup, Handshake & Stale-Daemon Replacement

Clients obtain a [`DaemonHandle`](crate::daemon::DaemonHandle) and `UnboundedReceiver<DaemonEvent>` via [`connect_or_spawn_daemon`](crate::daemon::connect_or_spawn_daemon):

1. `try_connect_matching_build` connects to `hyprpilotd.sock` (400 ms read timeout) and reads the first line, expecting `DaemonEvent::Hello { build_id }`.
2. If `build_id == BUILD_ID`, the connection is accepted immediately.
3. If `build_id != BUILD_ID` (stale daemon from an older build), the client sends `DaemonCmd::QuitDaemon`, waits up to 1 s for `hyprpilotd.sock` removal, and falls through to spawn.
4. `spawn_daemon_process` locates `hyprpilotd` next to `std::env::current_exe()` (falling back to `<current_exe> --daemon`), detaches via `process_group(0)`, and retries connection up to 60 × 25 ms.
5. On initial connect, `DaemonCore` checks `active_streams.len() == 1`: if exactly one stream is already in flight, the new client automatically attaches its `viewed_conversation_id` to that active stream so opening the other frontend mid-response immediately shows live tokens.

## Multi-Chat Concurrency & Idle Auto-Follow

Inside `DaemonCore`:
- **Independent Client Viewports**: Each connected client has a `ClientSlot { id, tx, viewed_conversation_id: Option<i64> }`. Calling `DaemonCmd::SelectConversation { conversation_id }` updates *only* that client's `viewed_conversation_id` and sends `DaemonEvent::ConversationSync` to that client—never interrupting any active stream.
- **Concurrent Streams Map**: `active_streams: HashMap<i64, ActiveStream>` holds one entry per actively generating conversation, each with its own `accumulated_reply: String` and `abort_tx: Option<oneshot::Sender<()>>`.
- **Per-Chat Guard**: `SendPrompt` only rejects a duplicate prompt if `requested_conv_id` is *already* in `active_streams`. Switching to any other chat (or `None` / New chat) allows launching an independent concurrent stream immediately.
- **Idle Auto-Follow (`auto_follow_idle`)**: When a prompt is submitted, `DaemonCore` binds the sender client *and* any peer client currently idle on `"New chat"` (`viewed_conversation_id.is_none()`) to the resulting `conv_id`, and broadcasts `StreamStarted { ..., auto_follow_idle: true }`. Clients viewing a *different* chat (`Some(other_id)`) keep their viewport untouched and animate the active chat in their sidebar.

## Wire Protocol Reference (`DaemonCmd` & `DaemonEvent`)

All messages are single-line UTF-8 JSON objects terminated by `\n`.

### Client -> Daemon ([`DaemonCmd`](crate::daemon::DaemonCmd))

| Variant (`cmd` tag) | Fields | Behavior |
| --- | --- | --- |
| `handshake` | `build_id`, `client_kind` (`"gui"` \| `"tui"`) | Replies with `GlobalSnapshot` + `ConversationSync` for client's `viewed_conversation_id` |
| `get_state` | — | Re-sends `GlobalSnapshot` + `ConversationSync` to requesting client |
| `select_conversation` | `conversation_id: Option<i64>` | Switches client viewport (`None` = New chat) and sends `ConversationSync` (including partial `streaming_reply` if active) |
| `send_prompt` | `conversation_id: Option<i64>`, `prompt` | Creates conversation if `None`, persists user message, binds sender & idle peers, spawns Tokio stream task |
| `regenerate_last` | `conversation_id: i64` | Deletes trailing assistant message in DB and spawns a fresh stream task |
| `stop_stream` | `conversation_id: i64` | Fires `abort_tx` for `conversation_id` only; finalizes partial text or `[Stopped]` |
| `delete_conversation` | `conversation_id: i64` | Aborts stream if active, deletes DB row (`ON DELETE CASCADE`), resets affected clients to `None`, broadcasts `GlobalSnapshot` |
| `select_provider` | `id: String` | Updates `active_provider_id` in `config.toml`; auto-fetches models if cache empty |
| `select_model` | `model: String` | Updates active provider's `model` in `config.toml` and broadcasts `GlobalSnapshot` |
| `fetch_models` | — | Runs [`fetch_available_models`](crate::ai::models::fetch_available_models) asynchronously and picks recommended lightweight model |
| `toggle_linux_quick` / `set_linux_quick` | `enabled` (for `set_*`) | Toggles/sets `linux_quick_mode` in `config.toml` and broadcasts `GlobalSnapshot` |
| `set_preview_side` / `set_pane_ratios` / `update_keybind` / `reset_keybinds` / `toggle_auto_preview` / `toggle_zen_mode` / `toggle_start_mode` / `toggle_show_tips` | TUI config fields | Persists changes to `tui.toml` and broadcasts `GlobalSnapshot` |
| `reload_config` | — | Reloads `config.toml` from disk (called after GUI Settings save) and broadcasts `GlobalSnapshot` |
| `quit_daemon` | — | Broadcasts `DaemonEvent::Shutdown`, removes `hyprpilotd.sock`, and exits `0` |

### Daemon -> Client ([`DaemonEvent`](crate::daemon::DaemonEvent))

| Variant (`ev` tag) | Delivery | Purpose |
| --- | --- | --- |
| `hello` | Unicast on accept | Carries `build_id` for stale-daemon detection |
| `global_snapshot` | Unicast / Broadcast | Syncs providers, models, `tui_config`, `history`, `active_streams`, and `status` |
| `conversation_sync` | Unicast on attach/switch | Full transcript + `streaming`, `streaming_model`, and `streaming_reply` for the client's viewed chat |
| `stream_started` | Broadcast | Notifies all clients of a new/regenerated stream; idle peers auto-attach if `auto_follow_idle` |
| `stream_delta` | Broadcast | Appends `chunk` to clients currently viewing `conversation_id` |
| `stream_finished` | Broadcast | Finalizes assistant bubble (with `stats` or `error`) on viewing clients; followed by `global_snapshot` |
| `shutdown` | Broadcast | Instructs connected TUI/GUI clients to terminate cleanly |

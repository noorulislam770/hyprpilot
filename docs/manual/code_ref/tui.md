# Code Reference: Ratatui TUI & CLI Tools

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/bin/hyprpilot-tui.rs`](#file-src-bin-hyprpilot-tui-rs) ([src](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 4908 | 10 | 53 | 11 |

<a id="file-src-bin-hyprpilot-tui-rs"></a>

## File: `src/bin/hyprpilot-tui.rs` (4908 lines) — [View Full Source](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)

### Data Structures, Enums & Constants

- **`struct SessionSnapshot`** (`private`, [L44–L68](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#44))
  - *Fields*: `provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `preview_side: String`, `pane_ratios: [u16; 3]`, `keybinds: TuiKeybinds`, `auto_preview_md: bool`, `zen_mode: bool`, `start_mode: String`, `show_tips: bool`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_reply: String`, `status: String`, `providers: Vec<(String, String, String)>, // (id, name, model)`, `models: Vec<String>`, `history: Vec<WireConversation>`, `active_chat_ids: Vec<i64>`
- **`struct CopySection`** (`private`, [L77–L81](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#77))
  - *Fields*: `label: String`, `kind: &'static str`, `content: String`
- **`enum VimMode`** (`private`, [L179–L184](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#179))
  - *Variants*: `Insert`, `Normal`, `Search`, `Command`
- **`enum MouseAction`** (`private`, [L187–L203](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#187))
  - *Variants*: `ToggleMode`, `OpenProvider`, `OpenModel`, `ToggleLinux`, `TogglePreview`, `ToggleZen`, `SwapSide`, `OpenHistory`, `OpenCopy`, `OpenHelp`, `EnterInsert`, `EnterSearch`, `EnterCommand`, `CycleFocus`, `Quit`
- **`enum ResizeDivider`** (`private`, [L206–L210](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#206))
  - *Variants*: `LeftCenter`, `CenterRight`, `PreviewSplit`
- **`enum FocusPane`** (`private`, [L213–L217](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#213))
  - *Variants*: `Chat`, `History`, `Inspector`
- **`struct TuiArtifact`** (`private`, [L220–L224](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#220))
  - *Fields*: `title: String`, `kind: String, // "markdown", "html", "svg", "code"`, `content: String`
- **`enum Modal`** (`private`, [L334–L375](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#334))
  - *Variants*: `None`, `Provider`, `Model`, `History`, `Help`, `MarkdownPicker`, `MarkdownViewer`, `PreviewFull`, `ModelSpecs`, `CopyPicker`, `CopyLines`
- **`struct TerminalGuard`** (`private`, [L377–L377](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#377))
- **`struct TuiClient`** (`private`, [L391–L445](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#391))
  - *Fields*: `daemon: DaemonHandle`, `rx: mpsc::UnboundedReceiver<DaemonEvent>`, `snap: SessionSnapshot`, `input: String`, `scroll_offset: u16`, `last_max_scroll: u16`, `auto_scroll: bool`, `modal: Modal`, `should_quit: bool`, `tick: usize`, `local_notice: Option<String>`, `vim_mode: VimMode`, `focus: FocusPane`, `pending_g: bool`, `pending_w: bool`, `search_query: String`, `search_matches: Vec<usize>`, `search_match_idx: usize`, `command_buf: String`, `preview_open: bool`, `preview_artifacts: Vec<TuiArtifact>`, `preview_idx: usize`, `preview_scroll: u16`, `was_streaming: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-83"></a>

#### `extract_copy_sections` — `private` ([L83–L176](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#83))

```rust,ignore
fn extract_copy_sections(markdown: &str) -> Vec<CopySection>
```

- **What it does**: Extracts structured items from `extract copy sections`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1245), [`[test] extracts_clean_copy_sections_without_tui_borders`](#fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-4643)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_artifacts-226"></a>

#### `extract_artifacts` — `private` ([L226–L281](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#226))

```rust,ignore
fn extract_artifacts(messages: &[WireMessage]) -> Vec<TuiArtifact>
```

- **What it does**: Extracts structured items from `extract artifacts`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-554), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-1419), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-4657)

<a id="fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-283"></a>

#### `has_rich_md_artifact` — `private` ([L283–L292](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#283))

```rust,ignore
fn has_rich_md_artifact(messages: &[WireMessage]) -> bool
```

- **What it does**: Executes `has rich md artifact`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-554), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-4657)

<a id="fn-src-bin-hyprpilot-tui-rs-infer_model_specs-294"></a>

#### `infer_model_specs` — `private` ([L294–L332](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#294))

```rust,ignore
fn infer_model_specs(model: &str, provider_kind: &str) -> (&'static str, &'static str, &'static str)
```

- **What it does**: Executes `infer model specs`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-2659), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-4657)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-380"></a>

#### `TerminalGuard::drop` — `private` ([L380–L388](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#380))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `TerminalGuard`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-448"></a>

#### `TuiClient::connect` — `private` ([L448–L532](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#448))

```rust,ignore
fn connect() -> Result<Self>
```

- **What it does**: Establishes connection and initializes client state `connect` on `TuiClient`; calls `TuiClient::send_cmd`, `connect_or_spawn_daemon`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-534), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1099)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-4524)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-534"></a>

#### `TuiClient::send_cmd` — `private` ([L534–L536](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#534))

```rust,ignore
fn send_cmd(&mut self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send cmd` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-448), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-747), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-894), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-1437), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-1827), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-1953), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2009)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-538"></a>

#### `TuiClient::scroll_chat_up` — `private` ([L538–L541](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#538))

```rust,ignore
fn scroll_chat_up(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat up` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-894), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-1437), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-4819)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-543"></a>

#### `TuiClient::scroll_chat_down` — `private` ([L543–L552](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#543))

```rust,ignore
fn scroll_chat_down(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat down` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-894), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-1437), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497), [`[test] scrolling_down_to_bottom_re_enables_auto_scroll`](#fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-4842)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-554"></a>

#### `TuiClient::poll_server` — `private` ([L554–L717](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#554))

```rust,ignore
fn poll_server(&mut self)
```

- **What it does**: Drains queued events and updates state `poll server` on `TuiClient`; calls `extract_artifacts`, `has_rich_md_artifact`.
- **Calls**: [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-226), [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-283)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-4524), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-4819), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-4858)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-719"></a>

#### `TuiClient::delete_prev_word` — `private` ([L719–L729](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#719))

```rust,ignore
fn delete_prev_word(&mut self)
```

- **What it does**: Deletes persisted record for `delete prev word` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-731"></a>

#### `TuiClient::copy_text_to_clipboard` — `private` ([L731–L745](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#731))

```rust,ignore
fn copy_text_to_clipboard(&mut self, text: &str, notice: &str)
```

- **What it does**: Executes `copy text to clipboard` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-894), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2009)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-747"></a>

#### `TuiClient::trigger_mouse_action` — `private` ([L747–L804](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#747))

```rust,ignore
fn trigger_mouse_action(&mut self, action: MouseAction)
```

- **What it does**: Executes `trigger mouse action` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::send_cmd`, `TuiClient::toggle_artifact_preview`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-1925), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-1939), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-534), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-1419), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-1953), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1245)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-894)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-806"></a>

#### `TuiClient::handle_modal_mouse` — `private` ([L806–L892](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#806))

```rust,ignore
fn handle_modal_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle modal mouse` on `TuiClient`; calls `TuiClient::handle_modal_key`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2009)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-894)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-894"></a>

#### `TuiClient::handle_mouse` — `private` ([L894–L1243](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#894))

```rust,ignore
fn handle_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle mouse` on `TuiClient`; calls `TuiClient::handle_modal_mouse`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_preview_full_modal`, `TuiClient::trigger_mouse_action`.
- **Calls**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-806), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-731), [`TuiClient::open_preview_full_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-1996), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-747), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-534), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-538), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-543), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-4134)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-4524)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1245"></a>

#### `TuiClient::open_copy_modal` — `private` ([L1245–L1270](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1245))

```rust,ignore
fn open_copy_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open copy modal` on `TuiClient`; calls `extract_copy_sections`.
- **Calls**: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-83)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-747), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-1827)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272"></a>

#### `TuiClient::handle_key` — `private` ([L1272–L1417](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1272))

```rust,ignore
fn handle_key(&mut self, code: KeyCode, mods: KeyModifiers)
```

- **What it does**: Dispatches and processes `handle key` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::delete_prev_word`, `TuiClient::scroll_chat_down`, `TuiClient::scroll_chat_up`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2009), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-719), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-543), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-538), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-731), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-1925), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-1939), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-1953), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-1962), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-1419), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-534), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1245), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-1735), [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-1807), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-1437), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-4134)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-4524), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-4858)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-1419"></a>

#### `TuiClient::toggle_artifact_preview` — `private` ([L1419–L1435](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1419))

```rust,ignore
fn toggle_artifact_preview(&mut self)
```

- **What it does**: Toggles state for `toggle artifact preview` on `TuiClient`; calls `extract_artifacts`.
- **Calls**: [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-226)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-747), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-1827)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-1437"></a>

#### `TuiClient::handle_insert_key` — `private` ([L1437–L1495](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1437))

```rust,ignore
fn handle_insert_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle insert key` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_history_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-1925), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-1939), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-1953), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-534), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-538), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-543)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497"></a>

#### `TuiClient::handle_normal_key` — `private` ([L1497–L1733](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1497))

```rust,ignore
fn handle_normal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle normal key` on `TuiClient`; calls `TuiClient::scroll_chat_down`, `TuiClient::scroll_chat_up`, `TuiClient::send_cmd`, `TuiClient::jump_search_match`.
- **Calls**: [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-543), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-538), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-534), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-1780), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-1419), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-731), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1245), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-1939), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-1925), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-1953)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-1735"></a>

#### `TuiClient::handle_search_key` — `private` ([L1735–L1758](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1735))

```rust,ignore
fn handle_search_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle search key` on `TuiClient`; calls `TuiClient::jump_search_match`, `TuiClient::update_search_matches`.
- **Calls**: [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-1780), [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-1760)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-1760"></a>

#### `TuiClient::update_search_matches` — `private` ([L1760–L1778](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1760))

```rust,ignore
fn update_search_matches(&mut self)
```

- **What it does**: Executes `update search matches` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-1735)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-1780"></a>

#### `TuiClient::jump_search_match` — `private` ([L1780–L1805](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1780))

```rust,ignore
fn jump_search_match(&mut self, forward: bool)
```

- **What it does**: Executes `jump search match` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-1735)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-1807"></a>

#### `TuiClient::handle_command_key` — `private` ([L1807–L1825](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1807))

```rust,ignore
fn handle_command_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle command key` on `TuiClient`; calls `TuiClient::execute_vim_command`.
- **Calls**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-1827)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-1827"></a>

#### `TuiClient::execute_vim_command` — `private` ([L1827–L1923](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1827))

```rust,ignore
fn execute_vim_command(&mut self, raw: &str)
```

- **What it does**: Executes `execute vim command` on `TuiClient`; calls `TuiClient::send_cmd`, `TuiClient::toggle_artifact_preview`, `TuiClient::open_model_modal`, `TuiClient::open_provider_modal`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-534), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-1419), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-1939), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-1925), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-1953), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1245), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-1962), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-1976), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-283)
- **Called by**: [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-1807)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-1925"></a>

#### `TuiClient::open_provider_modal` — `private` ([L1925–L1937](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1925))

```rust,ignore
fn open_provider_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open provider modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-747), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-1437), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-1827), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2009)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-1939"></a>

#### `TuiClient::open_model_modal` — `private` ([L1939–L1951](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1939))

```rust,ignore
fn open_model_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open model modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-747), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-1437), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-1827), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2009)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-1953"></a>

#### `TuiClient::open_history_modal` — `private` ([L1953–L1960](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1953))

```rust,ignore
fn open_history_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open history modal` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-534)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-747), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-1437), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-1497), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-1827)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-1962"></a>

#### `TuiClient::open_markdown_picker` — `private` ([L1962–L1974](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1962))

```rust,ignore
fn open_markdown_picker(&mut self)
```

- **What it does**: Opens modal/resource for `open markdown picker` on `TuiClient`; calls `discover_previewable_files`.
- **Calls**: [`discover_previewable_files`](#fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-4356)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-1827)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-1976"></a>

#### `TuiClient::open_markdown_viewer` — `private` ([L1976–L1994](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1976))

```rust,ignore
fn open_markdown_viewer(&mut self, path_str: &str)
```

- **What it does**: Opens modal/resource for `open markdown viewer` on `TuiClient`; calls `expand_user_path`, `load_preview_lines_for_tui`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`load_preview_lines_for_tui`](#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-4379)
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-1827), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2009)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-1996"></a>

#### `TuiClient::open_preview_full_modal` — `private` ([L1996–L2007](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1996))

```rust,ignore
fn open_preview_full_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open preview full modal` on `TuiClient`; calls `render_markdown_lines`.
- **Calls**: [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-10)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-894)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2009"></a>

#### `TuiClient::handle_modal_key` — `private` ([L2009–L2430](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2009))

```rust,ignore
fn handle_modal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle modal key` on `TuiClient`; calls `TuiClient::open_model_modal`, `TuiClient::open_provider_modal`, `TuiClient::send_cmd`, `TuiClient::copy_text_to_clipboard`.
- **Calls**: [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-1939), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-1925), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-534), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-731), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-1976), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-2432), [`TuiClient::modal_state_mut`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-2448), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-283)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-806), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-2432"></a>

#### `TuiClient::modal_len` — `private` ([L2432–L2446](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2432))

```rust,ignore
fn modal_len(&self) -> usize
```

- **What it does**: Executes `modal len` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2009)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-2448"></a>

#### `TuiClient::modal_state_mut` — `private` ([L2448–L2462](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2448))

```rust,ignore
fn modal_state_mut(&mut self) -> Option<&mut ListState>
```

- **What it does**: Executes `modal state mut` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2009)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-2464"></a>

#### `TuiClient::render_history_sidebar` — `private` ([L2464–L2565](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2464))

```rust,ignore
fn render_history_sidebar(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render history sidebar` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-2567"></a>

#### `TuiClient::render_preview_panel` — `private` ([L2567–L2657](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2567))

```rust,ignore
fn render_preview_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render preview panel` on `TuiClient`; calls `render_markdown_lines`, `html_to_readable_markdown`.
- **Calls**: [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-10), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-147)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-2659), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-2659"></a>

#### `TuiClient::render_inspector_panel` — `private` ([L2659–L2844](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2659))

```rust,ignore
fn render_inspector_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render inspector panel` on `TuiClient`; calls `TuiClient::render_preview_panel`, `infer_model_specs`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-2567), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-294)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846"></a>

#### `TuiClient::render` — `private` ([L2846–L4047](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2846))

```rust,ignore
fn render(&mut self, frame: &mut ratatui::Frame<'_>)
```

- **What it does**: Renders `render` on `TuiClient`; calls `TuiClient::render_preview_panel`, `TuiClient::render_history_sidebar`, `TuiClient::render_inspector_panel`, `wrap_styled_line_preserving_prefix`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-2567), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-2464), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-2659), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-4057), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-4176), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-226), [`key_chip`](#fn-src-bin-hyprpilot-tui-rs-key_chip-4050), [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-4285), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-283), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-10), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-4254), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-294)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-4524)

<a id="fn-src-bin-hyprpilot-tui-rs-key_chip-4050"></a>

#### `key_chip` — `private` ([L4050–L4055](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4050))

```rust,ignore
fn key_chip(key: &str, label: &str) -> Span<'static>
```

- **What it does**: Executes `key chip`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846)

<a id="fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-4057"></a>

#### `wrap_styled_line_preserving_prefix` — `private` ([L4057–L4122](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4057))

```rust,ignore
fn wrap_styled_line_preserving_prefix( line: Line<'static>, prefix_spans_count: usize, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Executes `wrap styled line preserving prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-4176), [`[test] long_prompt_wraps_vertically_without_overflowing`](#fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-4712)

<a id="fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-4124"></a>

#### `strip_transcript_row_prefix` — `private` ([L4124–L4132](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4124))

```rust,ignore
fn strip_transcript_row_prefix(row: &str) -> &str
```

- **What it does**: Executes `strip transcript row prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-4134)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-4134"></a>

#### `extract_pane_selection` — `private` ([L4134–L4174](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4134))

```rust,ignore
fn extract_pane_selection( rows: &[String], anchor: (usize, usize), cursor: (usize, usize), ) -> String
```

- **What it does**: Extracts structured items from `extract pane selection`; calls `strip_transcript_row_prefix`.
- **Calls**: [`strip_transcript_row_prefix`](#fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-4124)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-894), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`[test] pane_selection_strips_borders_and_clamps_to_chat`](#fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-4698)

<a id="fn-src-bin-hyprpilot-tui-rs-render_styled_message-4176"></a>

#### `render_styled_message` — `private` ([L4176–L4252](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4176))

```rust,ignore
fn render_styled_message( out: &mut Vec<Line<'static>>, role: &str, content: &str, model_name: &str, is_streaming: bool, max_width: usize, stats: Option<&ResponseStats>, )
```

- **What it does**: Renders `render styled message`; calls `ResponseStats::format_compact`, `wrap_styled_line_preserving_prefix`, `render_markdown_lines`.
- **Calls**: [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-58), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-4057), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-10)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846), [`[test] markdown_and_code_render_without_panicking`](#fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-4628), [`[test] wrap_preserves_border_prefix_and_styles`](#fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-4676)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_list-4254"></a>

#### `render_modal_list` — `private` ([L4254–L4283](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4254))

```rust,ignore
fn render_modal_list( frame: &mut ratatui::Frame<'_>, title: &str, items: Vec<ListItem<'_>>, state: &mut ListState, )
```

- **What it does**: Renders `render modal list`; calls `centered_rect`.
- **Calls**: [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-4285)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846)

<a id="fn-src-bin-hyprpilot-tui-rs-centered_rect-4285"></a>

#### `centered_rect` — `private` ([L4285–L4302](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4285))

```rust,ignore
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect
```

- **What it does**: Executes `centered rect`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-4254)

<a id="fn-src-bin-hyprpilot-tui-rs-run_oneshot-4304"></a>

#### `run_oneshot` — `private` ([L4304–L4354](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4304))

```rust,ignore
fn run_oneshot(prompt: String) -> Result<()>
```

- **What it does**: Executes `run oneshot`; calls `AppConfig::active_provider`, `HistoryDb::create_conversation`, `HistoryDb::add_message`, `AppConfig::effective_system_prompt`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-398), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-78), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-115), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-405), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-349), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-32), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-221), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-87)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-4524)

<a id="fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-4356"></a>

#### `discover_previewable_files` — `private` ([L4356–L4377](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4356))

```rust,ignore
fn discover_previewable_files() -> Vec<String>
```

- **What it does**: Executes `discover previewable files`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-1962)

<a id="fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-4379"></a>

#### `load_preview_lines_for_tui` — `private` ([L4379–L4400](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4379))

```rust,ignore
fn load_preview_lines_for_tui(path: &std::path::Path, width: usize) -> Result<Vec<Line<'static>>>
```

- **What it does**: Loads persisted data for `load preview lines for tui`; calls `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`, `extract_pdf_text`.
- **Calls**: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-147), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-118), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-10)
- **Called by**: [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-1976)

<a id="fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-4402"></a>

#### `read_stdin_or_path_markdown` — `private` ([L4402–L4427](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4402))

```rust,ignore
fn read_stdin_or_path_markdown(target: &str) -> Result<String>
```

- **What it does**: Executes `read stdin or path markdown`; calls `expand_user_path`, `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-147), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-118)
- **Called by**: [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-4429), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-4469)

<a id="fn-src-bin-hyprpilot-tui-rs-render_file_stdout-4429"></a>

#### `render_file_stdout` — `private` ([L4429–L4437](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4429))

```rust,ignore
fn render_file_stdout(target: &str) -> Result<()>
```

- **What it does**: Renders `render file stdout`; calls `read_stdin_or_path_markdown`, `render_markdown_ansi`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-4402), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-56)
- **Called by**: [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-4439), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-4524)

<a id="fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-4439"></a>

#### `preview_file_terminal` — `private` ([L4439–L4467](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4439))

```rust,ignore
fn preview_file_terminal(target: &str) -> Result<()>
```

- **What it does**: Executes `preview file terminal`; calls `expand_user_path`, `detect_preview_kind`, `inspect_pdf`, `state_dir`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-255), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-81), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-4429)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-4524)

<a id="fn-src-bin-hyprpilot-tui-rs-run_file_viewer-4469"></a>

#### `run_file_viewer` — `private` ([L4469–L4522](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4469))

```rust,ignore
fn run_file_viewer(target: &str) -> Result<()>
```

- **What it does**: Executes `run file viewer`; calls `read_stdin_or_path_markdown`, `render_markdown_lines`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-4402), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-10)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-4524)

<a id="fn-src-bin-hyprpilot-tui-rs-main-4524"></a>

#### `main` — `private` ([L4524–L4606](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4524))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `TuiClient::poll_server`, `TuiClient::render`, `TuiClient::handle_key`, `TuiClient::handle_mouse`.
- **Calls**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-554), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-894), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-377), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-273), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-4429), [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-4439), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-4469), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`run_oneshot`](#fn-src-bin-hyprpilot-tui-rs-run_oneshot-4304), [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-448)
- **Called by**: *entry point / closure / external*

### Unit / Integration Tests

<a id="fn-src-bin-hyprpilot-tui-rs-word_delete_removes_last_word_cleanly-4613"></a>
- **`word_delete_removes_last_word_cleanly`** ([L4613–L4625](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4613)) — Automated test verifying: word delete removes last word cleanly. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-4628"></a>
- **`markdown_and_code_render_without_panicking`** ([L4628–L4640](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4628)) — Automated test verifying: markdown and code render without panicking. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-4176)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-4643"></a>
- **`extracts_clean_copy_sections_without_tui_borders`** ([L4643–L4654](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4643)) — Automated test verifying: extracts clean copy sections without tui borders. Exercises: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-83)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-4657"></a>
- **`extracts_markdown_artifacts_and_infers_model_specs`** ([L4657–L4673](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4657)) — Automated test verifying: extracts markdown artifacts and infers model specs. Exercises: [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-283), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-226), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-294)
<a id="fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-4676"></a>
- **`wrap_preserves_border_prefix_and_styles`** ([L4676–L4695](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4676)) — Automated test verifying: wrap preserves border prefix and styles. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-4176)
<a id="fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-4698"></a>
- **`pane_selection_strips_borders_and_clamps_to_chat`** ([L4698–L4709](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4698)) — Automated test verifying: pane selection strips borders and clamps to chat. Exercises: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-4134)
<a id="fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-4712"></a>
- **`long_prompt_wraps_vertically_without_overflowing`** ([L4712–L4726](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4712)) — Automated test verifying: long prompt wraps vertically without overflowing. Exercises: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-4057)
<a id="fn-src-bin-hyprpilot-tui-rs-make_test_client-4728"></a>
- **`make_test_client`** ([L4728–L4816](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4728)) — Automated test verifying: make test client. Exercises: [`DaemonHandle::from_sender`](../daemon/index.html#fn-src-daemon-rs-daemonhandle-from_sender-1090)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-4819"></a>
- **`scrolling_up_during_stream_keeps_scroll_position`** ([L4819–L4839](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4819)) — Automated test verifying: scrolling up during stream keeps scroll position. Exercises: [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-538), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-554)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-4842"></a>
- **`scrolling_down_to_bottom_re_enables_auto_scroll`** ([L4842–L4855](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4842)) — Automated test verifying: scrolling down to bottom re enables auto scroll. Exercises: [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-543)
<a id="fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-4858"></a>
- **`client_mirrors_idle_stream_and_allows_switching_chats`** ([L4858–L4907](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4858)) — Automated test verifying: client mirrors idle stream and allows switching chats. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-554), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1272)

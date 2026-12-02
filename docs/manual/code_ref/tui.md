# Code Reference: Ratatui TUI & CLI Tools

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/bin/hyprpilot-tui.rs`](#file-src-bin-hyprpilot-tui-rs) ([src](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 7612 | 35 | 81 | 21 |

<a id="file-src-bin-hyprpilot-tui-rs"></a>

## File: `src/bin/hyprpilot-tui.rs` (7612 lines) — [View Full Source](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)

### Data Structures, Enums & Constants

- **`const BORDER_IDLE`** (`pub`, [L26–L26](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#26))
- **`const BORDER_ACTIVE`** (`pub`, [L27–L27](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#27))
- **`const BORDER_HEADER`** (`pub`, [L28–L28](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#28))
- **`const BORDER_WARN`** (`pub`, [L29–L29](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#29))
- **`const RULE_SUBTLE`** (`pub`, [L30–L30](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#30))
- **`const ACCENT_BRAND`** (`pub`, [L33–L33](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#33))
- **`const ACCENT_BRAND_BG`** (`pub`, [L34–L34](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#34))
- **`const ACCENT_PRIMARY`** (`pub`, [L35–L35](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#35))
- **`const ACCENT_SECONDARY`** (`pub`, [L36–L36](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#36))
- **`const ACCENT_WARM`** (`pub`, [L37–L37](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#37))
- **`const ACCENT_OK`** (`pub`, [L38–L38](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#38))
- **`const TEXT_PRIMARY`** (`pub`, [L41–L41](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#41))
- **`const TEXT_SECONDARY`** (`pub`, [L42–L42](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#42))
- **`const TEXT_MUTED`** (`pub`, [L43–L43](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#43))
- **`const BG_SELECT`** (`pub`, [L45–L45](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#45))
- **`const BG_COPY_PILL`** (`pub`, [L46–L46](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#46))
- **`const BG_BADGE_INFO`** (`pub`, [L47–L47](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#47))
- **`const BG_BADGE_LIVE`** (`pub`, [L48–L48](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#48))
- **`const BG_CHIP_KEY`** (`pub`, [L49–L49](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#49))
- **`const BG_CHIP_LABEL`** (`pub`, [L50–L50](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#50))
- **`const SCROLL_TRACK`** (`pub`, [L52–L52](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#52))
- **`const SCROLL_THUMB`** (`pub`, [L53–L53](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#53))
- **`struct SessionSnapshot`** (`private`, [L267–L293](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#267))
  - *Fields*: `provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `preview_side: String`, `pane_ratios: [u16; 3]`, `keybinds: TuiKeybinds`, `auto_preview_md: bool`, `zen_mode: bool`, `start_mode: String`, `show_tips: bool`, `layout_names: Vec<String>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_reply: String`, `status: String`, `providers: Vec<(String, String, String)>, // (id, name, model)`, `models: Vec<String>`, `history: Vec<WireConversation>`, `active_chat_ids: Vec<i64>`
- **`struct CopySection`** (`private`, [L302–L306](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#302))
  - *Fields*: `label: String`, `kind: &'static str`, `content: String`
- **`enum VimMode`** (`private`, [L404–L409](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#404))
  - *Variants*: `Insert`, `Normal`, `Search`, `Command`
- **`enum MouseAction`** (`private`, [L412–L429](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#412))
  - *Variants*: `ToggleMode`, `OpenProvider`, `OpenModel`, `ToggleLinux`, `TogglePreview`, `ToggleZen`, `SwapSide`, `OpenHistory`, `OpenCopy`, `OpenHelp`, `EnterInsert`, `EnterSearch`, `EnterCommand`, `CycleFocus`, `StopStream`, `Quit`
- **`enum ResizeDivider`** (`private`, [L432–L436](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#432))
  - *Variants*: `LeftCenter`, `CenterRight`, `PreviewSplit`
- **`enum FocusPane`** (`private`, [L439–L443](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#439))
  - *Variants*: `Chat`, `History`, `Inspector`
- **`struct TuiArtifact`** (`private`, [L446–L450](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#446))
  - *Fields*: `title: String`, `kind: String, // "markdown", "html", "svg", "code"`, `content: String`
- **`enum Modal`** (`private`, [L560–L601](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#560))
  - *Variants*: `None`, `Provider`, `Model`, `History`, `Help`, `MarkdownPicker`, `MarkdownViewer`, `PreviewFull`, `ModelSpecs`, `CopyPicker`, `CopyLines`
- **`struct TerminalGuard`** (`private`, [L606–L606](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#606))
  - *Purpose*: Owns raw mode + the alternate screen. Created *before* any terminal mode change so an early `?` return, or a panic (via the hook installed in `TerminalGuard::enter`), always restores the user's shell.
- **`type DaemonConn`** (`private`, [L664–L664](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#664))
- **`struct ConnState`** (`private`, [L668–L677](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#668))
  - *Purpose*: Connection bookkeeping that keeps the render loop responsive while the daemon is away.
  - *Fields*: `reconnect: Option<std::sync::mpsc::Receiver<Option<DaemonConn>>>`, `next_attempt: Option<std::time::Instant>`, `attempts: u32`, `disconnected: bool`, `pending_since: Option<std::time::Instant>`
- **`const PENDING_SEND_TIMEOUT`** (`private`, [L681–L681](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#681))
  - *Purpose*: A prompt the daemon never acknowledges (dropped, rejected, daemon busy) must not lock the input forever.
- **`struct TuiClient`** (`private`, [L683–L763](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#683))
  - *Fields*: `daemon: DaemonHandle`, `rx: mpsc::UnboundedReceiver<DaemonEvent>`, `snap: SessionSnapshot`, `input: String`, `input_cursor: usize`, `prompt_history: Vec<String>`, `prompt_history_idx: Option<usize>`, `first_global_sync: bool`, `pending_send: bool`, `conn: ConnState`, `branch_target: Option<(i64, usize)>`, `scroll_offset: u16`, `last_max_scroll: u16`, `auto_scroll: bool`, `modal: Modal`, `modal_filter: String`, `modal_filter_active: bool`, `modal_copy_preview_scroll: u16`, `modal_max_scroll: u16`, `modal_body_height: u16`, `should_quit: bool`, `tick: usize`, `local_notice: Option<String>`, `vim_mode: VimMode`

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59"></a>

#### `truncate_ellipsis` — `private` ([L59–L69](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#59))

```rust,ignore
fn truncate_ellipsis(s: &str, max_cols: usize) -> String
```

- **What it does**: Truncate `s` to at most `max_chars` display characters, appending `'…'` when clipped. Truncates `s` to `max_cols` terminal columns, ending in `…` when shortened. Wide (CJK, emoji) characters count as two columns.
- **Calls**: [`truncate_to_width`](../ai_and_preview/index.html#fn-src-markdown-rs-truncate_to_width-707)
- **Called by**: [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3420), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-3686), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-3866), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-6355), [`[test] truncate_ellipsis_handles_bounds_and_unicode`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-7293)

<a id="fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72"></a>

#### `render_inner_scrollbar` — `private` ([L72–L93](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#72))

```rust,ignore
fn render_inner_scrollbar( frame: &mut ratatui::Frame<'_>, inner_area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar directly along the right edge of `inner_area`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3420), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-3686), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-6515)

<a id="fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96"></a>

#### `render_scrollbar` — `private` ([L96–L114](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#96))

```rust,ignore
fn render_scrollbar( frame: &mut ratatui::Frame<'_>, area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar inside a bordered `Block` (`area` includes top/bottom border rows).
- **Calls**: [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-3866), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154)

<a id="fn-src-bin-hyprpilot-tui-rs-key_matches-116"></a>

#### `key_matches` — `private` ([L116–L140](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#116))

```rust,ignore
fn key_matches(code: KeyCode, binding: &str) -> bool
```

- **What it does**: Executes `key matches`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-142"></a>

#### `extract_fenced_blocks` — `private` ([L142–L167](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#142))

```rust,ignore
fn extract_fenced_blocks(content: &str) -> Vec<String>
```

- **What it does**: Extracts structured items from `extract fenced blocks`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170"></a>

#### `render_modal_shell` — `private` ([L170–L192](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#170))

```rust,ignore
fn render_modal_shell( frame: &mut ratatui::Frame<'_>, area: Rect, title: &str, border_color: Color, title_color: Color, ) -> Rect
```

- **What it does**: Clear a modal region, draw its single outer rounded frame, and return the inner rect.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-6515)

<a id="fn-src-bin-hyprpilot-tui-rs-build_keycap_spans-195"></a>

#### `build_keycap_spans` — `private` ([L195–L224](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#195))

```rust,ignore
fn build_keycap_spans(defs: &[(&str, &str)], max_width: u16) -> Vec<Span<'static>>
```

- **What it does**: Build width-aware two-tone keycap spans (` key ` + `:label `) that never clip mid-chip.
- **Calls**: *none (leaf)*
- **Called by**: [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-227)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_footer-227"></a>

#### `render_modal_footer` — `private` ([L227–L240](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#227))

```rust,ignore
fn render_modal_footer( frame: &mut ratatui::Frame<'_>, rule_area: Rect, bar_area: Rect, chips: &[(&str, &str)], )
```

- **What it does**: Render a 1-row hairline rule and 1-row keycap bar inside a modal's bottom 2 rows.
- **Calls**: [`build_keycap_spans`](#fn-src-bin-hyprpilot-tui-rs-build_keycap_spans-195)
- **Called by**: [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3420), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-6515)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-308"></a>

#### `extract_copy_sections` — `private` ([L308–L401](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#308))

```rust,ignore
fn extract_copy_sections(markdown: &str) -> Vec<CopySection>
```

- **What it does**: Extracts structured items from `extract copy sections`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1887), [`[test] extracts_clean_copy_sections_without_tui_borders`](#fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-6999)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_artifacts-452"></a>

#### `extract_artifacts` — `private` ([L452–L507](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#452))

```rust,ignore
fn extract_artifacts(messages: &[WireMessage]) -> Vec<TuiArtifact>
```

- **What it does**: Extracts structured items from `extract artifacts`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-950), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2102), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7013), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-7366)

<a id="fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-509"></a>

#### `has_rich_md_artifact` — `private` ([L509–L518](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#509))

```rust,ignore
fn has_rich_md_artifact(messages: &[WireMessage]) -> bool
```

- **What it does**: Executes `has rich md artifact`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-950), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7013)

<a id="fn-src-bin-hyprpilot-tui-rs-infer_model_specs-520"></a>

#### `infer_model_specs` — `private` ([L520–L558](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#520))

```rust,ignore
fn infer_model_specs(model: &str, provider_kind: &str) -> (&'static str, &'static str, &'static str)
```

- **What it does**: Executes `infer model specs`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-3866), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7013)

<a id="fn-src-bin-hyprpilot-tui-rs-base64_encode-609"></a>

#### `base64_encode` — `private` ([L609–L621](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#609))

```rust,ignore
fn base64_encode(data: &[u8]) -> String
```

- **What it does**: Standard (RFC 4648) base64, used for OSC 52 clipboard writes.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1261), [`[test] base64_matches_rfc4648_vectors`](#fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-7348)

<a id="fn-src-bin-hyprpilot-tui-rs-restore_terminal-623"></a>

#### `restore_terminal` — `private` ([L623–L631](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#623))

```rust,ignore
fn restore_terminal()
```

- **What it does**: Executes `restore terminal`.
- **Calls**: *none (leaf)*
- **Called by**: [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-634), [`TerminalGuard::drop`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-659)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-634"></a>

#### `TerminalGuard::enter` — `private` ([L634–L655](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#634))

```rust,ignore
fn enter(mouse_and_keys: bool) -> Result<Self>
```

- **What it does**: Executes `enter` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-623)
- **Called by**: [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-6746), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-6838)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-659"></a>

#### `TerminalGuard::drop` — `private` ([L659–L661](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#659))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-623)
- **Called by**: *entry point / closure / external*

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-766"></a>

#### `TuiClient::connect` — `private` ([L766–L875](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#766))

```rust,ignore
fn connect() -> Result<Self>
```

- **What it does**: Establishes connection and initializes client state `connect` on `TuiClient`; calls `TuiClient::send_cmd`, `connect_or_spawn_daemon`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-877), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1568)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-6838)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-877"></a>

#### `TuiClient::send_cmd` — `private` ([L877–L879](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#877))

```rust,ignore
fn send_cmd(&mut self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send cmd` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-766), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1291), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1477), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-2776), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-881"></a>

#### `TuiClient::scroll_chat_up` — `private` ([L881–L884](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#881))

```rust,ignore
fn scroll_chat_up(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat up` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1477), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-7202)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-886"></a>

#### `TuiClient::scroll_chat_down` — `private` ([L886–L895](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#886))

```rust,ignore
fn scroll_chat_down(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat down` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1477), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207), [`[test] scrolling_down_to_bottom_re_enables_auto_scroll`](#fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-7225)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-899"></a>

#### `TuiClient::poll_connection` — `private` ([L899–L948](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#899))

```rust,ignore
fn poll_connection(&mut self)
```

- **What it does**: Drives the background reconnect (never blocks the render loop) and expires a prompt the daemon never acknowledged.
- **Calls**: [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1568)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-950)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-950"></a>

#### `TuiClient::poll_server` — `private` ([L950–L1148](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#950))

```rust,ignore
fn poll_server(&mut self)
```

- **What it does**: Drains queued events and updates state `poll server` on `TuiClient`; calls `TuiClient::poll_connection`, `extract_artifacts`, `has_rich_md_artifact`.
- **Calls**: [`TuiClient::poll_connection`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-899), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-452), [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-509)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-6838), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-7202), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-7241), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-7525)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1150"></a>

#### `TuiClient::input_char_len` — `private` ([L1150–L1152](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1150))

```rust,ignore
fn input_char_len(&self) -> usize
```

- **What it does**: Executes `input char len` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1162), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1169), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1180), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1197), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1154"></a>

#### `TuiClient::byte_idx_at_char` — `private` ([L1154–L1160](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1154))

```rust,ignore
fn byte_idx_at_char(&self, char_idx: usize) -> usize
```

- **What it does**: Executes `byte idx at char` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1162), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1169), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1180), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1197)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1162"></a>

#### `TuiClient::insert_char_at_cursor` — `private` ([L1162–L1167](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1162))

```rust,ignore
fn insert_char_at_cursor(&mut self, c: char)
```

- **What it does**: Executes `insert char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1150), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1154)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1169"></a>

#### `TuiClient::delete_char_before_cursor` — `private` ([L1169–L1178](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1169))

```rust,ignore
fn delete_char_before_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char before cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1150), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1154)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1180"></a>

#### `TuiClient::delete_char_at_cursor` — `private` ([L1180–L1189](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1180))

```rust,ignore
fn delete_char_at_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1150), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1154)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1191"></a>

#### `TuiClient::clear_input` — `private` ([L1191–L1195](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1191))

```rust,ignore
fn clear_input(&mut self)
```

- **What it does**: Executes `clear input` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1197"></a>

#### `TuiClient::delete_prev_word` — `private` ([L1197–L1215](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1197))

```rust,ignore
fn delete_prev_word(&mut self)
```

- **What it does**: Deletes persisted record for `delete prev word` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1150), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1154)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1217"></a>

#### `TuiClient::filtered_providers` — `private` ([L1217–L1230](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1217))

```rust,ignore
fn filtered_providers(&self) -> Vec<(String, String, String)>
```

- **What it does**: Executes `filtered providers` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1359), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3388), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1232"></a>

#### `TuiClient::filtered_models` — `private` ([L1232–L1243](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1232))

```rust,ignore
fn filtered_models(&self) -> Vec<String>
```

- **What it does**: Executes `filtered models` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1359), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3388), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1245"></a>

#### `TuiClient::filtered_history` — `private` ([L1245–L1259](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1245))

```rust,ignore
fn filtered_history(&self) -> Vec<WireConversation>
```

- **What it does**: Executes `filtered history` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1359), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3388), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1261"></a>

#### `TuiClient::copy_text_to_clipboard` — `private` ([L1261–L1289](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1261))

```rust,ignore
fn copy_text_to_clipboard(&mut self, text: &str, notice: &str)
```

- **What it does**: Executes `copy text to clipboard` on `TuiClient`; calls `base64_encode`.
- **Calls**: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-609)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1359), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1477), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1291"></a>

#### `TuiClient::trigger_mouse_action` — `private` ([L1291–L1357](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1291))

```rust,ignore
fn trigger_mouse_action(&mut self, action: MouseAction)
```

- **What it does**: Executes `trigger mouse action` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::send_cmd`, `TuiClient::toggle_artifact_preview`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-2744), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-2760), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-877), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2102), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-2776), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1887)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1477), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1359"></a>

#### `TuiClient::handle_modal_mouse` — `private` ([L1359–L1475](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1359))

```rust,ignore
fn handle_modal_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle modal mouse` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::copy_text_to_clipboard`, `TuiClient::filtered_providers`, `TuiClient::filtered_models`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1261), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1217), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1232), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1245)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1477)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1477"></a>

#### `TuiClient::handle_mouse` — `private` ([L1477–L1885](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1477))

```rust,ignore
fn handle_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle mouse` on `TuiClient`; calls `TuiClient::handle_modal_mouse`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_preview_full_modal`, `TuiClient::trigger_mouse_action`.
- **Calls**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1359), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1261), [`TuiClient::open_preview_full_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-2821), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1291), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-877), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-881), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-886), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-6313)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-6838)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1887"></a>

#### `TuiClient::open_copy_modal` — `private` ([L1887–L1912](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1887))

```rust,ignore
fn open_copy_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open copy modal` on `TuiClient`; calls `extract_copy_sections`.
- **Calls**: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-308)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1291), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914"></a>

#### `TuiClient::handle_key` — `private` ([L1914–L2100](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1914))

```rust,ignore
fn handle_key(&mut self, code: KeyCode, mods: KeyModifiers)
```

- **What it does**: Dispatches and processes `handle key` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::delete_prev_word`, `TuiClient::scroll_chat_down`, `TuiClient::clear_input`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1197), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-886), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1191), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-881), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1150), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1291), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1162), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1261), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-2744), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-2760), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-2776), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-2787), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2102), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-877), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1887), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2461), [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2564), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-6313)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-6838), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-7241), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-7525)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2102"></a>

#### `TuiClient::toggle_artifact_preview` — `private` ([L2102–L2118](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2102))

```rust,ignore
fn toggle_artifact_preview(&mut self)
```

- **What it does**: Toggles state for `toggle artifact preview` on `TuiClient`; calls `extract_artifacts`.
- **Calls**: [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-452)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1291), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120"></a>

#### `TuiClient::handle_insert_key` — `private` ([L2120–L2205](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2120))

```rust,ignore
fn handle_insert_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle insert key` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_history_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-2744), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-2760), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-2776), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-877), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1191), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1150), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1180), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1169), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-881), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-886), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1162)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-7304)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207"></a>

#### `TuiClient::handle_normal_key` — `private` ([L2207–L2459](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2207))

```rust,ignore
fn handle_normal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle normal key` on `TuiClient`; calls `TuiClient::trigger_mouse_action`, `TuiClient::toggle_artifact_preview`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_copy_modal`.
- **Calls**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1291), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2102), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1261), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1887), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-877), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-886), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-881), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2547), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-2760), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-2744), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-2776), [`key_matches`](#fn-src-bin-hyprpilot-tui-rs-key_matches-116)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2461"></a>

#### `TuiClient::handle_search_key` — `private` ([L2461–L2486](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2461))

```rust,ignore
fn handle_search_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle search key` on `TuiClient`; calls `TuiClient::jump_to_match_idx`, `TuiClient::update_search_matches`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2531), [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2488)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2488"></a>

#### `TuiClient::update_search_matches` — `private` ([L2488–L2529](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2488))

```rust,ignore
fn update_search_matches(&mut self)
```

- **What it does**: Executes `update search matches` on `TuiClient`; calls `render_styled_message`.
- **Calls**: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-6355)
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2461)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2531"></a>

#### `TuiClient::jump_to_match_idx` — `private` ([L2531–L2545](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2531))

```rust,ignore
fn jump_to_match_idx(&mut self, idx: usize)
```

- **What it does**: Executes `jump to match idx` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2461), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2547)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2547"></a>

#### `TuiClient::jump_search_match` — `private` ([L2547–L2562](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2547))

```rust,ignore
fn jump_search_match(&mut self, forward: bool)
```

- **What it does**: Executes `jump search match` on `TuiClient`; calls `TuiClient::jump_to_match_idx`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2531)
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2564"></a>

#### `TuiClient::handle_command_key` — `private` ([L2564–L2582](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2564))

```rust,ignore
fn handle_command_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle command key` on `TuiClient`; calls `TuiClient::execute_vim_command`.
- **Calls**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2586"></a>

#### `TuiClient::start_branch_edit` — `private` ([L2586–L2624](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2586))

```rust,ignore
fn start_branch_edit(&mut self, arg: &str)
```

- **What it does**: `:edit [N]`: loads your Nth prompt of this chat (1-based, default the last) into the input; Enter then resends it as a new branch, keeping the original chat intact.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626"></a>

#### `TuiClient::execute_vim_command` — `private` ([L2626–L2742](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2626))

```rust,ignore
fn execute_vim_command(&mut self, raw: &str)
```

- **What it does**: Executes `execute vim command` on `TuiClient`; calls `TuiClient::send_cmd`, `TuiClient::toggle_artifact_preview`, `TuiClient::start_branch_edit`, `TuiClient::open_model_modal`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-877), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2102), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2586), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-2760), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-2744), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-2776), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-1887), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-2787), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-2801), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-305)
- **Called by**: [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2564), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-7304)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-2744"></a>

#### `TuiClient::open_provider_modal` — `private` ([L2744–L2758](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2744))

```rust,ignore
fn open_provider_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open provider modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1291), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-2760"></a>

#### `TuiClient::open_model_modal` — `private` ([L2760–L2774](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2760))

```rust,ignore
fn open_model_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open model modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1291), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-2776"></a>

#### `TuiClient::open_history_modal` — `private` ([L2776–L2785](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2776))

```rust,ignore
fn open_history_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open history modal` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-877)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1291), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2207), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-2787"></a>

#### `TuiClient::open_markdown_picker` — `private` ([L2787–L2799](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2787))

```rust,ignore
fn open_markdown_picker(&mut self)
```

- **What it does**: Opens modal/resource for `open markdown picker` on `TuiClient`; calls `discover_previewable_files`.
- **Calls**: [`discover_previewable_files`](#fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-6633)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-2801"></a>

#### `TuiClient::open_markdown_viewer` — `private` ([L2801–L2819](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2801))

```rust,ignore
fn open_markdown_viewer(&mut self, path_str: &str)
```

- **What it does**: Opens modal/resource for `open markdown viewer` on `TuiClient`; calls `expand_user_path`, `load_preview_lines_for_tui`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`load_preview_lines_for_tui`](#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-6656)
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-2821"></a>

#### `TuiClient::open_preview_full_modal` — `private` ([L2821–L2846](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2821))

```rust,ignore
fn open_preview_full_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open preview full modal` on `TuiClient`; calls `render_markdown_lines`, `html_to_readable_markdown`.
- **Calls**: [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-184)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1477)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848"></a>

#### `TuiClient::handle_modal_key` — `private` ([L2848–L3386](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2848))

```rust,ignore
fn handle_modal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle modal key` on `TuiClient`; calls `TuiClient::open_model_modal`, `TuiClient::open_provider_modal`, `TuiClient::send_cmd`, `TuiClient::copy_text_to_clipboard`.
- **Calls**: [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-2760), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-2744), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-877), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1261), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-2801), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3388), [`TuiClient::modal_state_mut`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-3404), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1245), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1217), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1232), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-305)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1359), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3388"></a>

#### `TuiClient::modal_len` — `private` ([L3388–L3402](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3388))

```rust,ignore
fn modal_len(&self) -> usize
```

- **What it does**: Executes `modal len` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1217), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1232), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1245)
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-3404"></a>

#### `TuiClient::modal_state_mut` — `private` ([L3404–L3418](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3404))

```rust,ignore
fn modal_state_mut(&mut self) -> Option<&mut ListState>
```

- **What it does**: Executes `modal state mut` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-2848)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3420"></a>

#### `TuiClient::render_history_sidebar` — `private` ([L3420–L3684](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3420))

```rust,ignore
fn render_history_sidebar(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render history sidebar` on `TuiClient`; calls `truncate_ellipsis`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-227)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-3686"></a>

#### `TuiClient::render_preview_panel` — `private` ([L3686–L3864](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3686))

```rust,ignore
fn render_preview_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render preview panel` on `TuiClient`; calls `truncate_ellipsis`, `render_markdown_lines`, `html_to_readable_markdown`, `prewrap_lines`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-184), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6275), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-3866), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-3866"></a>

#### `TuiClient::render_inspector_panel` — `private` ([L3866–L4152](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3866))

```rust,ignore
fn render_inspector_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render inspector panel` on `TuiClient`; calls `TuiClient::render_preview_panel`, `infer_model_specs`, `truncate_ellipsis`, `render_scrollbar`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-3686), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-520), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154"></a>

#### `TuiClient::render` — `private` ([L4154–L4961](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4154))

```rust,ignore
fn render(&mut self, frame: &mut ratatui::Frame<'_>)
```

- **What it does**: Renders `render` on `TuiClient`; calls `TuiClient::render_preview_panel`, `TuiClient::render_history_sidebar`, `TuiClient::render_inspector_panel`, `TuiClient::render_active_modal`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-3686), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3420), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-3866), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6205), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-6355), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-452), [`extract_fenced_blocks`](#fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-142), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-6177), [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-6144), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-6838), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-7366), [`[test] all_modals_and_history_sidebar_render_with_valid_hitboxes`](#fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-7427), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-7525)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963"></a>

#### `TuiClient::render_active_modal` — `private` ([L4963–L6140](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4963))

```rust,ignore
fn render_active_modal(&mut self, frame: &mut ratatui::Frame<'_>, active_modal: &mut Modal)
```

- **What it does**: Renders `render active modal` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::filtered_models`, `TuiClient::filtered_history`, `centered_rect`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1217), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1232), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1245), [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-6562), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-305), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6275), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-227), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-6515), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-520), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-6286)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_range-6144"></a>

#### `highlight_line_range` — `private` ([L6144–L6175](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6144))

```rust,ignore
fn highlight_line_range(line: &mut Line<'static>, lo: usize, hi: usize, bg: Color)
```

- **What it does**: Executes `highlight line range`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-6177)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-6177"></a>

#### `highlight_line_substring` — `private` ([L6177–L6203](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6177))

```rust,ignore
fn highlight_line_substring(line: &mut Line<'static>, query: &str, bg: Color)
```

- **What it does**: Executes `highlight line substring`; calls `highlight_line_range`.
- **Calls**: [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-6144)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154)

<a id="fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6205"></a>

#### `wrap_styled_line_preserving_prefix` — `private` ([L6205–L6271](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6205))

```rust,ignore
fn wrap_styled_line_preserving_prefix( line: Line<'static>, prefix_spans_count: usize, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Executes `wrap styled line preserving prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6275), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-6355), [`[test] long_prompt_wraps_vertically_without_overflowing`](#fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-7070)

<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6275"></a>

#### `prewrap_lines` — `private` ([L6275–L6283](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6275))

```rust,ignore
fn prewrap_lines(lines: Vec<Line<'static>>, width: usize) -> Vec<Line<'static>>
```

- **What it does**: Wraps every line to `width` columns up front so `lines.len()` equals the rendered row count (scroll limits computed from it then match what a wrapping `Paragraph` displays).
- **Calls**: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6205)
- **Called by**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-3686), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-6286), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-6746), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-7357)

<a id="fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-6286"></a>

#### `wrapped_row_count` — `private` ([L6286–L6295](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6286))

```rust,ignore
fn wrapped_row_count(text: &str, width: usize) -> usize
```

- **What it does**: Rows `text` occupies when word-wrapped to `width` columns.
- **Calls**: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6275)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-7357)

<a id="fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-6297"></a>

#### `strip_transcript_row_prefix` — `private` ([L6297–L6311](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6297))

```rust,ignore
fn strip_transcript_row_prefix(row: &str) -> &str
```

- **What it does**: Executes `strip transcript row prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-6313)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-6313"></a>

#### `extract_pane_selection` — `private` ([L6313–L6353](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6313))

```rust,ignore
fn extract_pane_selection( rows: &[String], anchor: (usize, usize), cursor: (usize, usize), ) -> String
```

- **What it does**: Extracts structured items from `extract pane selection`; calls `strip_transcript_row_prefix`.
- **Calls**: [`strip_transcript_row_prefix`](#fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-6297)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1477), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`[test] pane_selection_strips_borders_and_clamps_to_chat`](#fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-7056)

<a id="fn-src-bin-hyprpilot-tui-rs-render_styled_message-6355"></a>

#### `render_styled_message` — `private` ([L6355–L6513](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6355))

```rust,ignore
fn render_styled_message( out: &mut Vec<Line<'static>>, role: &str, content: &str, model_name: &str, is_streaming: bool, max_width: usize, stats: Option<&ResponseStats>, )
```

- **What it does**: Renders `render styled message`; calls `ResponseStats::format_compact`, `wrap_styled_line_preserving_prefix`, `truncate_ellipsis`, `render_markdown_lines_cached`.
- **Calls**: [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6205), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_markdown_lines_cached`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached-16)
- **Called by**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2488), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154), [`[test] markdown_and_code_render_without_panicking`](#fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-6984), [`[test] wrap_preserves_border_prefix_and_styles`](#fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-7033)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_list-6515"></a>

#### `render_modal_list` — `private` ([L6515–L6560](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6515))

```rust,ignore
fn render_modal_list( frame: &mut ratatui::Frame<'_>, title: &str, items: Vec<ListItem<'_>>, state: &mut ListState, chips: &[(&str, &str)], ) -> Rect
```

- **What it does**: Renders `render modal list`; calls `centered_rect`, `render_modal_shell`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-6562), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-227)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963)

<a id="fn-src-bin-hyprpilot-tui-rs-centered_rect-6562"></a>

#### `centered_rect` — `private` ([L6562–L6579](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6562))

```rust,ignore
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect
```

- **What it does**: Executes `centered rect`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4963), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-6515)

<a id="fn-src-bin-hyprpilot-tui-rs-run_oneshot-6581"></a>

#### `run_oneshot` — `private` ([L6581–L6631](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6581))

```rust,ignore
fn run_oneshot(prompt: String) -> Result<()>
```

- **What it does**: Executes `run oneshot`; calls `AppConfig::active_provider`, `HistoryDb::create_conversation`, `HistoryDb::add_message`, `AppConfig::effective_system_prompt`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-486), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-107), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-152), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-493), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-468), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-34), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-305), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-6838)

<a id="fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-6633"></a>

#### `discover_previewable_files` — `private` ([L6633–L6654](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6633))

```rust,ignore
fn discover_previewable_files() -> Vec<String>
```

- **What it does**: Executes `discover previewable files`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-2787)

<a id="fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-6656"></a>

#### `load_preview_lines_for_tui` — `private` ([L6656–L6677](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6656))

```rust,ignore
fn load_preview_lines_for_tui(path: &std::path::Path, width: usize) -> Result<Vec<Line<'static>>>
```

- **What it does**: Loads persisted data for `load preview lines for tui`; calls `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`, `extract_pdf_text`.
- **Calls**: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-184), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-155), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47)
- **Called by**: [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-2801)

<a id="fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-6679"></a>

#### `read_stdin_or_path_markdown` — `private` ([L6679–L6704](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6679))

```rust,ignore
fn read_stdin_or_path_markdown(target: &str) -> Result<String>
```

- **What it does**: Executes `read stdin or path markdown`; calls `expand_user_path`, `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-184), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-155)
- **Called by**: [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-6706), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-6746)

<a id="fn-src-bin-hyprpilot-tui-rs-render_file_stdout-6706"></a>

#### `render_file_stdout` — `private` ([L6706–L6714](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6706))

```rust,ignore
fn render_file_stdout(target: &str) -> Result<()>
```

- **What it does**: Renders `render file stdout`; calls `read_stdin_or_path_markdown`, `render_markdown_ansi`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-6679), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-105)
- **Called by**: [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-6716), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-6838)

<a id="fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-6716"></a>

#### `preview_file_terminal` — `private` ([L6716–L6744](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6716))

```rust,ignore
fn preview_file_terminal(target: &str) -> Result<()>
```

- **What it does**: Executes `preview file terminal`; calls `expand_user_path`, `detect_preview_kind`, `inspect_pdf`, `state_dir`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-277), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-81), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-6706)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-6838)

<a id="fn-src-bin-hyprpilot-tui-rs-run_file_viewer-6746"></a>

#### `run_file_viewer` — `private` ([L6746–L6800](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6746))

```rust,ignore
fn run_file_viewer(target: &str) -> Result<()>
```

- **What it does**: Executes `run file viewer`; calls `read_stdin_or_path_markdown`, `TerminalGuard::enter`, `prewrap_lines`, `render_markdown_lines`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-6679), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-634), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6275), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-6838)

<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-6807"></a>

#### `oneshot_prompt_from_args` — `private` ([L6807–L6836](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6807))

```rust,ignore
fn oneshot_prompt_from_args(args: &[String]) -> std::result::Result<String, String>
```

- **What it does**: Validates CLI arguments that fall through to one-shot prompt mode and returns the prompt. Without this, a mistyped flag (`--verison`) or a missing file (`notes.md`) would be sent to the AI provider as a prompt and saved to history. Anything starting with `-` is rejected unless the user separates the prompt with `--`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-6838), [`[test] oneshot_args_reject_unknown_flags_and_missing_files`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-6940), [`[test] oneshot_args_accept_plain_prompts_and_double_dash`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-6949)

<a id="fn-src-bin-hyprpilot-tui-rs-main-6838"></a>

#### `main` — `private` ([L6838–L6929](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6838))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `TuiClient::poll_server`, `TuiClient::render`, `TuiClient::handle_key`, `TuiClient::handle_mouse`.
- **Calls**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-950), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1477), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-603), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-295), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-6706), [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-6716), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-6746), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-6807), [`run_oneshot`](#fn-src-bin-hyprpilot-tui-rs-run_oneshot-6581), [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-766), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-634)
- **Called by**: *entry point / closure / external*

### Unit / Integration Tests

<a id="fn-src-bin-hyprpilot-tui-rs-argv-6935"></a>
- **`argv`** ([L6935–L6937](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6935)) — Automated test verifying: argv. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-6940"></a>
- **`oneshot_args_reject_unknown_flags_and_missing_files`** ([L6940–L6946](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6940)) — Automated test verifying: oneshot args reject unknown flags and missing files. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-6807)
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-6949"></a>
- **`oneshot_args_accept_plain_prompts_and_double_dash`** ([L6949–L6966](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6949)) — Automated test verifying: oneshot args accept plain prompts and double dash. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-6807)
<a id="fn-src-bin-hyprpilot-tui-rs-word_delete_removes_last_word_cleanly-6969"></a>
- **`word_delete_removes_last_word_cleanly`** ([L6969–L6981](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6969)) — Automated test verifying: word delete removes last word cleanly. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-6984"></a>
- **`markdown_and_code_render_without_panicking`** ([L6984–L6996](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6984)) — Automated test verifying: markdown and code render without panicking. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-6355)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-6999"></a>
- **`extracts_clean_copy_sections_without_tui_borders`** ([L6999–L7010](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6999)) — Automated test verifying: extracts clean copy sections without tui borders. Exercises: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-308)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7013"></a>
- **`extracts_markdown_artifacts_and_infers_model_specs`** ([L7013–L7030](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7013)) — Automated test verifying: extracts markdown artifacts and infers model specs. Exercises: [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-509), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-452), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-520)
<a id="fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-7033"></a>
- **`wrap_preserves_border_prefix_and_styles`** ([L7033–L7053](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7033)) — Automated test verifying: wrap preserves border prefix and styles. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-6355)
<a id="fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-7056"></a>
- **`pane_selection_strips_borders_and_clamps_to_chat`** ([L7056–L7067](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7056)) — Automated test verifying: pane selection strips borders and clamps to chat. Exercises: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-6313)
<a id="fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-7070"></a>
- **`long_prompt_wraps_vertically_without_overflowing`** ([L7070–L7084](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7070)) — Automated test verifying: long prompt wraps vertically without overflowing. Exercises: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6205)
<a id="fn-src-bin-hyprpilot-tui-rs-make_test_client-7086"></a>
- **`make_test_client`** ([L7086–L7199](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7086)) — Automated test verifying: make test client. Exercises: [`DaemonHandle::from_sender`](../daemon/index.html#fn-src-daemon-rs-daemonhandle-from_sender-1535)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-7202"></a>
- **`scrolling_up_during_stream_keeps_scroll_position`** ([L7202–L7222](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7202)) — Automated test verifying: scrolling up during stream keeps scroll position. Exercises: [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-881), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-950)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-7225"></a>
- **`scrolling_down_to_bottom_re_enables_auto_scroll`** ([L7225–L7238](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7225)) — Automated test verifying: scrolling down to bottom re enables auto scroll. Exercises: [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-886)
<a id="fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-7241"></a>
- **`client_mirrors_idle_stream_and_allows_switching_chats`** ([L7241–L7290](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7241)) — Automated test verifying: client mirrors idle stream and allows switching chats. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-950), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914)
<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-7293"></a>
- **`truncate_ellipsis_handles_bounds_and_unicode`** ([L7293–L7301](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7293)) — Automated test verifying: truncate ellipsis handles bounds and unicode. Exercises: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59)
<a id="fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-7304"></a>
- **`edit_command_branches_from_the_chosen_prompt`** ([L7304–L7345](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7304)) — Automated test verifying: edit command branches from the chosen prompt. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2626), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2120)
<a id="fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-7348"></a>
- **`base64_matches_rfc4648_vectors`** ([L7348–L7354](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7348)) — Automated test verifying: base64 matches rfc4648 vectors. Exercises: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-609)
<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-7357"></a>
- **`prewrap_counts_wrapped_rows_for_scroll_limits`** ([L7357–L7363](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7357)) — Automated test verifying: prewrap counts wrapped rows for scroll limits. Exercises: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6275), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-6286)
<a id="fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-7366"></a>
- **`render_narrow_and_wide_panes_keep_hitboxes_within_bounds`** ([L7366–L7424](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7366)) — Automated test verifying: render narrow and wide panes keep hitboxes within bounds. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-452)
<a id="fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-7427"></a>
- **`all_modals_and_history_sidebar_render_with_valid_hitboxes`** ([L7427–L7522](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7427)) — Automated test verifying: all modals and history sidebar render with valid hitboxes. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154)
<a id="fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-7525"></a>
- **`tui_config_search_cursor_and_fenced_copy_work_accurately`** ([L7525–L7611](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7525)) — Automated test verifying: tui config search cursor and fenced copy work accurately. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-950), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4154), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-1914)

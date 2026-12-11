# Code Reference: Ratatui TUI & CLI Tools

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/bin/hyprpilot-tui.rs`](#file-src-bin-hyprpilot-tui-rs) ([src](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 8386 | 37 | 84 | 21 |

<a id="file-src-bin-hyprpilot-tui-rs"></a>

## File: `src/bin/hyprpilot-tui.rs` (8386 lines) — [View Full Source](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)

### Data Structures, Enums & Constants

- **`const BORDER_IDLE`** (`pub`, [L26–L26](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#26))
- **`const BORDER_ACTIVE`** (`pub`, [L27–L27](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#27))
- **`const BORDER_WARN`** (`pub`, [L28–L28](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#28))
- **`const RULE_SUBTLE`** (`pub`, [L29–L29](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#29))
- **`const ACCENT_BRAND`** (`pub`, [L32–L32](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#32))
- **`const ACCENT_BRAND_BG`** (`pub`, [L33–L33](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#33))
- **`const ACCENT_PRIMARY`** (`pub`, [L34–L34](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#34))
- **`const ACCENT_SECONDARY`** (`pub`, [L35–L35](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#35))
- **`const ACCENT_WARM`** (`pub`, [L36–L36](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#36))
- **`const ACCENT_OK`** (`pub`, [L37–L37](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#37))
- **`const TEXT_PRIMARY`** (`pub`, [L40–L40](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#40))
- **`const TEXT_SECONDARY`** (`pub`, [L41–L41](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#41))
- **`const TEXT_MUTED`** (`pub`, [L42–L42](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#42))
- **`const BG_SELECT`** (`pub`, [L44–L44](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#44))
- **`const BG_COPY_PILL`** (`pub`, [L45–L45](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#45))
- **`const BG_BADGE_INFO`** (`pub`, [L46–L46](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#46))
- **`const BG_BADGE_LIVE`** (`pub`, [L47–L47](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#47))
- **`const BG_CHIP_KEY`** (`pub`, [L48–L48](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#48))
- **`const BG_CHIP_LABEL`** (`pub`, [L49–L49](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#49))
- **`const BG_HEADER`** (`pub`, [L50–L50](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#50))
- **`const SCROLL_TRACK`** (`pub`, [L52–L52](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#52))
- **`const SCROLL_THUMB`** (`pub`, [L53–L53](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#53))
- **`struct SessionSnapshot`** (`private`, [L268–L294](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#268))
  - *Fields*: `provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `preview_side: String`, `pane_ratios: [u16; 3]`, `keybinds: TuiKeybinds`, `auto_preview_md: bool`, `zen_mode: bool`, `start_mode: String`, `show_tips: bool`, `layout_names: Vec<String>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_reply: String`, `status: String`, `providers: Vec<(String, String, String)>, // (id, name, model)`, `models: Vec<String>`, `history: Vec<WireConversation>`, `active_chat_ids: Vec<i64>`
- **`struct CopySection`** (`private`, [L303–L307](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#303))
  - *Fields*: `label: String`, `kind: &'static str`, `content: String`
- **`enum VimMode`** (`private`, [L405–L410](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#405))
  - *Variants*: `Insert`, `Normal`, `Search`, `Command`
- **`enum MouseAction`** (`private`, [L413–L428](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#413))
  - *Variants*: `ToggleMode`, `OpenProvider`, `OpenModel`, `ToggleLinux`, `TogglePreview`, `SwapSide`, `OpenHistory`, `OpenCopy`, `OpenHelp`, `EnterInsert`, `EnterSearch`, `EnterCommand`, `StopStream`, `CheckOrInstallUpdate`
- **`enum ResizeDivider`** (`private`, [L431–L435](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#431))
  - *Variants*: `LeftCenter`, `CenterRight`, `PreviewSplit`
- **`enum FocusPane`** (`private`, [L438–L442](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#438))
  - *Variants*: `Chat`, `History`, `Inspector`
- **`struct TuiArtifact`** (`private`, [L445–L449](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#445))
  - *Fields*: `title: String`, `kind: String, // "markdown", "html", "svg", "code"`, `content: String`
- **`enum TuiUpdateEvent`** (`private`, [L559–L563](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#559))
  - *Variants*: `CheckFinished`, `InstallProgress`, `InstallFinished`
- **`enum UpdateModalState`** (`private`, [L565–L582](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#565))
  - *Variants*: `Checking`, `UpToDate`, `Available`, `Installing`, `Installed`, `Error`
- **`enum Modal`** (`private`, [L584–L632](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#584))
  - *Variants*: `None`, `Provider`, `Model`, `History`, `Help`, `MarkdownPicker`, `MarkdownViewer`, `PreviewFull`, `ModelSpecs`, `CopyPicker`, `CopyLines`, `EditPicker`, `Update`
- **`struct TerminalGuard`** (`private`, [L637–L637](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#637))
  - *Purpose*: Owns raw mode + the alternate screen. Created *before* any terminal mode change so an early `?` return, or a panic (via the hook installed in `TerminalGuard::enter`), always restores the user's shell.
- **`type DaemonConn`** (`private`, [L695–L695](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#695))
- **`struct ConnState`** (`private`, [L699–L708](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#699))
  - *Purpose*: Connection bookkeeping that keeps the render loop responsive while the daemon is away.
  - *Fields*: `reconnect: Option<std::sync::mpsc::Receiver<Option<DaemonConn>>>`, `next_attempt: Option<std::time::Instant>`, `attempts: u32`, `disconnected: bool`, `pending_since: Option<std::time::Instant>`
- **`const PENDING_SEND_TIMEOUT`** (`private`, [L712–L712](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#712))
  - *Purpose*: A prompt the daemon never acknowledges (dropped, rejected, daemon busy) must not lock the input forever.
- **`struct TuiClient`** (`private`, [L714–L800](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#714))
  - *Fields*: `daemon: DaemonHandle`, `rx: mpsc::UnboundedReceiver<DaemonEvent>`, `snap: SessionSnapshot`, `input: String`, `input_cursor: usize`, `prompt_history: Vec<String>`, `prompt_history_idx: Option<usize>`, `first_global_sync: bool`, `pending_send: bool`, `conn: ConnState`, `branch_target: Option<(i64, usize)>`, `scroll_offset: u16`, `last_max_scroll: u16`, `auto_scroll: bool`, `modal: Modal`, `modal_filter: String`, `modal_filter_active: bool`, `modal_copy_preview_scroll: u16`, `modal_max_scroll: u16`, `modal_body_height: u16`, `should_quit: bool`, `tick: usize`, `local_notice: Option<String>`, `vim_mode: VimMode`

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59"></a>

#### `truncate_ellipsis` — `private` ([L59–L69](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#59))

```rust,ignore
fn truncate_ellipsis(s: &str, max_cols: usize) -> String
```

- **What it does**: Truncate `s` to at most `max_chars` display characters, appending `'…'` when clipped. Truncates `s` to `max_cols` terminal columns, ending in `…` when shortened. Wide (CJK, emoji) characters count as two columns.
- **Calls**: [`truncate_to_width`](../ai_and_preview/index.html#fn-src-markdown-rs-truncate_to_width-707)
- **Called by**: [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3949), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4223), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4403), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7111), [`[test] truncate_ellipsis_handles_bounds_and_unicode`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-8054)

<a id="fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72"></a>

#### `render_inner_scrollbar` — `private` ([L72–L93](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#72))

```rust,ignore
fn render_inner_scrollbar( frame: &mut ratatui::Frame<'_>, inner_area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar directly along the right edge of `inner_area`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3949), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4223), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7277)

<a id="fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96"></a>

#### `render_scrollbar` — `private` ([L96–L114](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#96))

```rust,ignore
fn render_scrollbar( frame: &mut ratatui::Frame<'_>, area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar inside a bordered `Block` (`area` includes top/bottom border rows).
- **Calls**: [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4403), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687)

<a id="fn-src-bin-hyprpilot-tui-rs-key_matches-116"></a>

#### `key_matches` — `private` ([L116–L140](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#116))

```rust,ignore
fn key_matches(code: KeyCode, binding: &str) -> bool
```

- **What it does**: Executes `key matches`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-142"></a>

#### `extract_fenced_blocks` — `private` ([L142–L167](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#142))

```rust,ignore
fn extract_fenced_blocks(content: &str) -> Vec<String>
```

- **What it does**: Extracts structured items from `extract fenced blocks`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170"></a>

#### `render_modal_shell` — `private` ([L170–L192](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#170))

```rust,ignore
fn render_modal_shell( frame: &mut ratatui::Frame<'_>, area: Rect, title: &str, border_color: Color, title_color: Color, ) -> Rect
```

- **What it does**: Clear a modal region, draw its single outer rounded frame, and return the inner rect.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7277)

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
- **Called by**: [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3949), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7277)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-309"></a>

#### `extract_copy_sections` — `private` ([L309–L402](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#309))

```rust,ignore
fn extract_copy_sections(markdown: &str) -> Vec<CopySection>
```

- **What it does**: Extracts structured items from `extract copy sections`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2058), [`[test] extracts_clean_copy_sections_without_tui_borders`](#fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-7754)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451"></a>

#### `extract_artifacts` — `private` ([L451–L506](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#451))

```rust,ignore
fn extract_artifacts(messages: &[WireMessage]) -> Vec<TuiArtifact>
```

- **What it does**: Extracts structured items from `extract artifacts`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1125), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2273), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7768), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-8134)

<a id="fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-508"></a>

#### `has_rich_md_artifact` — `private` ([L508–L517](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#508))

```rust,ignore
fn has_rich_md_artifact(messages: &[WireMessage]) -> bool
```

- **What it does**: Executes `has rich md artifact`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1125), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7768)

<a id="fn-src-bin-hyprpilot-tui-rs-infer_model_specs-519"></a>

#### `infer_model_specs` — `private` ([L519–L557](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#519))

```rust,ignore
fn infer_model_specs(model: &str, provider_kind: &str) -> (&'static str, &'static str, &'static str)
```

- **What it does**: Executes `infer model specs`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4403), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7768)

<a id="fn-src-bin-hyprpilot-tui-rs-base64_encode-640"></a>

#### `base64_encode` — `private` ([L640–L652](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#640))

```rust,ignore
fn base64_encode(data: &[u8]) -> String
```

- **What it does**: Standard (RFC 4648) base64, used for OSC 52 clipboard writes.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1437), [`[test] base64_matches_rfc4648_vectors`](#fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-8116)

<a id="fn-src-bin-hyprpilot-tui-rs-restore_terminal-654"></a>

#### `restore_terminal` — `private` ([L654–L662](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#654))

```rust,ignore
fn restore_terminal()
```

- **What it does**: Executes `restore terminal`.
- **Calls**: *none (leaf)*
- **Called by**: [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-665), [`TerminalGuard::drop`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-690)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-665"></a>

#### `TerminalGuard::enter` — `private` ([L665–L686](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#665))

```rust,ignore
fn enter(mouse_and_keys: bool) -> Result<Self>
```

- **What it does**: Executes `enter` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-654)
- **Called by**: [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-7508), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7600)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-690"></a>

#### `TerminalGuard::drop` — `private` ([L690–L692](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#690))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-654)
- **Called by**: *entry point / closure / external*

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-803"></a>

#### `TuiClient::connect` — `private` ([L803–L919](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#803))

```rust,ignore
fn connect() -> Result<Self>
```

- **What it does**: Establishes connection and initializes client state `connect` on `TuiClient`; calls `TuiClient::send_cmd`, `TuiClient::start_update_check`, `connect_or_spawn_daemon`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1052), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-921), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1636)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7600)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-921"></a>

#### `TuiClient::start_update_check` — `private` ([L921–L934](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#921))

```rust,ignore
fn start_update_check(&mut self, manual: bool)
```

- **What it does**: Executes `start update check` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-803), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-936"></a>

#### `TuiClient::start_update_install` — `private` ([L936–L953](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#936))

```rust,ignore
fn start_update_install(&mut self, info: hyprpilot::updater::UpdateInfo)
```

- **What it does**: Executes `start update install` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-955"></a>

#### `TuiClient::poll_updater` — `private` ([L955–L1050](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#955))

```rust,ignore
fn poll_updater(&mut self)
```

- **What it does**: Drains queued events and updates state `poll updater` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1125)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1052"></a>

#### `TuiClient::send_cmd` — `private` ([L1052–L1054](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1052))

```rust,ignore
fn send_cmd(&mut self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send cmd` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-803), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1648), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3212), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1056"></a>

#### `TuiClient::scroll_chat_up` — `private` ([L1056–L1059](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1056))

```rust,ignore
fn scroll_chat_up(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat up` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1648), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-7963)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1061"></a>

#### `TuiClient::scroll_chat_down` — `private` ([L1061–L1070](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1061))

```rust,ignore
fn scroll_chat_down(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat down` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1648), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386), [`[test] scrolling_down_to_bottom_re_enables_auto_scroll`](#fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-7986)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1074"></a>

#### `TuiClient::poll_connection` — `private` ([L1074–L1123](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1074))

```rust,ignore
fn poll_connection(&mut self)
```

- **What it does**: Drives the background reconnect (never blocks the render loop) and expires a prompt the daemon never acknowledged.
- **Calls**: [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1636)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1125)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1125"></a>

#### `TuiClient::poll_server` — `private` ([L1125–L1324](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1125))

```rust,ignore
fn poll_server(&mut self)
```

- **What it does**: Drains queued events and updates state `poll server` on `TuiClient`; calls `TuiClient::poll_connection`, `TuiClient::poll_updater`, `extract_artifacts`, `has_rich_md_artifact`.
- **Calls**: [`TuiClient::poll_connection`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1074), [`TuiClient::poll_updater`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-955), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451), [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-508)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7600), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-7963), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-8002), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-8299)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1326"></a>

#### `TuiClient::input_char_len` — `private` ([L1326–L1328](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1326))

```rust,ignore
fn input_char_len(&self) -> usize
```

- **What it does**: Executes `input char len` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1338), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1345), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1356), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1373), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1330"></a>

#### `TuiClient::byte_idx_at_char` — `private` ([L1330–L1336](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1330))

```rust,ignore
fn byte_idx_at_char(&self, char_idx: usize) -> usize
```

- **What it does**: Executes `byte idx at char` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1338), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1345), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1356), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1373)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1338"></a>

#### `TuiClient::insert_char_at_cursor` — `private` ([L1338–L1343](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1338))

```rust,ignore
fn insert_char_at_cursor(&mut self, c: char)
```

- **What it does**: Executes `insert char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1326), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1330)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1345"></a>

#### `TuiClient::delete_char_before_cursor` — `private` ([L1345–L1354](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1345))

```rust,ignore
fn delete_char_before_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char before cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1326), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1330)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1356"></a>

#### `TuiClient::delete_char_at_cursor` — `private` ([L1356–L1365](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1356))

```rust,ignore
fn delete_char_at_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1326), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1330)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1367"></a>

#### `TuiClient::clear_input` — `private` ([L1367–L1371](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1367))

```rust,ignore
fn clear_input(&mut self)
```

- **What it does**: Executes `clear input` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1373"></a>

#### `TuiClient::delete_prev_word` — `private` ([L1373–L1391](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1373))

```rust,ignore
fn delete_prev_word(&mut self)
```

- **What it does**: Deletes persisted record for `delete prev word` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1326), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1330)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1393"></a>

#### `TuiClient::filtered_providers` — `private` ([L1393–L1406](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1393))

```rust,ignore
fn filtered_providers(&self) -> Vec<(String, String, String)>
```

- **What it does**: Executes `filtered providers` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1520), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3913), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1408"></a>

#### `TuiClient::filtered_models` — `private` ([L1408–L1419](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1408))

```rust,ignore
fn filtered_models(&self) -> Vec<String>
```

- **What it does**: Executes `filtered models` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1520), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3913), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1421"></a>

#### `TuiClient::filtered_history` — `private` ([L1421–L1435](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1421))

```rust,ignore
fn filtered_history(&self) -> Vec<WireConversation>
```

- **What it does**: Executes `filtered history` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1520), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3913), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1437"></a>

#### `TuiClient::copy_text_to_clipboard` — `private` ([L1437–L1450](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1437))

```rust,ignore
fn copy_text_to_clipboard(&mut self, text: &str, notice: &str)
```

- **What it does**: Executes `copy text to clipboard` on `TuiClient`; calls `base64_encode`.
- **Calls**: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-640)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1520), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1648), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452"></a>

#### `TuiClient::trigger_mouse_action` — `private` ([L1452–L1518](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1452))

```rust,ignore
fn trigger_mouse_action(&mut self, action: MouseAction)
```

- **What it does**: Executes `trigger mouse action` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::send_cmd`, `TuiClient::toggle_artifact_preview`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3180), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3196), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1052), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2273), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3212), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2058), [`TuiClient::start_update_install`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-936), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-921)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1648), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1520"></a>

#### `TuiClient::handle_modal_mouse` — `private` ([L1520–L1646](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1520))

```rust,ignore
fn handle_modal_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle modal mouse` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::copy_text_to_clipboard`, `TuiClient::filtered_providers`, `TuiClient::filtered_models`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1437), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1393), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1408), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1421)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1648)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1648"></a>

#### `TuiClient::handle_mouse` — `private` ([L1648–L2056](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1648))

```rust,ignore
fn handle_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle mouse` on `TuiClient`; calls `TuiClient::handle_modal_mouse`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_preview_full_modal`, `TuiClient::trigger_mouse_action`.
- **Calls**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1520), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1437), [`TuiClient::open_preview_full_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-3257), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1052), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1056), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1061), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7069)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7600)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2058"></a>

#### `TuiClient::open_copy_modal` — `private` ([L2058–L2083](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2058))

```rust,ignore
fn open_copy_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open copy modal` on `TuiClient`; calls `extract_copy_sections`.
- **Calls**: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-309)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085"></a>

#### `TuiClient::handle_key` — `private` ([L2085–L2271](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2085))

```rust,ignore
fn handle_key(&mut self, code: KeyCode, mods: KeyModifiers)
```

- **What it does**: Dispatches and processes `handle key` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::delete_prev_word`, `TuiClient::scroll_chat_down`, `TuiClient::clear_input`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1373), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1061), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1367), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1056), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1326), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1338), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1437), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3180), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3196), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3212), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3223), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2273), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1052), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2058), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2640), [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2743), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7069)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7600), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-8002), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8065), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-8299)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2273"></a>

#### `TuiClient::toggle_artifact_preview` — `private` ([L2273–L2289](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2273))

```rust,ignore
fn toggle_artifact_preview(&mut self)
```

- **What it does**: Toggles state for `toggle artifact preview` on `TuiClient`; calls `extract_artifacts`.
- **Calls**: [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291"></a>

#### `TuiClient::handle_insert_key` — `private` ([L2291–L2384](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2291))

```rust,ignore
fn handle_insert_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle insert key` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_history_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3180), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3196), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3212), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1052), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1367), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1326), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1356), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1345), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1056), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1061), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1338)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8065)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386"></a>

#### `TuiClient::handle_normal_key` — `private` ([L2386–L2638](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2386))

```rust,ignore
fn handle_normal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle normal key` on `TuiClient`; calls `TuiClient::trigger_mouse_action`, `TuiClient::toggle_artifact_preview`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_copy_modal`.
- **Calls**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2273), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1437), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2058), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1052), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1061), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1056), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2726), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3196), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3180), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3212), [`key_matches`](#fn-src-bin-hyprpilot-tui-rs-key_matches-116)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2640"></a>

#### `TuiClient::handle_search_key` — `private` ([L2640–L2665](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2640))

```rust,ignore
fn handle_search_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle search key` on `TuiClient`; calls `TuiClient::jump_to_match_idx`, `TuiClient::update_search_matches`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2710), [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2667)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2667"></a>

#### `TuiClient::update_search_matches` — `private` ([L2667–L2708](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2667))

```rust,ignore
fn update_search_matches(&mut self)
```

- **What it does**: Executes `update search matches` on `TuiClient`; calls `render_styled_message`.
- **Calls**: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7111)
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2640)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2710"></a>

#### `TuiClient::jump_to_match_idx` — `private` ([L2710–L2724](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2710))

```rust,ignore
fn jump_to_match_idx(&mut self, idx: usize)
```

- **What it does**: Executes `jump to match idx` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2640), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2726)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2726"></a>

#### `TuiClient::jump_search_match` — `private` ([L2726–L2741](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2726))

```rust,ignore
fn jump_search_match(&mut self, forward: bool)
```

- **What it does**: Executes `jump search match` on `TuiClient`; calls `TuiClient::jump_to_match_idx`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2710)
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2743"></a>

#### `TuiClient::handle_command_key` — `private` ([L2743–L2761](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2743))

```rust,ignore
fn handle_command_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle command key` on `TuiClient`; calls `TuiClient::execute_vim_command`.
- **Calls**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2765"></a>

#### `TuiClient::start_branch_edit` — `private` ([L2765–L2817](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2765))

```rust,ignore
fn start_branch_edit(&mut self, arg: &str)
```

- **What it does**: `:edit [N]`: loads your Nth prompt of this chat (1-based, default the last) into the input; Enter then resends it as a new branch, keeping the original chat intact.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819"></a>

#### `TuiClient::execute_vim_command` — `private` ([L2819–L3178](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2819))

```rust,ignore
fn execute_vim_command(&mut self, raw: &str)
```

- **What it does**: Executes `execute vim command` on `TuiClient`; calls `TuiClient::send_cmd`, `RecencyGroup::label`, `TuiClient::start_update_check`, `TuiClient::toggle_artifact_preview`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1052), [`RecencyGroup::label`](../gui/index.html#fn-src-ui-native_chat-rs-recencygroup-label-36), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-921), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2273), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2765), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3196), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3180), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3212), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2058), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3223), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3237), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-298), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-302)
- **Called by**: [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2743), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8065)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3180"></a>

#### `TuiClient::open_provider_modal` — `private` ([L3180–L3194](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3180))

```rust,ignore
fn open_provider_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open provider modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3196"></a>

#### `TuiClient::open_model_modal` — `private` ([L3196–L3210](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3196))

```rust,ignore
fn open_model_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open model modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3212"></a>

#### `TuiClient::open_history_modal` — `private` ([L3212–L3221](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3212))

```rust,ignore
fn open_history_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open history modal` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1052)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1452), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2386), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3223"></a>

#### `TuiClient::open_markdown_picker` — `private` ([L3223–L3235](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3223))

```rust,ignore
fn open_markdown_picker(&mut self)
```

- **What it does**: Opens modal/resource for `open markdown picker` on `TuiClient`; calls `discover_previewable_files`.
- **Calls**: [`discover_previewable_files`](#fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-7395)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3237"></a>

#### `TuiClient::open_markdown_viewer` — `private` ([L3237–L3255](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3237))

```rust,ignore
fn open_markdown_viewer(&mut self, path_str: &str)
```

- **What it does**: Opens modal/resource for `open markdown viewer` on `TuiClient`; calls `expand_user_path`, `load_preview_lines_for_tui`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`load_preview_lines_for_tui`](#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-7418)
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-3257"></a>

#### `TuiClient::open_preview_full_modal` — `private` ([L3257–L3282](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3257))

```rust,ignore
fn open_preview_full_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open preview full modal` on `TuiClient`; calls `render_markdown_lines`, `html_to_readable_markdown`.
- **Calls**: [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1648)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284"></a>

#### `TuiClient::handle_modal_key` — `private` ([L3284–L3911](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3284))

```rust,ignore
fn handle_modal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle modal key` on `TuiClient`; calls `TuiClient::open_model_modal`, `TuiClient::open_provider_modal`, `TuiClient::send_cmd`, `TuiClient::copy_text_to_clipboard`.
- **Calls**: [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3196), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3180), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1052), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1437), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3237), [`TuiClient::start_update_install`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-936), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-921), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2765), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3913), [`TuiClient::modal_state_mut`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-3931), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1421), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1393), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1408), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-302)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1520), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3913"></a>

#### `TuiClient::modal_len` — `private` ([L3913–L3929](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3913))

```rust,ignore
fn modal_len(&self) -> usize
```

- **What it does**: Executes `modal len` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1393), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1408), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1421)
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-3931"></a>

#### `TuiClient::modal_state_mut` — `private` ([L3931–L3947](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3931))

```rust,ignore
fn modal_state_mut(&mut self) -> Option<&mut ListState>
```

- **What it does**: Executes `modal state mut` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3284)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3949"></a>

#### `TuiClient::render_history_sidebar` — `private` ([L3949–L4221](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3949))

```rust,ignore
fn render_history_sidebar(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render history sidebar` on `TuiClient`; calls `truncate_ellipsis`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-227)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4223"></a>

#### `TuiClient::render_preview_panel` — `private` ([L4223–L4401](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4223))

```rust,ignore
fn render_preview_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render preview panel` on `TuiClient`; calls `truncate_ellipsis`, `render_markdown_lines`, `html_to_readable_markdown`, `prewrap_lines`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7031), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4403), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4403"></a>

#### `TuiClient::render_inspector_panel` — `private` ([L4403–L4685](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4403))

```rust,ignore
fn render_inspector_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render inspector panel` on `TuiClient`; calls `TuiClient::render_preview_panel`, `infer_model_specs`, `truncate_ellipsis`, `render_scrollbar`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4223), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-519), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687"></a>

#### `TuiClient::render` — `private` ([L4687–L5485](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4687))

```rust,ignore
fn render(&mut self, frame: &mut ratatui::Frame<'_>)
```

- **What it does**: Renders `render` on `TuiClient`; calls `TuiClient::render_preview_panel`, `TuiClient::render_history_sidebar`, `TuiClient::render_inspector_panel`, `TuiClient::render_active_modal`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4223), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3949), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4403), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6961), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7111), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451), [`extract_fenced_blocks`](#fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-142), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-6933), [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-6900), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7600), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-8134), [`[test] all_modals_and_history_sidebar_render_with_valid_hitboxes`](#fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-8197), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-8299)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487"></a>

#### `TuiClient::render_active_modal` — `private` ([L5487–L6896](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5487))

```rust,ignore
fn render_active_modal(&mut self, frame: &mut ratatui::Frame<'_>, active_modal: &mut Modal)
```

- **What it does**: Renders `render active modal` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::filtered_models`, `TuiClient::filtered_history`, `centered_rect`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1393), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1408), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1421), [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-7324), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-302), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7031), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-227), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7277), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-519), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7042)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_range-6900"></a>

#### `highlight_line_range` — `private` ([L6900–L6931](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6900))

```rust,ignore
fn highlight_line_range(line: &mut Line<'static>, lo: usize, hi: usize, bg: Color)
```

- **What it does**: Executes `highlight line range`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-6933)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-6933"></a>

#### `highlight_line_substring` — `private` ([L6933–L6959](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6933))

```rust,ignore
fn highlight_line_substring(line: &mut Line<'static>, query: &str, bg: Color)
```

- **What it does**: Executes `highlight line substring`; calls `highlight_line_range`.
- **Calls**: [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-6900)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687)

<a id="fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6961"></a>

#### `wrap_styled_line_preserving_prefix` — `private` ([L6961–L7027](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6961))

```rust,ignore
fn wrap_styled_line_preserving_prefix( line: Line<'static>, prefix_spans_count: usize, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Executes `wrap styled line preserving prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7031), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7111), [`[test] long_prompt_wraps_vertically_without_overflowing`](#fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-7825)

<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7031"></a>

#### `prewrap_lines` — `private` ([L7031–L7039](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7031))

```rust,ignore
fn prewrap_lines(lines: Vec<Line<'static>>, width: usize) -> Vec<Line<'static>>
```

- **What it does**: Wraps every line to `width` columns up front so `lines.len()` equals the rendered row count (scroll limits computed from it then match what a wrapping `Paragraph` displays).
- **Calls**: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6961)
- **Called by**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4223), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7042), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-7508), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-8125)

<a id="fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7042"></a>

#### `wrapped_row_count` — `private` ([L7042–L7051](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7042))

```rust,ignore
fn wrapped_row_count(text: &str, width: usize) -> usize
```

- **What it does**: Rows `text` occupies when word-wrapped to `width` columns.
- **Calls**: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7031)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-8125)

<a id="fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-7053"></a>

#### `strip_transcript_row_prefix` — `private` ([L7053–L7067](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7053))

```rust,ignore
fn strip_transcript_row_prefix(row: &str) -> &str
```

- **What it does**: Executes `strip transcript row prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7069)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7069"></a>

#### `extract_pane_selection` — `private` ([L7069–L7109](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7069))

```rust,ignore
fn extract_pane_selection( rows: &[String], anchor: (usize, usize), cursor: (usize, usize), ) -> String
```

- **What it does**: Extracts structured items from `extract pane selection`; calls `strip_transcript_row_prefix`.
- **Calls**: [`strip_transcript_row_prefix`](#fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-7053)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1648), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`[test] pane_selection_strips_borders_and_clamps_to_chat`](#fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-7811)

<a id="fn-src-bin-hyprpilot-tui-rs-render_styled_message-7111"></a>

#### `render_styled_message` — `private` ([L7111–L7275](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7111))

```rust,ignore
fn render_styled_message( out: &mut Vec<Line<'static>>, role: &str, content: &str, model_name: &str, is_streaming: bool, max_width: usize, stats: Option<&ResponseStats>, )
```

- **What it does**: Renders `render styled message`; calls `ResponseStats::format_compact`, `wrap_styled_line_preserving_prefix`, `truncate_ellipsis`, `render_markdown_lines_cached`.
- **Calls**: [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6961), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_markdown_lines_cached`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached-16)
- **Called by**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2667), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687), [`[test] markdown_and_code_render_without_panicking`](#fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-7739), [`[test] wrap_preserves_border_prefix_and_styles`](#fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-7788)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_list-7277"></a>

#### `render_modal_list` — `private` ([L7277–L7322](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7277))

```rust,ignore
fn render_modal_list( frame: &mut ratatui::Frame<'_>, title: &str, items: Vec<ListItem<'_>>, state: &mut ListState, chips: &[(&str, &str)], ) -> Rect
```

- **What it does**: Renders `render modal list`; calls `centered_rect`, `render_modal_shell`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-7324), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-227)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487)

<a id="fn-src-bin-hyprpilot-tui-rs-centered_rect-7324"></a>

#### `centered_rect` — `private` ([L7324–L7341](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7324))

```rust,ignore
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect
```

- **What it does**: Executes `centered rect`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5487), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7277)

<a id="fn-src-bin-hyprpilot-tui-rs-run_oneshot-7343"></a>

#### `run_oneshot` — `private` ([L7343–L7393](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7343))

```rust,ignore
fn run_oneshot(prompt: String) -> Result<()>
```

- **What it does**: Executes `run oneshot`; calls `AppConfig::active_provider`, `HistoryDb::create_conversation`, `HistoryDb::add_message`, `AppConfig::effective_system_prompt`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-483), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-200), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-490), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-465), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-359), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7600)

<a id="fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-7395"></a>

#### `discover_previewable_files` — `private` ([L7395–L7416](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7395))

```rust,ignore
fn discover_previewable_files() -> Vec<String>
```

- **What it does**: Executes `discover previewable files`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3223)

<a id="fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-7418"></a>

#### `load_preview_lines_for_tui` — `private` ([L7418–L7439](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7418))

```rust,ignore
fn load_preview_lines_for_tui(path: &std::path::Path, width: usize) -> Result<Vec<Line<'static>>>
```

- **What it does**: Loads persisted data for `load preview lines for tui`; calls `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`, `extract_pdf_text`.
- **Calls**: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-165), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47)
- **Called by**: [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3237)

<a id="fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-7441"></a>

#### `read_stdin_or_path_markdown` — `private` ([L7441–L7466](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7441))

```rust,ignore
fn read_stdin_or_path_markdown(target: &str) -> Result<String>
```

- **What it does**: Executes `read stdin or path markdown`; calls `expand_user_path`, `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-165)
- **Called by**: [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-7468), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-7508)

<a id="fn-src-bin-hyprpilot-tui-rs-render_file_stdout-7468"></a>

#### `render_file_stdout` — `private` ([L7468–L7476](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7468))

```rust,ignore
fn render_file_stdout(target: &str) -> Result<()>
```

- **What it does**: Renders `render file stdout`; calls `read_stdin_or_path_markdown`, `render_markdown_ansi`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-7441), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-105)
- **Called by**: [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-7478), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7600)

<a id="fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-7478"></a>

#### `preview_file_terminal` — `private` ([L7478–L7506](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7478))

```rust,ignore
fn preview_file_terminal(target: &str) -> Result<()>
```

- **What it does**: Executes `preview file terminal`; calls `expand_user_path`, `detect_preview_kind`, `inspect_pdf`, `state_dir`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-274), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-86), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-7468)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7600)

<a id="fn-src-bin-hyprpilot-tui-rs-run_file_viewer-7508"></a>

#### `run_file_viewer` — `private` ([L7508–L7562](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7508))

```rust,ignore
fn run_file_viewer(target: &str) -> Result<()>
```

- **What it does**: Executes `run file viewer`; calls `read_stdin_or_path_markdown`, `TerminalGuard::enter`, `prewrap_lines`, `render_markdown_lines`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-7441), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-665), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7031), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7600)

<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-7569"></a>

#### `oneshot_prompt_from_args` — `private` ([L7569–L7598](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7569))

```rust,ignore
fn oneshot_prompt_from_args(args: &[String]) -> std::result::Result<String, String>
```

- **What it does**: Validates CLI arguments that fall through to one-shot prompt mode and returns the prompt. Without this, a mistyped flag (`--verison`) or a missing file (`notes.md`) would be sent to the AI provider as a prompt and saved to history. Anything starting with `-` is rejected unless the user separates the prompt with `--`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7600), [`[test] oneshot_args_reject_unknown_flags_and_missing_files`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-7695), [`[test] oneshot_args_accept_plain_prompts_and_double_dash`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-7704)

<a id="fn-src-bin-hyprpilot-tui-rs-main-7600"></a>

#### `main` — `private` ([L7600–L7684](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7600))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `TuiClient::poll_server`, `TuiClient::render`, `TuiClient::handle_key`, `TuiClient::handle_mouse`.
- **Calls**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1125), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1648), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-630), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-292), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-7468), [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-7478), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-7508), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-7569), [`run_oneshot`](#fn-src-bin-hyprpilot-tui-rs-run_oneshot-7343), [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-803), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-665)
- **Called by**: *entry point / closure / external*

### Unit / Integration Tests

<a id="fn-src-bin-hyprpilot-tui-rs-argv-7690"></a>
- **`argv`** ([L7690–L7692](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7690)) — Automated test verifying: argv. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-7695"></a>
- **`oneshot_args_reject_unknown_flags_and_missing_files`** ([L7695–L7701](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7695)) — Automated test verifying: oneshot args reject unknown flags and missing files. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-7569)
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-7704"></a>
- **`oneshot_args_accept_plain_prompts_and_double_dash`** ([L7704–L7721](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7704)) — Automated test verifying: oneshot args accept plain prompts and double dash. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-7569)
<a id="fn-src-bin-hyprpilot-tui-rs-word_delete_removes_last_word_cleanly-7724"></a>
- **`word_delete_removes_last_word_cleanly`** ([L7724–L7736](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7724)) — Automated test verifying: word delete removes last word cleanly. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-7739"></a>
- **`markdown_and_code_render_without_panicking`** ([L7739–L7751](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7739)) — Automated test verifying: markdown and code render without panicking. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7111)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-7754"></a>
- **`extracts_clean_copy_sections_without_tui_borders`** ([L7754–L7765](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7754)) — Automated test verifying: extracts clean copy sections without tui borders. Exercises: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-309)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7768"></a>
- **`extracts_markdown_artifacts_and_infers_model_specs`** ([L7768–L7785](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7768)) — Automated test verifying: extracts markdown artifacts and infers model specs. Exercises: [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-508), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-519)
<a id="fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-7788"></a>
- **`wrap_preserves_border_prefix_and_styles`** ([L7788–L7808](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7788)) — Automated test verifying: wrap preserves border prefix and styles. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7111)
<a id="fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-7811"></a>
- **`pane_selection_strips_borders_and_clamps_to_chat`** ([L7811–L7822](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7811)) — Automated test verifying: pane selection strips borders and clamps to chat. Exercises: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7069)
<a id="fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-7825"></a>
- **`long_prompt_wraps_vertically_without_overflowing`** ([L7825–L7839](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7825)) — Automated test verifying: long prompt wraps vertically without overflowing. Exercises: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6961)
<a id="fn-src-bin-hyprpilot-tui-rs-make_test_client-7841"></a>
- **`make_test_client`** ([L7841–L7960](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7841)) — Automated test verifying: make test client. Exercises: [`DaemonHandle::from_sender`](../daemon/index.html#fn-src-daemon-rs-daemonhandle-from_sender-1603)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-7963"></a>
- **`scrolling_up_during_stream_keeps_scroll_position`** ([L7963–L7983](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7963)) — Automated test verifying: scrolling up during stream keeps scroll position. Exercises: [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1056), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1125)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-7986"></a>
- **`scrolling_down_to_bottom_re_enables_auto_scroll`** ([L7986–L7999](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7986)) — Automated test verifying: scrolling down to bottom re enables auto scroll. Exercises: [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1061)
<a id="fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-8002"></a>
- **`client_mirrors_idle_stream_and_allows_switching_chats`** ([L8002–L8051](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8002)) — Automated test verifying: client mirrors idle stream and allows switching chats. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1125), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085)
<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-8054"></a>
- **`truncate_ellipsis_handles_bounds_and_unicode`** ([L8054–L8062](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8054)) — Automated test verifying: truncate ellipsis handles bounds and unicode. Exercises: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59)
<a id="fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8065"></a>
- **`edit_command_branches_from_the_chosen_prompt`** ([L8065–L8113](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8065)) — Automated test verifying: edit command branches from the chosen prompt. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2819), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2291)
<a id="fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-8116"></a>
- **`base64_matches_rfc4648_vectors`** ([L8116–L8122](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8116)) — Automated test verifying: base64 matches rfc4648 vectors. Exercises: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-640)
<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-8125"></a>
- **`prewrap_counts_wrapped_rows_for_scroll_limits`** ([L8125–L8131](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8125)) — Automated test verifying: prewrap counts wrapped rows for scroll limits. Exercises: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7031), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7042)
<a id="fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-8134"></a>
- **`render_narrow_and_wide_panes_keep_hitboxes_within_bounds`** ([L8134–L8194](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8134)) — Automated test verifying: render narrow and wide panes keep hitboxes within bounds. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451)
<a id="fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-8197"></a>
- **`all_modals_and_history_sidebar_render_with_valid_hitboxes`** ([L8197–L8296](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8197)) — Automated test verifying: all modals and history sidebar render with valid hitboxes. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687)
<a id="fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-8299"></a>
- **`tui_config_search_cursor_and_fenced_copy_work_accurately`** ([L8299–L8385](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8299)) — Automated test verifying: tui config search cursor and fenced copy work accurately. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1125), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4687), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2085)

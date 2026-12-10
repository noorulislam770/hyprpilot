# Code Reference: Ratatui TUI & CLI Tools

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/bin/hyprpilot-tui.rs`](#file-src-bin-hyprpilot-tui-rs) ([src](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 8292 | 37 | 84 | 21 |

<a id="file-src-bin-hyprpilot-tui-rs"></a>

## File: `src/bin/hyprpilot-tui.rs` (8292 lines) — [View Full Source](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)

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
- **`struct TuiClient`** (`private`, [L714–L799](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#714))
  - *Fields*: `daemon: DaemonHandle`, `rx: mpsc::UnboundedReceiver<DaemonEvent>`, `snap: SessionSnapshot`, `input: String`, `input_cursor: usize`, `prompt_history: Vec<String>`, `prompt_history_idx: Option<usize>`, `first_global_sync: bool`, `pending_send: bool`, `conn: ConnState`, `branch_target: Option<(i64, usize)>`, `scroll_offset: u16`, `last_max_scroll: u16`, `auto_scroll: bool`, `modal: Modal`, `modal_filter: String`, `modal_filter_active: bool`, `modal_copy_preview_scroll: u16`, `modal_max_scroll: u16`, `modal_body_height: u16`, `should_quit: bool`, `tick: usize`, `local_notice: Option<String>`, `vim_mode: VimMode`

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59"></a>

#### `truncate_ellipsis` — `private` ([L59–L69](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#59))

```rust,ignore
fn truncate_ellipsis(s: &str, max_cols: usize) -> String
```

- **What it does**: Truncate `s` to at most `max_chars` display characters, appending `'…'` when clipped. Truncates `s` to `max_cols` terminal columns, ending in `…` when shortened. Wide (CJK, emoji) characters count as two columns.
- **Calls**: [`truncate_to_width`](../ai_and_preview/index.html#fn-src-markdown-rs-truncate_to_width-707)
- **Called by**: [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3856), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4130), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4310), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7018), [`[test] truncate_ellipsis_handles_bounds_and_unicode`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-7960)

<a id="fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72"></a>

#### `render_inner_scrollbar` — `private` ([L72–L93](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#72))

```rust,ignore
fn render_inner_scrollbar( frame: &mut ratatui::Frame<'_>, inner_area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar directly along the right edge of `inner_area`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3856), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4130), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7184)

<a id="fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96"></a>

#### `render_scrollbar` — `private` ([L96–L114](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#96))

```rust,ignore
fn render_scrollbar( frame: &mut ratatui::Frame<'_>, area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar inside a bordered `Block` (`area` includes top/bottom border rows).
- **Calls**: [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4310), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594)

<a id="fn-src-bin-hyprpilot-tui-rs-key_matches-116"></a>

#### `key_matches` — `private` ([L116–L140](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#116))

```rust,ignore
fn key_matches(code: KeyCode, binding: &str) -> bool
```

- **What it does**: Executes `key matches`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-142"></a>

#### `extract_fenced_blocks` — `private` ([L142–L167](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#142))

```rust,ignore
fn extract_fenced_blocks(content: &str) -> Vec<String>
```

- **What it does**: Extracts structured items from `extract fenced blocks`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170"></a>

#### `render_modal_shell` — `private` ([L170–L192](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#170))

```rust,ignore
fn render_modal_shell( frame: &mut ratatui::Frame<'_>, area: Rect, title: &str, border_color: Color, title_color: Color, ) -> Rect
```

- **What it does**: Clear a modal region, draw its single outer rounded frame, and return the inner rect.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7184)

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
- **Called by**: [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3856), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7184)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-309"></a>

#### `extract_copy_sections` — `private` ([L309–L402](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#309))

```rust,ignore
fn extract_copy_sections(markdown: &str) -> Vec<CopySection>
```

- **What it does**: Extracts structured items from `extract copy sections`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2056), [`[test] extracts_clean_copy_sections_without_tui_borders`](#fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-7661)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451"></a>

#### `extract_artifacts` — `private` ([L451–L506](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#451))

```rust,ignore
fn extract_artifacts(messages: &[WireMessage]) -> Vec<TuiArtifact>
```

- **What it does**: Extracts structured items from `extract artifacts`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1123), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2271), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7675), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-8040)

<a id="fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-508"></a>

#### `has_rich_md_artifact` — `private` ([L508–L517](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#508))

```rust,ignore
fn has_rich_md_artifact(messages: &[WireMessage]) -> bool
```

- **What it does**: Executes `has rich md artifact`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1123), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7675)

<a id="fn-src-bin-hyprpilot-tui-rs-infer_model_specs-519"></a>

#### `infer_model_specs` — `private` ([L519–L557](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#519))

```rust,ignore
fn infer_model_specs(model: &str, provider_kind: &str) -> (&'static str, &'static str, &'static str)
```

- **What it does**: Executes `infer model specs`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4310), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7675)

<a id="fn-src-bin-hyprpilot-tui-rs-base64_encode-640"></a>

#### `base64_encode` — `private` ([L640–L652](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#640))

```rust,ignore
fn base64_encode(data: &[u8]) -> String
```

- **What it does**: Standard (RFC 4648) base64, used for OSC 52 clipboard writes.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1435), [`[test] base64_matches_rfc4648_vectors`](#fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-8022)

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
- **Called by**: [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-7415), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7507)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-690"></a>

#### `TerminalGuard::drop` — `private` ([L690–L692](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#690))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-654)
- **Called by**: *entry point / closure / external*

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-802"></a>

#### `TuiClient::connect` — `private` ([L802–L917](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#802))

```rust,ignore
fn connect() -> Result<Self>
```

- **What it does**: Establishes connection and initializes client state `connect` on `TuiClient`; calls `TuiClient::send_cmd`, `TuiClient::start_update_check`, `connect_or_spawn_daemon`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1050), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-919), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1636)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7507)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-919"></a>

#### `TuiClient::start_update_check` — `private` ([L919–L932](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#919))

```rust,ignore
fn start_update_check(&mut self, manual: bool)
```

- **What it does**: Executes `start update check` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-802), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-934"></a>

#### `TuiClient::start_update_install` — `private` ([L934–L951](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#934))

```rust,ignore
fn start_update_install(&mut self, info: hyprpilot::updater::UpdateInfo)
```

- **What it does**: Executes `start update install` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-953"></a>

#### `TuiClient::poll_updater` — `private` ([L953–L1048](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#953))

```rust,ignore
fn poll_updater(&mut self)
```

- **What it does**: Drains queued events and updates state `poll updater` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1123)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1050"></a>

#### `TuiClient::send_cmd` — `private` ([L1050–L1052](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1050))

```rust,ignore
fn send_cmd(&mut self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send cmd` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-802), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1646), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3119), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1054"></a>

#### `TuiClient::scroll_chat_up` — `private` ([L1054–L1057](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1054))

```rust,ignore
fn scroll_chat_up(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat up` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1646), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-7869)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1059"></a>

#### `TuiClient::scroll_chat_down` — `private` ([L1059–L1068](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1059))

```rust,ignore
fn scroll_chat_down(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat down` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1646), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376), [`[test] scrolling_down_to_bottom_re_enables_auto_scroll`](#fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-7892)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1072"></a>

#### `TuiClient::poll_connection` — `private` ([L1072–L1121](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1072))

```rust,ignore
fn poll_connection(&mut self)
```

- **What it does**: Drives the background reconnect (never blocks the render loop) and expires a prompt the daemon never acknowledged.
- **Calls**: [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-1636)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1123)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1123"></a>

#### `TuiClient::poll_server` — `private` ([L1123–L1322](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1123))

```rust,ignore
fn poll_server(&mut self)
```

- **What it does**: Drains queued events and updates state `poll server` on `TuiClient`; calls `TuiClient::poll_connection`, `TuiClient::poll_updater`, `extract_artifacts`, `has_rich_md_artifact`.
- **Calls**: [`TuiClient::poll_connection`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1072), [`TuiClient::poll_updater`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-953), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451), [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-508)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7507), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-7869), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-7908), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-8205)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1324"></a>

#### `TuiClient::input_char_len` — `private` ([L1324–L1326](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1324))

```rust,ignore
fn input_char_len(&self) -> usize
```

- **What it does**: Executes `input char len` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1336), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1343), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1354), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1371), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1328"></a>

#### `TuiClient::byte_idx_at_char` — `private` ([L1328–L1334](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1328))

```rust,ignore
fn byte_idx_at_char(&self, char_idx: usize) -> usize
```

- **What it does**: Executes `byte idx at char` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1336), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1343), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1354), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1371)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1336"></a>

#### `TuiClient::insert_char_at_cursor` — `private` ([L1336–L1341](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1336))

```rust,ignore
fn insert_char_at_cursor(&mut self, c: char)
```

- **What it does**: Executes `insert char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1324), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1328)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1343"></a>

#### `TuiClient::delete_char_before_cursor` — `private` ([L1343–L1352](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1343))

```rust,ignore
fn delete_char_before_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char before cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1324), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1328)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1354"></a>

#### `TuiClient::delete_char_at_cursor` — `private` ([L1354–L1363](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1354))

```rust,ignore
fn delete_char_at_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1324), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1328)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1365"></a>

#### `TuiClient::clear_input` — `private` ([L1365–L1369](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1365))

```rust,ignore
fn clear_input(&mut self)
```

- **What it does**: Executes `clear input` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1371"></a>

#### `TuiClient::delete_prev_word` — `private` ([L1371–L1389](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1371))

```rust,ignore
fn delete_prev_word(&mut self)
```

- **What it does**: Deletes persisted record for `delete prev word` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1324), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1328)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1391"></a>

#### `TuiClient::filtered_providers` — `private` ([L1391–L1404](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1391))

```rust,ignore
fn filtered_providers(&self) -> Vec<(String, String, String)>
```

- **What it does**: Executes `filtered providers` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1518), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3820), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1406"></a>

#### `TuiClient::filtered_models` — `private` ([L1406–L1417](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1406))

```rust,ignore
fn filtered_models(&self) -> Vec<String>
```

- **What it does**: Executes `filtered models` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1518), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3820), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1419"></a>

#### `TuiClient::filtered_history` — `private` ([L1419–L1433](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1419))

```rust,ignore
fn filtered_history(&self) -> Vec<WireConversation>
```

- **What it does**: Executes `filtered history` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1518), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3820), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1435"></a>

#### `TuiClient::copy_text_to_clipboard` — `private` ([L1435–L1448](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1435))

```rust,ignore
fn copy_text_to_clipboard(&mut self, text: &str, notice: &str)
```

- **What it does**: Executes `copy text to clipboard` on `TuiClient`; calls `base64_encode`.
- **Calls**: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-640)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1518), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1646), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450"></a>

#### `TuiClient::trigger_mouse_action` — `private` ([L1450–L1516](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1450))

```rust,ignore
fn trigger_mouse_action(&mut self, action: MouseAction)
```

- **What it does**: Executes `trigger mouse action` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::send_cmd`, `TuiClient::toggle_artifact_preview`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3087), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3103), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1050), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2271), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3119), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2056), [`TuiClient::start_update_install`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-934), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-919)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1646), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1518"></a>

#### `TuiClient::handle_modal_mouse` — `private` ([L1518–L1644](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1518))

```rust,ignore
fn handle_modal_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle modal mouse` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::copy_text_to_clipboard`, `TuiClient::filtered_providers`, `TuiClient::filtered_models`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1435), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1391), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1406), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1419)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1646)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1646"></a>

#### `TuiClient::handle_mouse` — `private` ([L1646–L2054](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1646))

```rust,ignore
fn handle_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle mouse` on `TuiClient`; calls `TuiClient::handle_modal_mouse`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_preview_full_modal`, `TuiClient::trigger_mouse_action`.
- **Calls**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1518), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1435), [`TuiClient::open_preview_full_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-3164), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1050), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1054), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1059), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-6976)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7507)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2056"></a>

#### `TuiClient::open_copy_modal` — `private` ([L2056–L2081](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2056))

```rust,ignore
fn open_copy_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open copy modal` on `TuiClient`; calls `extract_copy_sections`.
- **Calls**: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-309)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083"></a>

#### `TuiClient::handle_key` — `private` ([L2083–L2269](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2083))

```rust,ignore
fn handle_key(&mut self, code: KeyCode, mods: KeyModifiers)
```

- **What it does**: Dispatches and processes `handle key` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::delete_prev_word`, `TuiClient::scroll_chat_down`, `TuiClient::clear_input`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1371), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1059), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1365), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1054), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1324), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1336), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1435), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3087), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3103), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3119), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3130), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2271), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1050), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2056), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2630), [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2733), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-6976)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7507), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-7908), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-7971), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-8205)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2271"></a>

#### `TuiClient::toggle_artifact_preview` — `private` ([L2271–L2287](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2271))

```rust,ignore
fn toggle_artifact_preview(&mut self)
```

- **What it does**: Toggles state for `toggle artifact preview` on `TuiClient`; calls `extract_artifacts`.
- **Calls**: [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289"></a>

#### `TuiClient::handle_insert_key` — `private` ([L2289–L2374](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2289))

```rust,ignore
fn handle_insert_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle insert key` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_history_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3087), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3103), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3119), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1050), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1365), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1324), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1354), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1343), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1054), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1059), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1336)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-7971)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376"></a>

#### `TuiClient::handle_normal_key` — `private` ([L2376–L2628](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2376))

```rust,ignore
fn handle_normal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle normal key` on `TuiClient`; calls `TuiClient::trigger_mouse_action`, `TuiClient::toggle_artifact_preview`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_copy_modal`.
- **Calls**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2271), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1435), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2056), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1050), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1059), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1054), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2716), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3103), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3087), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3119), [`key_matches`](#fn-src-bin-hyprpilot-tui-rs-key_matches-116)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2630"></a>

#### `TuiClient::handle_search_key` — `private` ([L2630–L2655](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2630))

```rust,ignore
fn handle_search_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle search key` on `TuiClient`; calls `TuiClient::jump_to_match_idx`, `TuiClient::update_search_matches`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2700), [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2657)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2657"></a>

#### `TuiClient::update_search_matches` — `private` ([L2657–L2698](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2657))

```rust,ignore
fn update_search_matches(&mut self)
```

- **What it does**: Executes `update search matches` on `TuiClient`; calls `render_styled_message`.
- **Calls**: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7018)
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2630)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2700"></a>

#### `TuiClient::jump_to_match_idx` — `private` ([L2700–L2714](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2700))

```rust,ignore
fn jump_to_match_idx(&mut self, idx: usize)
```

- **What it does**: Executes `jump to match idx` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2630), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2716)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2716"></a>

#### `TuiClient::jump_search_match` — `private` ([L2716–L2731](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2716))

```rust,ignore
fn jump_search_match(&mut self, forward: bool)
```

- **What it does**: Executes `jump search match` on `TuiClient`; calls `TuiClient::jump_to_match_idx`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2700)
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2733"></a>

#### `TuiClient::handle_command_key` — `private` ([L2733–L2751](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2733))

```rust,ignore
fn handle_command_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle command key` on `TuiClient`; calls `TuiClient::execute_vim_command`.
- **Calls**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2755"></a>

#### `TuiClient::start_branch_edit` — `private` ([L2755–L2807](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2755))

```rust,ignore
fn start_branch_edit(&mut self, arg: &str)
```

- **What it does**: `:edit [N]`: loads your Nth prompt of this chat (1-based, default the last) into the input; Enter then resends it as a new branch, keeping the original chat intact.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809"></a>

#### `TuiClient::execute_vim_command` — `private` ([L2809–L3085](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2809))

```rust,ignore
fn execute_vim_command(&mut self, raw: &str)
```

- **What it does**: Executes `execute vim command` on `TuiClient`; calls `TuiClient::send_cmd`, `RecencyGroup::label`, `TuiClient::start_update_check`, `TuiClient::toggle_artifact_preview`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1050), [`RecencyGroup::label`](../gui/index.html#fn-src-ui-native_chat-rs-recencygroup-label-36), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-919), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2271), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2755), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3103), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3087), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3119), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2056), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3130), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3144), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-298), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-302)
- **Called by**: [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2733), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-7971)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3087"></a>

#### `TuiClient::open_provider_modal` — `private` ([L3087–L3101](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3087))

```rust,ignore
fn open_provider_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open provider modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3103"></a>

#### `TuiClient::open_model_modal` — `private` ([L3103–L3117](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3103))

```rust,ignore
fn open_model_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open model modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3119"></a>

#### `TuiClient::open_history_modal` — `private` ([L3119–L3128](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3119))

```rust,ignore
fn open_history_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open history modal` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1050)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1450), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2376), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3130"></a>

#### `TuiClient::open_markdown_picker` — `private` ([L3130–L3142](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3130))

```rust,ignore
fn open_markdown_picker(&mut self)
```

- **What it does**: Opens modal/resource for `open markdown picker` on `TuiClient`; calls `discover_previewable_files`.
- **Calls**: [`discover_previewable_files`](#fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-7302)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3144"></a>

#### `TuiClient::open_markdown_viewer` — `private` ([L3144–L3162](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3144))

```rust,ignore
fn open_markdown_viewer(&mut self, path_str: &str)
```

- **What it does**: Opens modal/resource for `open markdown viewer` on `TuiClient`; calls `expand_user_path`, `load_preview_lines_for_tui`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`load_preview_lines_for_tui`](#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-7325)
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-3164"></a>

#### `TuiClient::open_preview_full_modal` — `private` ([L3164–L3189](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3164))

```rust,ignore
fn open_preview_full_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open preview full modal` on `TuiClient`; calls `render_markdown_lines`, `html_to_readable_markdown`.
- **Calls**: [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1646)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191"></a>

#### `TuiClient::handle_modal_key` — `private` ([L3191–L3818](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3191))

```rust,ignore
fn handle_modal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle modal key` on `TuiClient`; calls `TuiClient::open_model_modal`, `TuiClient::open_provider_modal`, `TuiClient::send_cmd`, `TuiClient::copy_text_to_clipboard`.
- **Calls**: [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3103), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3087), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1050), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1435), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3144), [`TuiClient::start_update_install`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-934), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-919), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2755), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3820), [`TuiClient::modal_state_mut`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-3838), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1419), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1391), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1406), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-302)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1518), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-3820"></a>

#### `TuiClient::modal_len` — `private` ([L3820–L3836](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3820))

```rust,ignore
fn modal_len(&self) -> usize
```

- **What it does**: Executes `modal len` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1391), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1406), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1419)
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-3838"></a>

#### `TuiClient::modal_state_mut` — `private` ([L3838–L3854](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3838))

```rust,ignore
fn modal_state_mut(&mut self) -> Option<&mut ListState>
```

- **What it does**: Executes `modal state mut` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3191)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3856"></a>

#### `TuiClient::render_history_sidebar` — `private` ([L3856–L4128](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3856))

```rust,ignore
fn render_history_sidebar(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render history sidebar` on `TuiClient`; calls `truncate_ellipsis`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-227)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4130"></a>

#### `TuiClient::render_preview_panel` — `private` ([L4130–L4308](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4130))

```rust,ignore
fn render_preview_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render preview panel` on `TuiClient`; calls `truncate_ellipsis`, `render_markdown_lines`, `html_to_readable_markdown`, `prewrap_lines`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6938), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4310), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4310"></a>

#### `TuiClient::render_inspector_panel` — `private` ([L4310–L4592](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4310))

```rust,ignore
fn render_inspector_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render inspector panel` on `TuiClient`; calls `TuiClient::render_preview_panel`, `infer_model_specs`, `truncate_ellipsis`, `render_scrollbar`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4130), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-519), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594"></a>

#### `TuiClient::render` — `private` ([L4594–L5392](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4594))

```rust,ignore
fn render(&mut self, frame: &mut ratatui::Frame<'_>)
```

- **What it does**: Renders `render` on `TuiClient`; calls `TuiClient::render_preview_panel`, `TuiClient::render_history_sidebar`, `TuiClient::render_inspector_panel`, `TuiClient::render_active_modal`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4130), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-3856), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4310), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6868), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7018), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451), [`extract_fenced_blocks`](#fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-142), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-6840), [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-6807), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-96)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7507), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-8040), [`[test] all_modals_and_history_sidebar_render_with_valid_hitboxes`](#fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-8103), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-8205)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394"></a>

#### `TuiClient::render_active_modal` — `private` ([L5394–L6803](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5394))

```rust,ignore
fn render_active_modal(&mut self, frame: &mut ratatui::Frame<'_>, active_modal: &mut Modal)
```

- **What it does**: Renders `render active modal` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::filtered_models`, `TuiClient::filtered_history`, `centered_rect`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1391), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1406), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1419), [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-7231), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-302), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6938), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-227), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7184), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-519), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-6949)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_range-6807"></a>

#### `highlight_line_range` — `private` ([L6807–L6838](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6807))

```rust,ignore
fn highlight_line_range(line: &mut Line<'static>, lo: usize, hi: usize, bg: Color)
```

- **What it does**: Executes `highlight line range`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-6840)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-6840"></a>

#### `highlight_line_substring` — `private` ([L6840–L6866](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6840))

```rust,ignore
fn highlight_line_substring(line: &mut Line<'static>, query: &str, bg: Color)
```

- **What it does**: Executes `highlight line substring`; calls `highlight_line_range`.
- **Calls**: [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-6807)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594)

<a id="fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6868"></a>

#### `wrap_styled_line_preserving_prefix` — `private` ([L6868–L6934](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6868))

```rust,ignore
fn wrap_styled_line_preserving_prefix( line: Line<'static>, prefix_spans_count: usize, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Executes `wrap styled line preserving prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6938), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7018), [`[test] long_prompt_wraps_vertically_without_overflowing`](#fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-7732)

<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6938"></a>

#### `prewrap_lines` — `private` ([L6938–L6946](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6938))

```rust,ignore
fn prewrap_lines(lines: Vec<Line<'static>>, width: usize) -> Vec<Line<'static>>
```

- **What it does**: Wraps every line to `width` columns up front so `lines.len()` equals the rendered row count (scroll limits computed from it then match what a wrapping `Paragraph` displays).
- **Calls**: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6868)
- **Called by**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4130), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-6949), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-7415), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-8031)

<a id="fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-6949"></a>

#### `wrapped_row_count` — `private` ([L6949–L6958](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6949))

```rust,ignore
fn wrapped_row_count(text: &str, width: usize) -> usize
```

- **What it does**: Rows `text` occupies when word-wrapped to `width` columns.
- **Calls**: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6938)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-8031)

<a id="fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-6960"></a>

#### `strip_transcript_row_prefix` — `private` ([L6960–L6974](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6960))

```rust,ignore
fn strip_transcript_row_prefix(row: &str) -> &str
```

- **What it does**: Executes `strip transcript row prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-6976)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-6976"></a>

#### `extract_pane_selection` — `private` ([L6976–L7016](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6976))

```rust,ignore
fn extract_pane_selection( rows: &[String], anchor: (usize, usize), cursor: (usize, usize), ) -> String
```

- **What it does**: Extracts structured items from `extract pane selection`; calls `strip_transcript_row_prefix`.
- **Calls**: [`strip_transcript_row_prefix`](#fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-6960)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1646), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`[test] pane_selection_strips_borders_and_clamps_to_chat`](#fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-7718)

<a id="fn-src-bin-hyprpilot-tui-rs-render_styled_message-7018"></a>

#### `render_styled_message` — `private` ([L7018–L7182](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7018))

```rust,ignore
fn render_styled_message( out: &mut Vec<Line<'static>>, role: &str, content: &str, model_name: &str, is_streaming: bool, max_width: usize, stats: Option<&ResponseStats>, )
```

- **What it does**: Renders `render styled message`; calls `ResponseStats::format_compact`, `wrap_styled_line_preserving_prefix`, `truncate_ellipsis`, `render_markdown_lines_cached`.
- **Calls**: [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6868), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59), [`render_markdown_lines_cached`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached-16)
- **Called by**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2657), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594), [`[test] markdown_and_code_render_without_panicking`](#fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-7646), [`[test] wrap_preserves_border_prefix_and_styles`](#fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-7695)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_list-7184"></a>

#### `render_modal_list` — `private` ([L7184–L7229](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7184))

```rust,ignore
fn render_modal_list( frame: &mut ratatui::Frame<'_>, title: &str, items: Vec<ListItem<'_>>, state: &mut ListState, chips: &[(&str, &str)], ) -> Rect
```

- **What it does**: Renders `render modal list`; calls `centered_rect`, `render_modal_shell`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-7231), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-170), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-72), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-227)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394)

<a id="fn-src-bin-hyprpilot-tui-rs-centered_rect-7231"></a>

#### `centered_rect` — `private` ([L7231–L7248](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7231))

```rust,ignore
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect
```

- **What it does**: Executes `centered rect`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5394), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7184)

<a id="fn-src-bin-hyprpilot-tui-rs-run_oneshot-7250"></a>

#### `run_oneshot` — `private` ([L7250–L7300](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7250))

```rust,ignore
fn run_oneshot(prompt: String) -> Result<()>
```

- **What it does**: Executes `run oneshot`; calls `AppConfig::active_provider`, `HistoryDb::create_conversation`, `HistoryDb::add_message`, `AppConfig::effective_system_prompt`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-483), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-200), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-490), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-465), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-359), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7507)

<a id="fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-7302"></a>

#### `discover_previewable_files` — `private` ([L7302–L7323](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7302))

```rust,ignore
fn discover_previewable_files() -> Vec<String>
```

- **What it does**: Executes `discover previewable files`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3130)

<a id="fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-7325"></a>

#### `load_preview_lines_for_tui` — `private` ([L7325–L7346](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7325))

```rust,ignore
fn load_preview_lines_for_tui(path: &std::path::Path, width: usize) -> Result<Vec<Line<'static>>>
```

- **What it does**: Loads persisted data for `load preview lines for tui`; calls `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`, `extract_pdf_text`.
- **Calls**: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-165), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47)
- **Called by**: [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3144)

<a id="fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-7348"></a>

#### `read_stdin_or_path_markdown` — `private` ([L7348–L7373](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7348))

```rust,ignore
fn read_stdin_or_path_markdown(target: &str) -> Result<String>
```

- **What it does**: Executes `read stdin or path markdown`; calls `expand_user_path`, `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-165)
- **Called by**: [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-7375), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-7415)

<a id="fn-src-bin-hyprpilot-tui-rs-render_file_stdout-7375"></a>

#### `render_file_stdout` — `private` ([L7375–L7383](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7375))

```rust,ignore
fn render_file_stdout(target: &str) -> Result<()>
```

- **What it does**: Renders `render file stdout`; calls `read_stdin_or_path_markdown`, `render_markdown_ansi`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-7348), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-105)
- **Called by**: [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-7385), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7507)

<a id="fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-7385"></a>

#### `preview_file_terminal` — `private` ([L7385–L7413](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7385))

```rust,ignore
fn preview_file_terminal(target: &str) -> Result<()>
```

- **What it does**: Executes `preview file terminal`; calls `expand_user_path`, `detect_preview_kind`, `inspect_pdf`, `state_dir`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-274), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-86), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-7375)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7507)

<a id="fn-src-bin-hyprpilot-tui-rs-run_file_viewer-7415"></a>

#### `run_file_viewer` — `private` ([L7415–L7469](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7415))

```rust,ignore
fn run_file_viewer(target: &str) -> Result<()>
```

- **What it does**: Executes `run file viewer`; calls `read_stdin_or_path_markdown`, `TerminalGuard::enter`, `prewrap_lines`, `render_markdown_lines`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-7348), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-665), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6938), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7507)

<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-7476"></a>

#### `oneshot_prompt_from_args` — `private` ([L7476–L7505](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7476))

```rust,ignore
fn oneshot_prompt_from_args(args: &[String]) -> std::result::Result<String, String>
```

- **What it does**: Validates CLI arguments that fall through to one-shot prompt mode and returns the prompt. Without this, a mistyped flag (`--verison`) or a missing file (`notes.md`) would be sent to the AI provider as a prompt and saved to history. Anything starting with `-` is rejected unless the user separates the prompt with `--`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-7507), [`[test] oneshot_args_reject_unknown_flags_and_missing_files`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-7602), [`[test] oneshot_args_accept_plain_prompts_and_double_dash`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-7611)

<a id="fn-src-bin-hyprpilot-tui-rs-main-7507"></a>

#### `main` — `private` ([L7507–L7591](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7507))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `TuiClient::poll_server`, `TuiClient::render`, `TuiClient::handle_key`, `TuiClient::handle_mouse`.
- **Calls**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1123), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1646), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-630), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-292), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-7375), [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-7385), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-7415), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-7476), [`run_oneshot`](#fn-src-bin-hyprpilot-tui-rs-run_oneshot-7250), [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-802), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-665)
- **Called by**: *entry point / closure / external*

### Unit / Integration Tests

<a id="fn-src-bin-hyprpilot-tui-rs-argv-7597"></a>
- **`argv`** ([L7597–L7599](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7597)) — Automated test verifying: argv. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-7602"></a>
- **`oneshot_args_reject_unknown_flags_and_missing_files`** ([L7602–L7608](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7602)) — Automated test verifying: oneshot args reject unknown flags and missing files. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-7476)
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-7611"></a>
- **`oneshot_args_accept_plain_prompts_and_double_dash`** ([L7611–L7628](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7611)) — Automated test verifying: oneshot args accept plain prompts and double dash. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-7476)
<a id="fn-src-bin-hyprpilot-tui-rs-word_delete_removes_last_word_cleanly-7631"></a>
- **`word_delete_removes_last_word_cleanly`** ([L7631–L7643](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7631)) — Automated test verifying: word delete removes last word cleanly. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-7646"></a>
- **`markdown_and_code_render_without_panicking`** ([L7646–L7658](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7646)) — Automated test verifying: markdown and code render without panicking. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7018)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-7661"></a>
- **`extracts_clean_copy_sections_without_tui_borders`** ([L7661–L7672](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7661)) — Automated test verifying: extracts clean copy sections without tui borders. Exercises: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-309)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-7675"></a>
- **`extracts_markdown_artifacts_and_infers_model_specs`** ([L7675–L7692](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7675)) — Automated test verifying: extracts markdown artifacts and infers model specs. Exercises: [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-508), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-519)
<a id="fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-7695"></a>
- **`wrap_preserves_border_prefix_and_styles`** ([L7695–L7715](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7695)) — Automated test verifying: wrap preserves border prefix and styles. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7018)
<a id="fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-7718"></a>
- **`pane_selection_strips_borders_and_clamps_to_chat`** ([L7718–L7729](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7718)) — Automated test verifying: pane selection strips borders and clamps to chat. Exercises: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-6976)
<a id="fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-7732"></a>
- **`long_prompt_wraps_vertically_without_overflowing`** ([L7732–L7746](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7732)) — Automated test verifying: long prompt wraps vertically without overflowing. Exercises: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-6868)
<a id="fn-src-bin-hyprpilot-tui-rs-make_test_client-7748"></a>
- **`make_test_client`** ([L7748–L7866](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7748)) — Automated test verifying: make test client. Exercises: [`DaemonHandle::from_sender`](../daemon/index.html#fn-src-daemon-rs-daemonhandle-from_sender-1603)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-7869"></a>
- **`scrolling_up_during_stream_keeps_scroll_position`** ([L7869–L7889](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7869)) — Automated test verifying: scrolling up during stream keeps scroll position. Exercises: [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1054), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1123)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-7892"></a>
- **`scrolling_down_to_bottom_re_enables_auto_scroll`** ([L7892–L7905](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7892)) — Automated test verifying: scrolling down to bottom re enables auto scroll. Exercises: [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1059)
<a id="fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-7908"></a>
- **`client_mirrors_idle_stream_and_allows_switching_chats`** ([L7908–L7957](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7908)) — Automated test verifying: client mirrors idle stream and allows switching chats. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1123), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083)
<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-7960"></a>
- **`truncate_ellipsis_handles_bounds_and_unicode`** ([L7960–L7968](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7960)) — Automated test verifying: truncate ellipsis handles bounds and unicode. Exercises: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-59)
<a id="fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-7971"></a>
- **`edit_command_branches_from_the_chosen_prompt`** ([L7971–L8019](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7971)) — Automated test verifying: edit command branches from the chosen prompt. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2809), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2289)
<a id="fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-8022"></a>
- **`base64_matches_rfc4648_vectors`** ([L8022–L8028](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8022)) — Automated test verifying: base64 matches rfc4648 vectors. Exercises: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-640)
<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-8031"></a>
- **`prewrap_counts_wrapped_rows_for_scroll_limits`** ([L8031–L8037](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8031)) — Automated test verifying: prewrap counts wrapped rows for scroll limits. Exercises: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-6938), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-6949)
<a id="fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-8040"></a>
- **`render_narrow_and_wide_panes_keep_hitboxes_within_bounds`** ([L8040–L8100](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8040)) — Automated test verifying: render narrow and wide panes keep hitboxes within bounds. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-451)
<a id="fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-8103"></a>
- **`all_modals_and_history_sidebar_render_with_valid_hitboxes`** ([L8103–L8202](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8103)) — Automated test verifying: all modals and history sidebar render with valid hitboxes. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594)
<a id="fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-8205"></a>
- **`tui_config_search_cursor_and_fenced_copy_work_accurately`** ([L8205–L8291](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8205)) — Automated test verifying: tui config search cursor and fenced copy work accurately. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1123), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-4594), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2083)

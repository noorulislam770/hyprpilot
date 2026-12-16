# Code Reference: Ratatui TUI & CLI Tools

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/bin/hyprpilot-tui.rs`](#file-src-bin-hyprpilot-tui-rs) ([src](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 10115 | 44 | 90 | 22 |

<a id="file-src-bin-hyprpilot-tui-rs"></a>

## File: `src/bin/hyprpilot-tui.rs` (10115 lines) — [View Full Source](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)

### Data Structures, Enums & Constants

- **`const BG_CANVAS`** (`pub`, [L27–L27](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#27))
- **`const BG_SURFACE`** (`pub`, [L28–L28](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#28))
- **`const BG_SURFACE_SUBTLE`** (`pub`, [L29–L29](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#29))
- **`const BG_MODAL`** (`pub`, [L30–L30](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#30))
- **`const BORDER_IDLE`** (`pub`, [L32–L32](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#32))
- **`const BORDER_ACTIVE`** (`pub`, [L33–L33](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#33))
- **`const BORDER_WARN`** (`pub`, [L34–L34](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#34))
- **`const RULE_SUBTLE`** (`pub`, [L35–L35](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#35))
- **`const ACCENT_BRAND`** (`pub`, [L38–L38](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#38))
- **`const ACCENT_BRAND_BG`** (`pub`, [L39–L39](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#39))
- **`const ACCENT_PRIMARY`** (`pub`, [L40–L40](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#40))
- **`const ACCENT_SECONDARY`** (`pub`, [L41–L41](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#41))
- **`const ACCENT_WARM`** (`pub`, [L42–L42](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#42))
- **`const ACCENT_OK`** (`pub`, [L43–L43](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#43))
- **`const ACCENT_ERR`** (`pub`, [L44–L44](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#44))
- **`const TEXT_PRIMARY`** (`pub`, [L47–L47](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#47))
- **`const TEXT_SECONDARY`** (`pub`, [L48–L48](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#48))
- **`const TEXT_MUTED`** (`pub`, [L49–L49](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#49))
- **`const BG_SELECT`** (`pub`, [L51–L51](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#51))
- **`const BG_COPY_PILL`** (`pub`, [L52–L52](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#52))
- **`const BG_BADGE_INFO`** (`pub`, [L53–L53](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#53))
- **`const BG_BADGE_LIVE`** (`pub`, [L54–L54](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#54))
- **`const BG_MODE_INSERT`** (`pub`, [L55–L55](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#55))
- **`const BG_MODE_NORMAL`** (`pub`, [L56–L56](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#56))
- **`const BG_CHIP_KEY`** (`pub`, [L57–L57](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#57))
- **`const BG_CHIP_LABEL`** (`pub`, [L58–L58](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#58))
- **`const BG_HEADER`** (`pub`, [L59–L59](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#59))
- **`const SCROLL_TRACK`** (`pub`, [L61–L61](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#61))
- **`const SCROLL_THUMB`** (`pub`, [L62–L62](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#62))
- **`struct SessionSnapshot`** (`private`, [L290–L320](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#290))
  - *Fields*: `provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `web_search_enabled: bool`, `preview_side: String`, `pane_ratios: [u16; 3]`, `keybinds: TuiKeybinds`, `auto_preview_md: bool`, `zen_mode: bool`, `start_mode: String`, `show_tips: bool`, `layout_names: Vec<String>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_reply: String`, `tool_trace: Vec<hyprpilot::agent::ToolTraceNode>`, `status: String`, `providers: Vec<(String, String, String)>, // (id, name, model)`
- **`struct CopySection`** (`private`, [L327–L331](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#327))
  - *Fields*: `label: String`, `kind: &'static str`, `content: String`
- **`enum VimMode`** (`private`, [L442–L447](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#442))
  - *Variants*: `Insert`, `Normal`, `Search`, `Command`
- **`enum MouseAction`** (`private`, [L450–L467](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#450))
  - *Variants*: `ToggleMode`, `OpenProvider`, `OpenModel`, `OpenApiKeys`, `ToggleWeb`, `ToggleAgent`, `TogglePreview`, `SwapSide`, `OpenHistory`, `OpenCopy`, `OpenHelp`, `EnterInsert`, `EnterSearch`, `EnterCommand`, `StopStream`, `CheckOrInstallUpdate`
- **`enum ResizeDivider`** (`private`, [L470–L474](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#470))
  - *Variants*: `LeftCenter`, `CenterRight`, `PreviewSplit`
- **`enum FocusPane`** (`private`, [L477–L481](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#477))
  - *Variants*: `Chat`, `History`, `Inspector`
- **`struct TuiArtifact`** (`private`, [L484–L488](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#484))
  - *Fields*: `title: String`, `kind: String, // "markdown", "html", "svg", "code"`, `content: String`
- **`enum TuiUpdateEvent`** (`private`, [L602–L606](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#602))
  - *Variants*: `CheckFinished`, `InstallProgress`, `InstallFinished`
- **`enum UpdateModalState`** (`private`, [L608–L625](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#608))
  - *Variants*: `Checking`, `UpToDate`, `Available`, `Installing`, `Installed`, `Error`
- **`enum Modal`** (`private`, [L627–L690](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#627))
  - *Variants*: `None`, `Provider`, `Model`, `History`, `Help`, `MarkdownPicker`, `MarkdownViewer`, `PreviewFull`, `ModelSpecs`, `CopyPicker`, `CopyLines`, `EditPicker`, `Update`, `ApiKeys`, `AgentPrompt`
- **`struct TerminalGuard`** (`private`, [L695–L695](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#695))
  - *Purpose*: Owns raw mode + the alternate screen. Created *before* any terminal mode change so an early `?` return, or a panic (via the hook installed in `TerminalGuard::enter`), always restores the user's shell.
- **`type DaemonConn`** (`private`, [L766–L766](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#766))
- **`struct ConnState`** (`private`, [L770–L779](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#770))
  - *Purpose*: Connection bookkeeping that keeps the render loop responsive while the daemon is away.
  - *Fields*: `reconnect: Option<std::sync::mpsc::Receiver<Option<DaemonConn>>>`, `next_attempt: Option<std::time::Instant>`, `attempts: u32`, `disconnected: bool`, `pending_since: Option<std::time::Instant>`
- **`const PENDING_SEND_TIMEOUT`** (`private`, [L783–L783](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#783))
  - *Purpose*: A prompt the daemon never acknowledges (dropped, rejected, daemon busy) must not lock the input forever.
- **`struct TuiClient`** (`private`, [L785–L881](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#785))
  - *Fields*: `daemon: DaemonHandle`, `rx: mpsc::UnboundedReceiver<DaemonEvent>`, `snap: SessionSnapshot`, `compact_tool_outputs: bool`, `input: String`, `input_cursor: usize`, `prompt_history: Vec<String>`, `prompt_history_idx: Option<usize>`, `first_global_sync: bool`, `pending_send: bool`, `conn: ConnState`, `branch_target: Option<(i64, usize)>`, `scroll_offset: u16`, `last_max_scroll: u16`, `auto_scroll: bool`, `modal: Modal`, `modal_filter: String`, `modal_filter_active: bool`, `history_search_results: Option<Vec<WireConversation>>`, `history_search_has_more: bool`, `modal_copy_preview_scroll: u16`, `modal_max_scroll: u16`, `modal_body_height: u16`, `should_quit: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68"></a>

#### `truncate_ellipsis` — `private` ([L68–L78](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#68))

```rust,ignore
fn truncate_ellipsis(s: &str, max_cols: usize) -> String
```

- **What it does**: Truncate `s` to at most `max_chars` display characters, appending `'…'` when clipped. Truncates `s` to `max_cols` terminal columns, ending in `…` when shortened. Wide (CJK, emoji) characters count as two columns.
- **Calls**: [`truncate_to_width`](../ai_and_preview/index.html#fn-src-markdown-rs-truncate_to_width-1066)
- **Called by**: [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-187), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4945), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5228), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5413), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-8633), [`[test] truncate_ellipsis_handles_bounds_and_unicode`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-9729)

<a id="fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81"></a>

#### `render_inner_scrollbar` — `private` ([L81–L102](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#81))

```rust,ignore
fn render_inner_scrollbar( frame: &mut ratatui::Frame<'_>, inner_area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar directly along the right edge of `inner_area`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4945), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5228), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-8884)

<a id="fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105"></a>

#### `render_scrollbar` — `private` ([L105–L130](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#105))

```rust,ignore
fn render_scrollbar( frame: &mut ratatui::Frame<'_>, area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar inside a bordered `Block` (`area` includes top/bottom border rows).
- **Calls**: [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5413), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719)

<a id="fn-src-bin-hyprpilot-tui-rs-key_matches-132"></a>

#### `key_matches` — `private` ([L132–L156](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#132))

```rust,ignore
fn key_matches(code: KeyCode, binding: &str) -> bool
```

- **What it does**: Executes `key matches`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-158"></a>

#### `extract_fenced_blocks` — `private` ([L158–L184](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#158))

```rust,ignore
fn extract_fenced_blocks(content: &str) -> Vec<String>
```

- **What it does**: Extracts structured items from `extract fenced blocks`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_shell-187"></a>

#### `render_modal_shell` — `private` ([L187–L210](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#187))

```rust,ignore
fn render_modal_shell( frame: &mut ratatui::Frame<'_>, area: Rect, title: &str, border_color: Color, title_color: Color, ) -> Rect
```

- **What it does**: Clear a modal region, draw its single outer rounded frame, and return the inner rect.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-8884)

<a id="fn-src-bin-hyprpilot-tui-rs-build_keycap_spans-213"></a>

#### `build_keycap_spans` — `private` ([L213–L242](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#213))

```rust,ignore
fn build_keycap_spans(defs: &[(&str, &str)], max_width: u16) -> Vec<Span<'static>>
```

- **What it does**: Build width-aware two-tone keycap spans (` key ` + `:label `) that never clip mid-chip.
- **Calls**: *none (leaf)*
- **Called by**: [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-245)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_footer-245"></a>

#### `render_modal_footer` — `private` ([L245–L260](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#245))

```rust,ignore
fn render_modal_footer( frame: &mut ratatui::Frame<'_>, rule_area: Rect, bar_area: Rect, chips: &[(&str, &str)], )
```

- **What it does**: Render a 1-row hairline rule and 1-row keycap bar inside a modal's bottom 2 rows.
- **Calls**: [`build_keycap_spans`](#fn-src-bin-hyprpilot-tui-rs-build_keycap_spans-213)
- **Called by**: [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4945), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-8884)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-333"></a>

#### `extract_copy_sections` — `private` ([L333–L439](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#333))

```rust,ignore
fn extract_copy_sections(markdown: &str) -> Vec<CopySection>
```

- **What it does**: Extracts structured items from `extract copy sections`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2381), [`[test] extracts_clean_copy_sections_without_tui_borders`](#fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-9417)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_artifacts-490"></a>

#### `extract_artifacts` — `private` ([L490–L546](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#490))

```rust,ignore
fn extract_artifacts(messages: &[WireMessage]) -> Vec<TuiArtifact>
```

- **What it does**: Extracts structured items from `extract artifacts`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2612), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-9431), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-9822)

<a id="fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-548"></a>

#### `has_rich_md_artifact` — `private` ([L548–L557](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#548))

```rust,ignore
fn has_rich_md_artifact(messages: &[WireMessage]) -> bool
```

- **What it does**: Executes `has rich md artifact`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-9431)

<a id="fn-src-bin-hyprpilot-tui-rs-infer_model_specs-559"></a>

#### `infer_model_specs` — `private` ([L559–L600](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#559))

```rust,ignore
fn infer_model_specs( model: &str, provider_kind: &str, ) -> (&'static str, &'static str, &'static str)
```

- **What it does**: Executes `infer model specs`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5413), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-9431)

<a id="fn-src-bin-hyprpilot-tui-rs-base64_encode-698"></a>

#### `base64_encode` — `private` ([L698–L722](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#698))

```rust,ignore
fn base64_encode(data: &[u8]) -> String
```

- **What it does**: Standard (RFC 4648) base64, used for OSC 52 clipboard writes.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1730), [`[test] base64_matches_rfc4648_vectors`](#fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-9804)

<a id="fn-src-bin-hyprpilot-tui-rs-restore_terminal-724"></a>

#### `restore_terminal` — `private` ([L724–L733](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#724))

```rust,ignore
fn restore_terminal()
```

- **What it does**: Executes `restore terminal`.
- **Calls**: *none (leaf)*
- **Called by**: [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-736), [`TerminalGuard::drop`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-761)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-736"></a>

#### `TerminalGuard::enter` — `private` ([L736–L757](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#736))

```rust,ignore
fn enter(mouse_and_keys: bool) -> Result<Self>
```

- **What it does**: Executes `enter` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-724)
- **Called by**: [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-9137), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-761"></a>

#### `TerminalGuard::drop` — `private` ([L761–L763](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#761))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-724)
- **Called by**: *entry point / closure / external*

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-884"></a>

#### `TuiClient::connect` — `private` ([L884–L1017](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#884))

```rust,ignore
fn connect() -> Result<Self>
```

- **What it does**: Establishes connection and initializes client state `connect` on `TuiClient`; calls `ProviderProfile::is_configured`, `TuiClient::send_cmd`, `TuiClient::start_update_check`, `connect_or_spawn_daemon`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1219), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1019), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-2918), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-495)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1019"></a>

#### `TuiClient::start_update_check` — `private` ([L1019–L1033](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1019))

```rust,ignore
fn start_update_check(&mut self, manual: bool)
```

- **What it does**: Executes `start update check` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-884), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-1035"></a>

#### `TuiClient::start_update_install` — `private` ([L1035–L1055](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1035))

```rust,ignore
fn start_update_install(&mut self, info: hyprpilot::updater::UpdateInfo)
```

- **What it does**: Executes `start update install` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-1057"></a>

#### `TuiClient::poll_updater` — `private` ([L1057–L1162](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1057))

```rust,ignore
fn poll_updater(&mut self)
```

- **What it does**: Drains queued events and updates state `poll updater` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_background_actions-1164"></a>

#### `TuiClient::poll_background_actions` — `private` ([L1164–L1217](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1164))

```rust,ignore
fn poll_background_actions(&mut self)
```

- **What it does**: Drains queued events and updates state `poll background actions` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1219"></a>

#### `TuiClient::send_cmd` — `private` ([L1219–L1221](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1219))

```rust,ignore
fn send_cmd(&mut self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send cmd` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-884), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1955), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3192), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3879), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1223"></a>

#### `TuiClient::scroll_chat_up` — `private` ([L1223–L1226](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1223))

```rust,ignore
fn scroll_chat_up(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat up` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1955), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-9638)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1228"></a>

#### `TuiClient::scroll_chat_down` — `private` ([L1228–L1237](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1228))

```rust,ignore
fn scroll_chat_down(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat down` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1955), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730), [`[test] scrolling_down_to_bottom_re_enables_auto_scroll`](#fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-9661)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1241"></a>

#### `TuiClient::poll_connection` — `private` ([L1241–L1290](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1241))

```rust,ignore
fn poll_connection(&mut self)
```

- **What it does**: Drives the background reconnect (never blocks the render loop) and expires a prompt the daemon never acknowledged.
- **Calls**: [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-2918)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292"></a>

#### `TuiClient::poll_server` — `private` ([L1292–L1574](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1292))

```rust,ignore
fn poll_server(&mut self)
```

- **What it does**: Drains queued events and updates state `poll server` on `TuiClient`; calls `TuiClient::poll_connection`, `TuiClient::poll_updater`, `TuiClient::poll_background_actions`, `TuiClient::refresh_configured_providers`.
- **Calls**: [`TuiClient::poll_connection`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1241), [`TuiClient::poll_updater`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-1057), [`TuiClient::poll_background_actions`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_background_actions-1164), [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3793), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-490), [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-548)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229), [`[test] trace_command_toggles_compact_tool_output_and_events_update_nodes`](#fn-src-bin-hyprpilot-tui-rs-trace_command_toggles_compact_tool_output_and_events_update_nodes-9393), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-9638), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-9677), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-10019)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1576"></a>

#### `TuiClient::input_char_len` — `private` ([L1576–L1578](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1576))

```rust,ignore
fn input_char_len(&self) -> usize
```

- **What it does**: Executes `input char len` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1588), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1635), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1646), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1663), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1580"></a>

#### `TuiClient::byte_idx_at_char` — `private` ([L1580–L1586](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1580))

```rust,ignore
fn byte_idx_at_char(&self, char_idx: usize) -> usize
```

- **What it does**: Executes `byte idx at char` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1588), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1635), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1646), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1663)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1588"></a>

#### `TuiClient::insert_char_at_cursor` — `private` ([L1588–L1593](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1588))

```rust,ignore
fn insert_char_at_cursor(&mut self, c: char)
```

- **What it does**: Executes `insert char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1576), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1580)
- **Called by**: [`TuiClient::handle_paste`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1595), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1595"></a>

#### `TuiClient::handle_paste` — `private` ([L1595–L1633](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1595))

```rust,ignore
fn handle_paste(&mut self, pasted: &str)
```

- **What it does**: Dispatches and processes `handle paste` on `TuiClient`; calls `TuiClient::update_search_matches`, `TuiClient::insert_char_at_cursor`.
- **Calls**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3012), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1588)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1635"></a>

#### `TuiClient::delete_char_before_cursor` — `private` ([L1635–L1644](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1635))

```rust,ignore
fn delete_char_before_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char before cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1576), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1580)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1646"></a>

#### `TuiClient::delete_char_at_cursor` — `private` ([L1646–L1655](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1646))

```rust,ignore
fn delete_char_at_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1576), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1580)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1657"></a>

#### `TuiClient::clear_input` — `private` ([L1657–L1661](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1657))

```rust,ignore
fn clear_input(&mut self)
```

- **What it does**: Executes `clear input` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1663"></a>

#### `TuiClient::delete_prev_word` — `private` ([L1663–L1681](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1663))

```rust,ignore
fn delete_prev_word(&mut self)
```

- **What it does**: Deletes persisted record for `delete prev word` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1576), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1580)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1683"></a>

#### `TuiClient::filtered_providers` — `private` ([L1683–L1696](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1683))

```rust,ignore
fn filtered_providers(&self) -> Vec<(String, String, String)>
```

- **What it does**: Executes `filtered providers` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1822), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4905), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1698"></a>

#### `TuiClient::filtered_models` — `private` ([L1698–L1709](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1698))

```rust,ignore
fn filtered_models(&self) -> Vec<String>
```

- **What it does**: Executes `filtered models` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1822), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4905), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1711"></a>

#### `TuiClient::filtered_history` — `private` ([L1711–L1728](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1711))

```rust,ignore
fn filtered_history(&self) -> Vec<WireConversation>
```

- **What it does**: Executes `filtered history` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1822), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4905), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1730"></a>

#### `TuiClient::copy_text_to_clipboard` — `private` ([L1730–L1747](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1730))

```rust,ignore
fn copy_text_to_clipboard(&mut self, text: &str, notice: &str)
```

- **What it does**: Executes `copy text to clipboard` on `TuiClient`; calls `base64_encode`.
- **Calls**: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-698)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1822), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1955), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749"></a>

#### `TuiClient::trigger_mouse_action` — `private` ([L1749–L1820](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1749))

```rust,ignore
fn trigger_mouse_action(&mut self, action: MouseAction)
```

- **What it does**: Executes `trigger mouse action` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_api_keys_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3846), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3863), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3812), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1219), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2612), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3879), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2381), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1019)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1955), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1822"></a>

#### `TuiClient::handle_modal_mouse` — `private` ([L1822–L1953](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1822))

```rust,ignore
fn handle_modal_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle modal mouse` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::copy_text_to_clipboard`, `TuiClient::filtered_providers`, `TuiClient::filtered_models`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1730), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1683), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1698), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1711)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1955)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1955"></a>

#### `TuiClient::handle_mouse` — `private` ([L1955–L2379](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1955))

```rust,ignore
fn handle_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle mouse` on `TuiClient`; calls `TuiClient::handle_modal_mouse`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_preview_full_modal`, `TuiClient::trigger_mouse_action`.
- **Calls**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1822), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1730), [`TuiClient::open_preview_full_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-3927), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1219), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1223), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1228), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-8587)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2381"></a>

#### `TuiClient::open_copy_modal` — `private` ([L2381–L2406](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2381))

```rust,ignore
fn open_copy_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open copy modal` on `TuiClient`; calls `extract_copy_sections`.
- **Calls**: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-333)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408"></a>

#### `TuiClient::handle_key` — `private` ([L2408–L2610](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2408))

```rust,ignore
fn handle_key(&mut self, code: KeyCode, mods: KeyModifiers)
```

- **What it does**: Dispatches and processes `handle key` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::delete_prev_word`, `TuiClient::scroll_chat_down`, `TuiClient::clear_input`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1663), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1228), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1657), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1223), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1576), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1588), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1730), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3846), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3863), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3812), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3879), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3892), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2612), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3192), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1219), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2381), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2985), [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-3095), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-8587)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-9677), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-9740), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-10019)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2612"></a>

#### `TuiClient::toggle_artifact_preview` — `private` ([L2612–L2628](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2612))

```rust,ignore
fn toggle_artifact_preview(&mut self)
```

- **What it does**: Toggles state for `toggle artifact preview` on `TuiClient`; calls `extract_artifacts`.
- **Calls**: [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-490)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630"></a>

#### `TuiClient::handle_insert_key` — `private` ([L2630–L2728](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2630))

```rust,ignore
fn handle_insert_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle insert key` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_history_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3846), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3863), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3879), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1219), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1657), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1576), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1646), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1635), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1223), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1228), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1588)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-9740)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730"></a>

#### `TuiClient::handle_normal_key` — `private` ([L2730–L2983](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2730))

```rust,ignore
fn handle_normal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle normal key` on `TuiClient`; calls `TuiClient::trigger_mouse_action`, `TuiClient::toggle_artifact_preview`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_copy_modal`.
- **Calls**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2612), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1730), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2381), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1219), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3192), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1228), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1223), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-3078), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3863), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3846), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3879), [`key_matches`](#fn-src-bin-hyprpilot-tui-rs-key_matches-132)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2985"></a>

#### `TuiClient::handle_search_key` — `private` ([L2985–L3010](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2985))

```rust,ignore
fn handle_search_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle search key` on `TuiClient`; calls `TuiClient::jump_to_match_idx`, `TuiClient::update_search_matches`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-3062), [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3012)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3012"></a>

#### `TuiClient::update_search_matches` — `private` ([L3012–L3060](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3012))

```rust,ignore
fn update_search_matches(&mut self)
```

- **What it does**: Executes `update search matches` on `TuiClient`; calls `render_styled_message`.
- **Calls**: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-8633)
- **Called by**: [`TuiClient::handle_paste`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1595), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2985)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-3062"></a>

#### `TuiClient::jump_to_match_idx` — `private` ([L3062–L3076](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3062))

```rust,ignore
fn jump_to_match_idx(&mut self, idx: usize)
```

- **What it does**: Executes `jump to match idx` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2985), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-3078)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-3078"></a>

#### `TuiClient::jump_search_match` — `private` ([L3078–L3093](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3078))

```rust,ignore
fn jump_search_match(&mut self, forward: bool)
```

- **What it does**: Executes `jump search match` on `TuiClient`; calls `TuiClient::jump_to_match_idx`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-3062)
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-3095"></a>

#### `TuiClient::handle_command_key` — `private` ([L3095–L3113](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3095))

```rust,ignore
fn handle_command_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle command key` on `TuiClient`; calls `TuiClient::execute_vim_command`.
- **Calls**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-3117"></a>

#### `TuiClient::start_branch_edit` — `private` ([L3117–L3190](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3117))

```rust,ignore
fn start_branch_edit(&mut self, arg: &str)
```

- **What it does**: `:edit [N]`: loads your Nth prompt of this chat (1-based, default the last) into the input; Enter then resends it as a new branch, keeping the original chat intact.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3192"></a>

#### `TuiClient::regenerate_last` — `private` ([L3192–L3212](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3192))

```rust,ignore
fn regenerate_last(&mut self)
```

- **What it does**: Executes `regenerate last` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1219)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214"></a>

#### `TuiClient::execute_vim_command` — `private` ([L3214–L3791](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3214))

```rust,ignore
fn execute_vim_command(&mut self, raw: &str)
```

- **What it does**: Executes `execute vim command` on `TuiClient`; calls `TuiClient::send_cmd`, `AppConfig::ensure_telemetry_install_id`, `AppConfig::save`, `TuiClient::regenerate_last`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1219), [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-578), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-558), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3192), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3812), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1019), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2612), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-3117), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3863), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3846), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3879), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2381), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3892), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3906), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-495), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-368), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-372)
- **Called by**: [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-3095), [`[test] trace_command_toggles_compact_tool_output_and_events_update_nodes`](#fn-src-bin-hyprpilot-tui-rs-trace_command_toggles_compact_tool_output_and_events_update_nodes-9393), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-9740)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3793"></a>

#### `TuiClient::refresh_configured_providers` — `private` ([L3793–L3803](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3793))

```rust,ignore
fn refresh_configured_providers(&mut self)
```

- **What it does**: Rebuilds/refreshes `refresh configured providers` on `TuiClient`; calls `ProviderProfile::is_configured`, `AppConfig::load`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-495)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3846), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3805"></a>

#### `TuiClient::is_provider_configured` — `private` ([L3805–L3810](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3805))

```rust,ignore
fn is_provider_configured(&self, id: &str) -> bool
```

- **What it does**: Executes `is provider configured` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5413), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3812"></a>

#### `TuiClient::open_api_keys_modal` — `private` ([L3812–L3844](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3812))

```rust,ignore
fn open_api_keys_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open api keys modal` on `TuiClient`; calls `AuthMode::requires_token`, `ProviderProfile::masked_token`, `AppConfig::load`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`ProviderProfile::masked_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-masked_token-84), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-495)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3846"></a>

#### `TuiClient::open_provider_modal` — `private` ([L3846–L3861](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3846))

```rust,ignore
fn open_provider_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open provider modal` on `TuiClient`; calls `TuiClient::refresh_configured_providers`.
- **Calls**: [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3793)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3863"></a>

#### `TuiClient::open_model_modal` — `private` ([L3863–L3877](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3863))

```rust,ignore
fn open_model_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open model modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3879"></a>

#### `TuiClient::open_history_modal` — `private` ([L3879–L3890](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3879))

```rust,ignore
fn open_history_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open history modal` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1219)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1749), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2730), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3892"></a>

#### `TuiClient::open_markdown_picker` — `private` ([L3892–L3904](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3892))

```rust,ignore
fn open_markdown_picker(&mut self)
```

- **What it does**: Opens modal/resource for `open markdown picker` on `TuiClient`; calls `discover_previewable_files`.
- **Calls**: [`discover_previewable_files`](#fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-9003)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3906"></a>

#### `TuiClient::open_markdown_viewer` — `private` ([L3906–L3925](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3906))

```rust,ignore
fn open_markdown_viewer(&mut self, path_str: &str)
```

- **What it does**: Opens modal/resource for `open markdown viewer` on `TuiClient`; calls `expand_user_path`, `load_preview_lines_for_tui`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`load_preview_lines_for_tui`](#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-9033)
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-3927"></a>

#### `TuiClient::open_preview_full_modal` — `private` ([L3927–L3952](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3927))

```rust,ignore
fn open_preview_full_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open preview full modal` on `TuiClient`; calls `render_markdown_lines`, `html_to_readable_markdown`.
- **Calls**: [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1955)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954"></a>

#### `TuiClient::handle_modal_key` — `private` ([L3954–L4903](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3954))

```rust,ignore
fn handle_modal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle modal key` on `TuiClient`; calls `TuiClient::open_model_modal`, `TuiClient::open_provider_modal`, `TuiClient::send_cmd`, `TuiClient::copy_text_to_clipboard`.
- **Calls**: [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3863), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3846), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1219), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1730), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3906), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`ProviderProfile::masked_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-masked_token-84), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-558), [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3793), [`TuiClient::start_update_install`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-1035), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1019), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-3117), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4905), [`TuiClient::modal_state_mut`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-4925), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3812), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1711), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1683), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1698), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-495), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-372)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1822), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4905"></a>

#### `TuiClient::modal_len` — `private` ([L4905–L4923](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4905))

```rust,ignore
fn modal_len(&self) -> usize
```

- **What it does**: Executes `modal len` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1683), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1698), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1711)
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-4925"></a>

#### `TuiClient::modal_state_mut` — `private` ([L4925–L4943](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4925))

```rust,ignore
fn modal_state_mut(&mut self) -> Option<&mut ListState>
```

- **What it does**: Executes `modal state mut` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3954)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4945"></a>

#### `TuiClient::render_history_sidebar` — `private` ([L4945–L5226](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4945))

```rust,ignore
fn render_history_sidebar(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render history sidebar` on `TuiClient`; calls `truncate_ellipsis`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-245)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5228"></a>

#### `TuiClient::render_preview_panel` — `private` ([L5228–L5411](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5228))

```rust,ignore
fn render_preview_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render preview panel` on `TuiClient`; calls `truncate_ellipsis`, `render_markdown_lines`, `html_to_readable_markdown`, `prewrap_lines`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-8549), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5413), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5413"></a>

#### `TuiClient::render_inspector_panel` — `private` ([L5413–L5717](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5413))

```rust,ignore
fn render_inspector_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render inspector panel` on `TuiClient`; calls `TuiClient::is_provider_configured`, `TuiClient::render_preview_panel`, `infer_model_specs`, `truncate_ellipsis`.
- **Calls**: [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3805), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5228), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-559), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719"></a>

#### `TuiClient::render` — `private` ([L5719–L6626](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5719))

```rust,ignore
fn render(&mut self, frame: &mut ratatui::Frame<'_>)
```

- **What it does**: Renders `render` on `TuiClient`; calls `TuiClient::render_preview_panel`, `TuiClient::render_history_sidebar`, `TuiClient::render_inspector_panel`, `TuiClient::is_provider_configured`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5228), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4945), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5413), [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3805), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-8468), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-8633), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-490), [`extract_fenced_blocks`](#fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-158), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-8435), [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-8396), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-9822), [`[test] all_modals_and_history_sidebar_render_with_valid_hitboxes`](#fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-9895), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-10019)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628"></a>

#### `TuiClient::render_active_modal` — `private` ([L6628–L8393](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6628))

```rust,ignore
fn render_active_modal(&mut self, frame: &mut ratatui::Frame<'_>, active_modal: &mut Modal)
```

- **What it does**: Renders `render active modal` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::is_provider_configured`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1683), [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3805), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1698), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1711), [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-8931), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-187), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-372), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-8549), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-245), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-8884), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-559), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-368), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-8560)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_range-8396"></a>

#### `highlight_line_range` — `private` ([L8396–L8433](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8396))

```rust,ignore
fn highlight_line_range(line: &mut Line<'static>, lo: usize, hi: usize, bg: Color)
```

- **What it does**: Executes `highlight line range`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-8435)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-8435"></a>

#### `highlight_line_substring` — `private` ([L8435–L8466](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8435))

```rust,ignore
fn highlight_line_substring(line: &mut Line<'static>, query: &str, bg: Color)
```

- **What it does**: Executes `highlight line substring`; calls `highlight_line_range`.
- **Calls**: [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-8396)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719)

<a id="fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-8468"></a>

#### `wrap_styled_line_preserving_prefix` — `private` ([L8468–L8545](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8468))

```rust,ignore
fn wrap_styled_line_preserving_prefix( line: Line<'static>, prefix_spans_count: usize, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Executes `wrap styled line preserving prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-8549), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-8633), [`[test] long_prompt_wraps_vertically_without_overflowing`](#fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-9489)

<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_lines-8549"></a>

#### `prewrap_lines` — `private` ([L8549–L8557](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8549))

```rust,ignore
fn prewrap_lines(lines: Vec<Line<'static>>, width: usize) -> Vec<Line<'static>>
```

- **What it does**: Wraps every line to `width` columns up front so `lines.len()` equals the rendered row count (scroll limits computed from it then match what a wrapping `Paragraph` displays).
- **Calls**: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-8468)
- **Called by**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5228), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-8560), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-9137), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-9813)

<a id="fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-8560"></a>

#### `wrapped_row_count` — `private` ([L8560–L8569](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8560))

```rust,ignore
fn wrapped_row_count(text: &str, width: usize) -> usize
```

- **What it does**: Rows `text` occupies when word-wrapped to `width` columns.
- **Calls**: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-8549)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-9813)

<a id="fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-8571"></a>

#### `strip_transcript_row_prefix` — `private` ([L8571–L8585](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8571))

```rust,ignore
fn strip_transcript_row_prefix(row: &str) -> &str
```

- **What it does**: Executes `strip transcript row prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-8587)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-8587"></a>

#### `extract_pane_selection` — `private` ([L8587–L8631](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8587))

```rust,ignore
fn extract_pane_selection( rows: &[String], anchor: (usize, usize), cursor: (usize, usize), ) -> String
```

- **What it does**: Extracts structured items from `extract pane selection`; calls `strip_transcript_row_prefix`.
- **Calls**: [`strip_transcript_row_prefix`](#fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-8571)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1955), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`[test] pane_selection_strips_borders_and_clamps_to_chat`](#fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-9475)

<a id="fn-src-bin-hyprpilot-tui-rs-render_styled_message-8633"></a>

#### `render_styled_message` — `private` ([L8633–L8882](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8633))

```rust,ignore
fn render_styled_message( out: &mut Vec<Line<'static>>, role: &str, content: &str, model_name: &str, is_streaming: bool, max_width: usize, stats: Option<&ResponseStats>, compact_tool_cards: bool, )
```

- **What it does**: Renders `render styled message`; calls `ResponseStats::format_compact`, `truncate_ellipsis`, `wrap_styled_line_preserving_prefix`, `classify_friendly_error`.
- **Calls**: [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-8468), [`classify_friendly_error`](../ai_and_preview/index.html#fn-src-ai-mod-rs-classify_friendly_error-195), [`render_markdown_lines_cached_with_options`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached_with_options-24)
- **Called by**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3012), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719), [`[test] markdown_and_code_render_without_panicking`](#fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-9377), [`[test] wrap_preserves_border_prefix_and_styles`](#fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-9451)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_list-8884"></a>

#### `render_modal_list` — `private` ([L8884–L8929](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8884))

```rust,ignore
fn render_modal_list( frame: &mut ratatui::Frame<'_>, title: &str, items: Vec<ListItem<'_>>, state: &mut ListState, chips: &[(&str, &str)], ) -> Rect
```

- **What it does**: Renders `render modal list`; calls `centered_rect`, `render_modal_shell`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-8931), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-187), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-245)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628)

<a id="fn-src-bin-hyprpilot-tui-rs-centered_rect-8931"></a>

#### `centered_rect` — `private` ([L8931–L8948](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8931))

```rust,ignore
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect
```

- **What it does**: Executes `centered rect`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6628), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-8884)

<a id="fn-src-bin-hyprpilot-tui-rs-run_oneshot-8950"></a>

#### `run_oneshot` — `private` ([L8950–L9001](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8950))

```rust,ignore
fn run_oneshot(prompt: String) -> Result<()>
```

- **What it does**: Executes `run oneshot`; calls `AppConfig::active_provider`, `HistoryDb::create_conversation`, `HistoryDb::add_message`, `AppConfig::effective_system_prompt`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-566), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-573), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-548), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-620), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229)

<a id="fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-9003"></a>

#### `discover_previewable_files` — `private` ([L9003–L9031](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9003))

```rust,ignore
fn discover_previewable_files() -> Vec<String>
```

- **What it does**: Executes `discover previewable files`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3892)

<a id="fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-9033"></a>

#### `load_preview_lines_for_tui` — `private` ([L9033–L9062](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9033))

```rust,ignore
fn load_preview_lines_for_tui(path: &std::path::Path, width: usize) -> Result<Vec<Line<'static>>>
```

- **What it does**: Loads persisted data for `load preview lines for tui`; calls `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`, `extract_pdf_text`.
- **Calls**: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-56), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-171), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57)
- **Called by**: [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3906)

<a id="fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-9064"></a>

#### `read_stdin_or_path_markdown` — `private` ([L9064–L9095](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9064))

```rust,ignore
fn read_stdin_or_path_markdown(target: &str) -> Result<String>
```

- **What it does**: Executes `read stdin or path markdown`; calls `expand_user_path`, `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-56), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-171)
- **Called by**: [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-9097), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-9137)

<a id="fn-src-bin-hyprpilot-tui-rs-render_file_stdout-9097"></a>

#### `render_file_stdout` — `private` ([L9097–L9105](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9097))

```rust,ignore
fn render_file_stdout(target: &str) -> Result<()>
```

- **What it does**: Renders `render file stdout`; calls `read_stdin_or_path_markdown`, `render_markdown_ansi`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-9064), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-135)
- **Called by**: [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-9107), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229)

<a id="fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-9107"></a>

#### `preview_file_terminal` — `private` ([L9107–L9135](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9107))

```rust,ignore
fn preview_file_terminal(target: &str) -> Result<()>
```

- **What it does**: Executes `preview file terminal`; calls `expand_user_path`, `detect_preview_kind`, `inspect_pdf`, `state_dir`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-56), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-346), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-92), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-9097)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229)

<a id="fn-src-bin-hyprpilot-tui-rs-run_file_viewer-9137"></a>

#### `run_file_viewer` — `private` ([L9137–L9191](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9137))

```rust,ignore
fn run_file_viewer(target: &str) -> Result<()>
```

- **What it does**: Executes `run file viewer`; calls `read_stdin_or_path_markdown`, `TerminalGuard::enter`, `prewrap_lines`, `render_markdown_lines`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-9064), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-736), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-8549), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229)

<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-9198"></a>

#### `oneshot_prompt_from_args` — `private` ([L9198–L9227](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9198))

```rust,ignore
fn oneshot_prompt_from_args(args: &[String]) -> std::result::Result<String, String>
```

- **What it does**: Validates CLI arguments that fall through to one-shot prompt mode and returns the prompt. Without this, a mistyped flag (`--verison`) or a missing file (`notes.md`) would be sent to the AI provider as a prompt and saved to history. Anything starting with `-` is rejected unless the user separates the prompt with `--`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-9229), [`[test] oneshot_args_reject_unknown_flags_and_missing_files`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-9333), [`[test] oneshot_args_accept_plain_prompts_and_double_dash`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-9342)

<a id="fn-src-bin-hyprpilot-tui-rs-main-9229"></a>

#### `main` — `private` ([L9229–L9322](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9229))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `TuiClient::poll_server`, `TuiClient::render`, `TuiClient::handle_key`, `TuiClient::handle_mouse`.
- **Calls**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1955), [`TuiClient::handle_paste`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1595), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-785), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-362), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-9097), [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-9107), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-9137), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-9198), [`run_oneshot`](#fn-src-bin-hyprpilot-tui-rs-run_oneshot-8950), [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-884), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-736), [`stop_running_daemon_for_upgrade`](../daemon/index.html#fn-src-daemon-rs-stop_running_daemon_for_upgrade-3072)
- **Called by**: *entry point / closure / external*

### Unit / Integration Tests

<a id="fn-src-bin-hyprpilot-tui-rs-argv-9328"></a>
- **`argv`** ([L9328–L9330](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9328)) — Automated test verifying: argv. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-9333"></a>
- **`oneshot_args_reject_unknown_flags_and_missing_files`** ([L9333–L9339](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9333)) — Automated test verifying: oneshot args reject unknown flags and missing files. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-9198)
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-9342"></a>
- **`oneshot_args_accept_plain_prompts_and_double_dash`** ([L9342–L9359](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9342)) — Automated test verifying: oneshot args accept plain prompts and double dash. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-9198)
<a id="fn-src-bin-hyprpilot-tui-rs-word_delete_removes_last_word_cleanly-9362"></a>
- **`word_delete_removes_last_word_cleanly`** ([L9362–L9374](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9362)) — Automated test verifying: word delete removes last word cleanly. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-9377"></a>
- **`markdown_and_code_render_without_panicking`** ([L9377–L9390](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9377)) — Automated test verifying: markdown and code render without panicking. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-8633)
<a id="fn-src-bin-hyprpilot-tui-rs-trace_command_toggles_compact_tool_output_and_events_update_nodes-9393"></a>
- **`trace_command_toggles_compact_tool_output_and_events_update_nodes`** ([L9393–L9414](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9393)) — Automated test verifying: trace command toggles compact tool output and events update nodes. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-9417"></a>
- **`extracts_clean_copy_sections_without_tui_borders`** ([L9417–L9428](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9417)) — Automated test verifying: extracts clean copy sections without tui borders. Exercises: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-333)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-9431"></a>
- **`extracts_markdown_artifacts_and_infers_model_specs`** ([L9431–L9448](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9431)) — Automated test verifying: extracts markdown artifacts and infers model specs. Exercises: [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-548), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-490), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-559)
<a id="fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-9451"></a>
- **`wrap_preserves_border_prefix_and_styles`** ([L9451–L9472](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9451)) — Automated test verifying: wrap preserves border prefix and styles. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-8633)
<a id="fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-9475"></a>
- **`pane_selection_strips_borders_and_clamps_to_chat`** ([L9475–L9486](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9475)) — Automated test verifying: pane selection strips borders and clamps to chat. Exercises: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-8587)
<a id="fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-9489"></a>
- **`long_prompt_wraps_vertically_without_overflowing`** ([L9489–L9503](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9489)) — Automated test verifying: long prompt wraps vertically without overflowing. Exercises: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-8468)
<a id="fn-src-bin-hyprpilot-tui-rs-make_test_client-9505"></a>
- **`make_test_client`** ([L9505–L9635](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9505)) — Automated test verifying: make test client. Exercises: [`DaemonHandle::from_sender`](../daemon/index.html#fn-src-daemon-rs-daemonhandle-from_sender-2885)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-9638"></a>
- **`scrolling_up_during_stream_keeps_scroll_position`** ([L9638–L9658](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9638)) — Automated test verifying: scrolling up during stream keeps scroll position. Exercises: [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1223), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-9661"></a>
- **`scrolling_down_to_bottom_re_enables_auto_scroll`** ([L9661–L9674](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9661)) — Automated test verifying: scrolling down to bottom re enables auto scroll. Exercises: [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1228)
<a id="fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-9677"></a>
- **`client_mirrors_idle_stream_and_allows_switching_chats`** ([L9677–L9726](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9677)) — Automated test verifying: client mirrors idle stream and allows switching chats. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408)
<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-9729"></a>
- **`truncate_ellipsis_handles_bounds_and_unicode`** ([L9729–L9737](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9729)) — Automated test verifying: truncate ellipsis handles bounds and unicode. Exercises: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68)
<a id="fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-9740"></a>
- **`edit_command_branches_from_the_chosen_prompt`** ([L9740–L9801](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9740)) — Automated test verifying: edit command branches from the chosen prompt. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3214), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2630)
<a id="fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-9804"></a>
- **`base64_matches_rfc4648_vectors`** ([L9804–L9810](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9804)) — Automated test verifying: base64 matches rfc4648 vectors. Exercises: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-698)
<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-9813"></a>
- **`prewrap_counts_wrapped_rows_for_scroll_limits`** ([L9813–L9819](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9813)) — Automated test verifying: prewrap counts wrapped rows for scroll limits. Exercises: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-8549), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-8560)
<a id="fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-9822"></a>
- **`render_narrow_and_wide_panes_keep_hitboxes_within_bounds`** ([L9822–L9892](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9822)) — Automated test verifying: render narrow and wide panes keep hitboxes within bounds. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-490)
<a id="fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-9895"></a>
- **`all_modals_and_history_sidebar_render_with_valid_hitboxes`** ([L9895–L10016](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9895)) — Automated test verifying: all modals and history sidebar render with valid hitboxes. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719)
<a id="fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-10019"></a>
- **`tui_config_search_cursor_and_fenced_copy_work_accurately`** ([L10019–L10114](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10019)) — Automated test verifying: tui config search cursor and fenced copy work accurately. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1292), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5719), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2408)

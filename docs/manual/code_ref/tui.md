# Code Reference: Ratatui TUI & CLI Tools

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/bin/hyprpilot-tui.rs`](#file-src-bin-hyprpilot-tui-rs) ([src](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 9106 | 44 | 87 | 21 |

<a id="file-src-bin-hyprpilot-tui-rs"></a>

## File: `src/bin/hyprpilot-tui.rs` (9106 lines) — [View Full Source](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)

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
- **`struct SessionSnapshot`** (`private`, [L280–L307](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#280))
  - *Fields*: `provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `preview_side: String`, `pane_ratios: [u16; 3]`, `keybinds: TuiKeybinds`, `auto_preview_md: bool`, `zen_mode: bool`, `start_mode: String`, `show_tips: bool`, `layout_names: Vec<String>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_reply: String`, `status: String`, `providers: Vec<(String, String, String)>, // (id, name, model)`, `models: Vec<String>`, `history: Vec<WireConversation>`
- **`struct CopySection`** (`private`, [L316–L320](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#316))
  - *Fields*: `label: String`, `kind: &'static str`, `content: String`
- **`enum VimMode`** (`private`, [L418–L423](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#418))
  - *Variants*: `Insert`, `Normal`, `Search`, `Command`
- **`enum MouseAction`** (`private`, [L426–L443](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#426))
  - *Variants*: `ToggleMode`, `OpenProvider`, `OpenModel`, `OpenApiKeys`, `ToggleLinux`, `ToggleAgent`, `TogglePreview`, `SwapSide`, `OpenHistory`, `OpenCopy`, `OpenHelp`, `EnterInsert`, `EnterSearch`, `EnterCommand`, `StopStream`, `CheckOrInstallUpdate`
- **`enum ResizeDivider`** (`private`, [L446–L450](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#446))
  - *Variants*: `LeftCenter`, `CenterRight`, `PreviewSplit`
- **`enum FocusPane`** (`private`, [L453–L457](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#453))
  - *Variants*: `Chat`, `History`, `Inspector`
- **`struct TuiArtifact`** (`private`, [L460–L464](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#460))
  - *Fields*: `title: String`, `kind: String, // "markdown", "html", "svg", "code"`, `content: String`
- **`enum TuiUpdateEvent`** (`private`, [L574–L578](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#574))
  - *Variants*: `CheckFinished`, `InstallProgress`, `InstallFinished`
- **`enum UpdateModalState`** (`private`, [L580–L597](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#580))
  - *Variants*: `Checking`, `UpToDate`, `Available`, `Installing`, `Installed`, `Error`
- **`enum Modal`** (`private`, [L599–L661](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#599))
  - *Variants*: `None`, `Provider`, `Model`, `History`, `Help`, `MarkdownPicker`, `MarkdownViewer`, `PreviewFull`, `ModelSpecs`, `CopyPicker`, `CopyLines`, `EditPicker`, `Update`, `ApiKeys`, `AgentPrompt`
- **`struct TerminalGuard`** (`private`, [L666–L666](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#666))
  - *Purpose*: Owns raw mode + the alternate screen. Created *before* any terminal mode change so an early `?` return, or a panic (via the hook installed in `TerminalGuard::enter`), always restores the user's shell.
- **`type DaemonConn`** (`private`, [L724–L724](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#724))
- **`struct ConnState`** (`private`, [L728–L737](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#728))
  - *Purpose*: Connection bookkeeping that keeps the render loop responsive while the daemon is away.
  - *Fields*: `reconnect: Option<std::sync::mpsc::Receiver<Option<DaemonConn>>>`, `next_attempt: Option<std::time::Instant>`, `attempts: u32`, `disconnected: bool`, `pending_since: Option<std::time::Instant>`
- **`const PENDING_SEND_TIMEOUT`** (`private`, [L741–L741](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#741))
  - *Purpose*: A prompt the daemon never acknowledges (dropped, rejected, daemon busy) must not lock the input forever.
- **`struct TuiClient`** (`private`, [L743–L830](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#743))
  - *Fields*: `daemon: DaemonHandle`, `rx: mpsc::UnboundedReceiver<DaemonEvent>`, `snap: SessionSnapshot`, `input: String`, `input_cursor: usize`, `prompt_history: Vec<String>`, `prompt_history_idx: Option<usize>`, `first_global_sync: bool`, `pending_send: bool`, `conn: ConnState`, `branch_target: Option<(i64, usize)>`, `scroll_offset: u16`, `last_max_scroll: u16`, `auto_scroll: bool`, `modal: Modal`, `modal_filter: String`, `modal_filter_active: bool`, `modal_copy_preview_scroll: u16`, `modal_max_scroll: u16`, `modal_body_height: u16`, `should_quit: bool`, `tick: usize`, `local_notice: Option<String>`, `vim_mode: VimMode`

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68"></a>

#### `truncate_ellipsis` — `private` ([L68–L78](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#68))

```rust,ignore
fn truncate_ellipsis(s: &str, max_cols: usize) -> String
```

- **What it does**: Truncate `s` to at most `max_chars` display characters, appending `'…'` when clipped. Truncates `s` to `max_cols` terminal columns, ending in `…` when shortened. Wide (CJK, emoji) characters count as two columns.
- **Calls**: [`truncate_to_width`](../ai_and_preview/index.html#fn-src-markdown-rs-truncate_to_width-944)
- **Called by**: [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-179), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4261), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4538), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4719), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7784), [`[test] truncate_ellipsis_handles_bounds_and_unicode`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-8772)

<a id="fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81"></a>

#### `render_inner_scrollbar` — `private` ([L81–L102](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#81))

```rust,ignore
fn render_inner_scrollbar( frame: &mut ratatui::Frame<'_>, inner_area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar directly along the right edge of `inner_area`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4261), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4538), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7993)

<a id="fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105"></a>

#### `render_scrollbar` — `private` ([L105–L123](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#105))

```rust,ignore
fn render_scrollbar( frame: &mut ratatui::Frame<'_>, area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar inside a bordered `Block` (`area` includes top/bottom border rows).
- **Calls**: [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4719), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025)

<a id="fn-src-bin-hyprpilot-tui-rs-key_matches-125"></a>

#### `key_matches` — `private` ([L125–L149](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#125))

```rust,ignore
fn key_matches(code: KeyCode, binding: &str) -> bool
```

- **What it does**: Executes `key matches`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-151"></a>

#### `extract_fenced_blocks` — `private` ([L151–L176](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#151))

```rust,ignore
fn extract_fenced_blocks(content: &str) -> Vec<String>
```

- **What it does**: Extracts structured items from `extract fenced blocks`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_shell-179"></a>

#### `render_modal_shell` — `private` ([L179–L202](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#179))

```rust,ignore
fn render_modal_shell( frame: &mut ratatui::Frame<'_>, area: Rect, title: &str, border_color: Color, title_color: Color, ) -> Rect
```

- **What it does**: Clear a modal region, draw its single outer rounded frame, and return the inner rect.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7993)

<a id="fn-src-bin-hyprpilot-tui-rs-build_keycap_spans-205"></a>

#### `build_keycap_spans` — `private` ([L205–L234](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#205))

```rust,ignore
fn build_keycap_spans(defs: &[(&str, &str)], max_width: u16) -> Vec<Span<'static>>
```

- **What it does**: Build width-aware two-tone keycap spans (` key ` + `:label `) that never clip mid-chip.
- **Calls**: *none (leaf)*
- **Called by**: [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-237)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_footer-237"></a>

#### `render_modal_footer` — `private` ([L237–L252](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#237))

```rust,ignore
fn render_modal_footer( frame: &mut ratatui::Frame<'_>, rule_area: Rect, bar_area: Rect, chips: &[(&str, &str)], )
```

- **What it does**: Render a 1-row hairline rule and 1-row keycap bar inside a modal's bottom 2 rows.
- **Calls**: [`build_keycap_spans`](#fn-src-bin-hyprpilot-tui-rs-build_keycap_spans-205)
- **Called by**: [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4261), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7993)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-322"></a>

#### `extract_copy_sections` — `private` ([L322–L415](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#322))

```rust,ignore
fn extract_copy_sections(markdown: &str) -> Vec<CopySection>
```

- **What it does**: Extracts structured items from `extract copy sections`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2118), [`[test] extracts_clean_copy_sections_without_tui_borders`](#fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-8470)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_artifacts-466"></a>

#### `extract_artifacts` — `private` ([L466–L521](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#466))

```rust,ignore
fn extract_artifacts(messages: &[WireMessage]) -> Vec<TuiArtifact>
```

- **What it does**: Extracts structured items from `extract artifacts`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1163), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2337), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-8484), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-8852)

<a id="fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-523"></a>

#### `has_rich_md_artifact` — `private` ([L523–L532](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#523))

```rust,ignore
fn has_rich_md_artifact(messages: &[WireMessage]) -> bool
```

- **What it does**: Executes `has rich md artifact`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1163), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-8484)

<a id="fn-src-bin-hyprpilot-tui-rs-infer_model_specs-534"></a>

#### `infer_model_specs` — `private` ([L534–L572](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#534))

```rust,ignore
fn infer_model_specs(model: &str, provider_kind: &str) -> (&'static str, &'static str, &'static str)
```

- **What it does**: Executes `infer model specs`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4719), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-8484)

<a id="fn-src-bin-hyprpilot-tui-rs-base64_encode-669"></a>

#### `base64_encode` — `private` ([L669–L681](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#669))

```rust,ignore
fn base64_encode(data: &[u8]) -> String
```

- **What it does**: Standard (RFC 4648) base64, used for OSC 52 clipboard writes.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1492), [`[test] base64_matches_rfc4648_vectors`](#fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-8834)

<a id="fn-src-bin-hyprpilot-tui-rs-restore_terminal-683"></a>

#### `restore_terminal` — `private` ([L683–L691](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#683))

```rust,ignore
fn restore_terminal()
```

- **What it does**: Executes `restore terminal`.
- **Calls**: *none (leaf)*
- **Called by**: [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-694), [`TerminalGuard::drop`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-719)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-694"></a>

#### `TerminalGuard::enter` — `private` ([L694–L715](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#694))

```rust,ignore
fn enter(mouse_and_keys: bool) -> Result<Self>
```

- **What it does**: Executes `enter` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-683)
- **Called by**: [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-8224), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8316)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-719"></a>

#### `TerminalGuard::drop` — `private` ([L719–L721](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#719))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-683)
- **Called by**: *entry point / closure / external*

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-833"></a>

#### `TuiClient::connect` — `private` ([L833–L957](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#833))

```rust,ignore
fn connect() -> Result<Self>
```

- **What it does**: Establishes connection and initializes client state `connect` on `TuiClient`; calls `ProviderProfile::is_configured`, `TuiClient::send_cmd`, `TuiClient::start_update_check`, `connect_or_spawn_daemon`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1090), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-959), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-2048), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-449)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8316)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-959"></a>

#### `TuiClient::start_update_check` — `private` ([L959–L972](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#959))

```rust,ignore
fn start_update_check(&mut self, manual: bool)
```

- **What it does**: Executes `start update check` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-833), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-974"></a>

#### `TuiClient::start_update_install` — `private` ([L974–L991](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#974))

```rust,ignore
fn start_update_install(&mut self, info: hyprpilot::updater::UpdateInfo)
```

- **What it does**: Executes `start update install` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-993"></a>

#### `TuiClient::poll_updater` — `private` ([L993–L1088](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#993))

```rust,ignore
fn poll_updater(&mut self)
```

- **What it does**: Drains queued events and updates state `poll updater` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1163)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1090"></a>

#### `TuiClient::send_cmd` — `private` ([L1090–L1092](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1090))

```rust,ignore
fn send_cmd(&mut self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send cmd` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-833), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1708), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3337), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1094"></a>

#### `TuiClient::scroll_chat_up` — `private` ([L1094–L1097](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1094))

```rust,ignore
fn scroll_chat_up(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat up` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1708), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-8681)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1099"></a>

#### `TuiClient::scroll_chat_down` — `private` ([L1099–L1108](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1099))

```rust,ignore
fn scroll_chat_down(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat down` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1708), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450), [`[test] scrolling_down_to_bottom_re_enables_auto_scroll`](#fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-8704)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1112"></a>

#### `TuiClient::poll_connection` — `private` ([L1112–L1161](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1112))

```rust,ignore
fn poll_connection(&mut self)
```

- **What it does**: Drives the background reconnect (never blocks the render loop) and expires a prompt the daemon never acknowledged.
- **Calls**: [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-2048)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1163)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1163"></a>

#### `TuiClient::poll_server` — `private` ([L1163–L1379](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1163))

```rust,ignore
fn poll_server(&mut self)
```

- **What it does**: Drains queued events and updates state `poll server` on `TuiClient`; calls `TuiClient::poll_connection`, `TuiClient::poll_updater`, `TuiClient::refresh_configured_providers`, `extract_artifacts`.
- **Calls**: [`TuiClient::poll_connection`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1112), [`TuiClient::poll_updater`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-993), [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3251), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-466), [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-523)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8316), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-8681), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-8720), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-9017)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1381"></a>

#### `TuiClient::input_char_len` — `private` ([L1381–L1383](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1381))

```rust,ignore
fn input_char_len(&self) -> usize
```

- **What it does**: Executes `input char len` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1393), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1400), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1411), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1428), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1385"></a>

#### `TuiClient::byte_idx_at_char` — `private` ([L1385–L1391](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1385))

```rust,ignore
fn byte_idx_at_char(&self, char_idx: usize) -> usize
```

- **What it does**: Executes `byte idx at char` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1393), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1400), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1411), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1428)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1393"></a>

#### `TuiClient::insert_char_at_cursor` — `private` ([L1393–L1398](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1393))

```rust,ignore
fn insert_char_at_cursor(&mut self, c: char)
```

- **What it does**: Executes `insert char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1381), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1385)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1400"></a>

#### `TuiClient::delete_char_before_cursor` — `private` ([L1400–L1409](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1400))

```rust,ignore
fn delete_char_before_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char before cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1381), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1385)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1411"></a>

#### `TuiClient::delete_char_at_cursor` — `private` ([L1411–L1420](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1411))

```rust,ignore
fn delete_char_at_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1381), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1385)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1422"></a>

#### `TuiClient::clear_input` — `private` ([L1422–L1426](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1422))

```rust,ignore
fn clear_input(&mut self)
```

- **What it does**: Executes `clear input` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1428"></a>

#### `TuiClient::delete_prev_word` — `private` ([L1428–L1446](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1428))

```rust,ignore
fn delete_prev_word(&mut self)
```

- **What it does**: Deletes persisted record for `delete prev word` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1381), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1385)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1448"></a>

#### `TuiClient::filtered_providers` — `private` ([L1448–L1461](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1448))

```rust,ignore
fn filtered_providers(&self) -> Vec<(String, String, String)>
```

- **What it does**: Executes `filtered providers` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1577), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4221), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1463"></a>

#### `TuiClient::filtered_models` — `private` ([L1463–L1474](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1463))

```rust,ignore
fn filtered_models(&self) -> Vec<String>
```

- **What it does**: Executes `filtered models` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1577), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4221), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1476"></a>

#### `TuiClient::filtered_history` — `private` ([L1476–L1490](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1476))

```rust,ignore
fn filtered_history(&self) -> Vec<WireConversation>
```

- **What it does**: Executes `filtered history` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1577), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4221), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1492"></a>

#### `TuiClient::copy_text_to_clipboard` — `private` ([L1492–L1505](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1492))

```rust,ignore
fn copy_text_to_clipboard(&mut self, text: &str, notice: &str)
```

- **What it does**: Executes `copy text to clipboard` on `TuiClient`; calls `base64_encode`.
- **Calls**: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-669)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1577), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1708), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507"></a>

#### `TuiClient::trigger_mouse_action` — `private` ([L1507–L1575](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1507))

```rust,ignore
fn trigger_mouse_action(&mut self, action: MouseAction)
```

- **What it does**: Executes `trigger mouse action` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_api_keys_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3304), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3321), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3270), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1090), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2337), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3337), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2118), [`TuiClient::start_update_install`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-974), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-959)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1708), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1577"></a>

#### `TuiClient::handle_modal_mouse` — `private` ([L1577–L1706](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1577))

```rust,ignore
fn handle_modal_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle modal mouse` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::copy_text_to_clipboard`, `TuiClient::filtered_providers`, `TuiClient::filtered_models`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1492), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1448), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1463), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1476)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1708)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1708"></a>

#### `TuiClient::handle_mouse` — `private` ([L1708–L2116](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1708))

```rust,ignore
fn handle_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle mouse` on `TuiClient`; calls `TuiClient::handle_modal_mouse`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_preview_full_modal`, `TuiClient::trigger_mouse_action`.
- **Calls**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1577), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1492), [`TuiClient::open_preview_full_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-3382), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1090), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1094), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1099), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7742)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8316)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2118"></a>

#### `TuiClient::open_copy_modal` — `private` ([L2118–L2143](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2118))

```rust,ignore
fn open_copy_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open copy modal` on `TuiClient`; calls `extract_copy_sections`.
- **Calls**: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-322)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145"></a>

#### `TuiClient::handle_key` — `private` ([L2145–L2335](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2145))

```rust,ignore
fn handle_key(&mut self, code: KeyCode, mods: KeyModifiers)
```

- **What it does**: Dispatches and processes `handle key` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::delete_prev_word`, `TuiClient::scroll_chat_down`, `TuiClient::clear_input`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1428), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1099), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1422), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1094), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1381), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1393), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1492), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3304), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3321), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3270), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3337), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3348), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2337), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1090), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2118), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2704), [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2807), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7742)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8316), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-8720), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8783), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-9017)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2337"></a>

#### `TuiClient::toggle_artifact_preview` — `private` ([L2337–L2353](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2337))

```rust,ignore
fn toggle_artifact_preview(&mut self)
```

- **What it does**: Toggles state for `toggle artifact preview` on `TuiClient`; calls `extract_artifacts`.
- **Calls**: [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-466)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355"></a>

#### `TuiClient::handle_insert_key` — `private` ([L2355–L2448](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2355))

```rust,ignore
fn handle_insert_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle insert key` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_history_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3304), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3321), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3337), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1090), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1422), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1381), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1411), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1400), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1094), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1099), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1393)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8783)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450"></a>

#### `TuiClient::handle_normal_key` — `private` ([L2450–L2702](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2450))

```rust,ignore
fn handle_normal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle normal key` on `TuiClient`; calls `TuiClient::trigger_mouse_action`, `TuiClient::toggle_artifact_preview`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_copy_modal`.
- **Calls**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2337), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1492), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2118), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1090), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1099), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1094), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2790), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3321), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3304), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3337), [`key_matches`](#fn-src-bin-hyprpilot-tui-rs-key_matches-125)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2704"></a>

#### `TuiClient::handle_search_key` — `private` ([L2704–L2729](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2704))

```rust,ignore
fn handle_search_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle search key` on `TuiClient`; calls `TuiClient::jump_to_match_idx`, `TuiClient::update_search_matches`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2774), [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2731)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2731"></a>

#### `TuiClient::update_search_matches` — `private` ([L2731–L2772](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2731))

```rust,ignore
fn update_search_matches(&mut self)
```

- **What it does**: Executes `update search matches` on `TuiClient`; calls `render_styled_message`.
- **Calls**: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7784)
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2704)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2774"></a>

#### `TuiClient::jump_to_match_idx` — `private` ([L2774–L2788](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2774))

```rust,ignore
fn jump_to_match_idx(&mut self, idx: usize)
```

- **What it does**: Executes `jump to match idx` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2704), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2790)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2790"></a>

#### `TuiClient::jump_search_match` — `private` ([L2790–L2805](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2790))

```rust,ignore
fn jump_search_match(&mut self, forward: bool)
```

- **What it does**: Executes `jump search match` on `TuiClient`; calls `TuiClient::jump_to_match_idx`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2774)
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2807"></a>

#### `TuiClient::handle_command_key` — `private` ([L2807–L2825](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2807))

```rust,ignore
fn handle_command_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle command key` on `TuiClient`; calls `TuiClient::execute_vim_command`.
- **Calls**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2829"></a>

#### `TuiClient::start_branch_edit` — `private` ([L2829–L2881](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2829))

```rust,ignore
fn start_branch_edit(&mut self, arg: &str)
```

- **What it does**: `:edit [N]`: loads your Nth prompt of this chat (1-based, default the last) into the input; Enter then resends it as a new branch, keeping the original chat intact.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883"></a>

#### `TuiClient::execute_vim_command` — `private` ([L2883–L3249](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2883))

```rust,ignore
fn execute_vim_command(&mut self, raw: &str)
```

- **What it does**: Executes `execute vim command` on `TuiClient`; calls `TuiClient::send_cmd`, `TuiClient::open_api_keys_modal`, `TuiClient::start_update_check`, `TuiClient::toggle_artifact_preview`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1090), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3270), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-959), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2337), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2829), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3321), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3304), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3337), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2118), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3348), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3362), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-323), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-327)
- **Called by**: [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2807), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8783)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3251"></a>

#### `TuiClient::refresh_configured_providers` — `private` ([L3251–L3261](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3251))

```rust,ignore
fn refresh_configured_providers(&mut self)
```

- **What it does**: Rebuilds/refreshes `refresh configured providers` on `TuiClient`; calls `ProviderProfile::is_configured`, `AppConfig::load`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-449)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1163), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3304), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3263"></a>

#### `TuiClient::is_provider_configured` — `private` ([L3263–L3268](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3263))

```rust,ignore
fn is_provider_configured(&self, id: &str) -> bool
```

- **What it does**: Executes `is provider configured` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4719), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3270"></a>

#### `TuiClient::open_api_keys_modal` — `private` ([L3270–L3302](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3270))

```rust,ignore
fn open_api_keys_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open api keys modal` on `TuiClient`; calls `AuthMode::requires_token`, `ProviderProfile::masked_token`, `AppConfig::load`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`ProviderProfile::masked_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-masked_token-71), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-449)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3304"></a>

#### `TuiClient::open_provider_modal` — `private` ([L3304–L3319](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3304))

```rust,ignore
fn open_provider_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open provider modal` on `TuiClient`; calls `TuiClient::refresh_configured_providers`.
- **Calls**: [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3251)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3321"></a>

#### `TuiClient::open_model_modal` — `private` ([L3321–L3335](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3321))

```rust,ignore
fn open_model_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open model modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3337"></a>

#### `TuiClient::open_history_modal` — `private` ([L3337–L3346](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3337))

```rust,ignore
fn open_history_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open history modal` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1090)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1507), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2450), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3348"></a>

#### `TuiClient::open_markdown_picker` — `private` ([L3348–L3360](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3348))

```rust,ignore
fn open_markdown_picker(&mut self)
```

- **What it does**: Opens modal/resource for `open markdown picker` on `TuiClient`; calls `discover_previewable_files`.
- **Calls**: [`discover_previewable_files`](#fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-8111)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3362"></a>

#### `TuiClient::open_markdown_viewer` — `private` ([L3362–L3380](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3362))

```rust,ignore
fn open_markdown_viewer(&mut self, path_str: &str)
```

- **What it does**: Opens modal/resource for `open markdown viewer` on `TuiClient`; calls `expand_user_path`, `load_preview_lines_for_tui`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`load_preview_lines_for_tui`](#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-8134)
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-3382"></a>

#### `TuiClient::open_preview_full_modal` — `private` ([L3382–L3407](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3382))

```rust,ignore
fn open_preview_full_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open preview full modal` on `TuiClient`; calls `render_markdown_lines`, `html_to_readable_markdown`.
- **Calls**: [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1708)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409"></a>

#### `TuiClient::handle_modal_key` — `private` ([L3409–L4219](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3409))

```rust,ignore
fn handle_modal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle modal key` on `TuiClient`; calls `TuiClient::open_model_modal`, `TuiClient::open_provider_modal`, `TuiClient::send_cmd`, `TuiClient::copy_text_to_clipboard`.
- **Calls**: [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3321), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3304), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1090), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1492), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3362), [`ProviderProfile::masked_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-masked_token-71), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-500), [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3251), [`TuiClient::start_update_install`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-974), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-959), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2829), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4221), [`TuiClient::modal_state_mut`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-4241), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3270), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1476), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1448), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1463), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-449), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-327)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1577), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4221"></a>

#### `TuiClient::modal_len` — `private` ([L4221–L4239](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4221))

```rust,ignore
fn modal_len(&self) -> usize
```

- **What it does**: Executes `modal len` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1448), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1463), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1476)
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-4241"></a>

#### `TuiClient::modal_state_mut` — `private` ([L4241–L4259](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4241))

```rust,ignore
fn modal_state_mut(&mut self) -> Option<&mut ListState>
```

- **What it does**: Executes `modal state mut` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3409)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4261"></a>

#### `TuiClient::render_history_sidebar` — `private` ([L4261–L4536](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4261))

```rust,ignore
fn render_history_sidebar(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render history sidebar` on `TuiClient`; calls `truncate_ellipsis`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-237)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4538"></a>

#### `TuiClient::render_preview_panel` — `private` ([L4538–L4717](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4538))

```rust,ignore
fn render_preview_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render preview panel` on `TuiClient`; calls `truncate_ellipsis`, `render_markdown_lines`, `html_to_readable_markdown`, `prewrap_lines`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7704), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4719), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4719"></a>

#### `TuiClient::render_inspector_panel` — `private` ([L4719–L5023](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4719))

```rust,ignore
fn render_inspector_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render inspector panel` on `TuiClient`; calls `TuiClient::is_provider_configured`, `TuiClient::render_preview_panel`, `infer_model_specs`, `truncate_ellipsis`.
- **Calls**: [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3263), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4538), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-534), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025"></a>

#### `TuiClient::render` — `private` ([L5025–L5898](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5025))

```rust,ignore
fn render(&mut self, frame: &mut ratatui::Frame<'_>)
```

- **What it does**: Renders `render` on `TuiClient`; calls `TuiClient::render_preview_panel`, `TuiClient::render_history_sidebar`, `TuiClient::render_inspector_panel`, `TuiClient::is_provider_configured`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4538), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4261), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4719), [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3263), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-7634), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7784), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-466), [`extract_fenced_blocks`](#fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-151), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-7606), [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-7573), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8316), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-8852), [`[test] all_modals_and_history_sidebar_render_with_valid_hitboxes`](#fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-8915), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-9017)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900"></a>

#### `TuiClient::render_active_modal` — `private` ([L5900–L7569](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5900))

```rust,ignore
fn render_active_modal(&mut self, frame: &mut ratatui::Frame<'_>, active_modal: &mut Modal)
```

- **What it does**: Renders `render active modal` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::is_provider_configured`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1448), [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3263), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1463), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1476), [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-8040), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-179), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-327), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7704), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-237), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7993), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-534), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-323), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7715)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_range-7573"></a>

#### `highlight_line_range` — `private` ([L7573–L7604](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7573))

```rust,ignore
fn highlight_line_range(line: &mut Line<'static>, lo: usize, hi: usize, bg: Color)
```

- **What it does**: Executes `highlight line range`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-7606)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-7606"></a>

#### `highlight_line_substring` — `private` ([L7606–L7632](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7606))

```rust,ignore
fn highlight_line_substring(line: &mut Line<'static>, query: &str, bg: Color)
```

- **What it does**: Executes `highlight line substring`; calls `highlight_line_range`.
- **Calls**: [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-7573)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025)

<a id="fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-7634"></a>

#### `wrap_styled_line_preserving_prefix` — `private` ([L7634–L7700](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7634))

```rust,ignore
fn wrap_styled_line_preserving_prefix( line: Line<'static>, prefix_spans_count: usize, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Executes `wrap styled line preserving prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7704), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7784), [`[test] long_prompt_wraps_vertically_without_overflowing`](#fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-8541)

<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7704"></a>

#### `prewrap_lines` — `private` ([L7704–L7712](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7704))

```rust,ignore
fn prewrap_lines(lines: Vec<Line<'static>>, width: usize) -> Vec<Line<'static>>
```

- **What it does**: Wraps every line to `width` columns up front so `lines.len()` equals the rendered row count (scroll limits computed from it then match what a wrapping `Paragraph` displays).
- **Calls**: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-7634)
- **Called by**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4538), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7715), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-8224), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-8843)

<a id="fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7715"></a>

#### `wrapped_row_count` — `private` ([L7715–L7724](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7715))

```rust,ignore
fn wrapped_row_count(text: &str, width: usize) -> usize
```

- **What it does**: Rows `text` occupies when word-wrapped to `width` columns.
- **Calls**: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7704)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-8843)

<a id="fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-7726"></a>

#### `strip_transcript_row_prefix` — `private` ([L7726–L7740](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7726))

```rust,ignore
fn strip_transcript_row_prefix(row: &str) -> &str
```

- **What it does**: Executes `strip transcript row prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7742)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7742"></a>

#### `extract_pane_selection` — `private` ([L7742–L7782](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7742))

```rust,ignore
fn extract_pane_selection( rows: &[String], anchor: (usize, usize), cursor: (usize, usize), ) -> String
```

- **What it does**: Extracts structured items from `extract pane selection`; calls `strip_transcript_row_prefix`.
- **Calls**: [`strip_transcript_row_prefix`](#fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-7726)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1708), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`[test] pane_selection_strips_borders_and_clamps_to_chat`](#fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-8527)

<a id="fn-src-bin-hyprpilot-tui-rs-render_styled_message-7784"></a>

#### `render_styled_message` — `private` ([L7784–L7991](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7784))

```rust,ignore
fn render_styled_message( out: &mut Vec<Line<'static>>, role: &str, content: &str, model_name: &str, is_streaming: bool, max_width: usize, stats: Option<&ResponseStats>, )
```

- **What it does**: Renders `render styled message`; calls `ResponseStats::format_compact`, `truncate_ellipsis`, `wrap_styled_line_preserving_prefix`, `render_markdown_lines_cached`.
- **Calls**: [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-7634), [`render_markdown_lines_cached`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached-16)
- **Called by**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2731), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025), [`[test] markdown_and_code_render_without_panicking`](#fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-8455), [`[test] wrap_preserves_border_prefix_and_styles`](#fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-8504)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_list-7993"></a>

#### `render_modal_list` — `private` ([L7993–L8038](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7993))

```rust,ignore
fn render_modal_list( frame: &mut ratatui::Frame<'_>, title: &str, items: Vec<ListItem<'_>>, state: &mut ListState, chips: &[(&str, &str)], ) -> Rect
```

- **What it does**: Renders `render modal list`; calls `centered_rect`, `render_modal_shell`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-8040), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-179), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-237)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900)

<a id="fn-src-bin-hyprpilot-tui-rs-centered_rect-8040"></a>

#### `centered_rect` — `private` ([L8040–L8057](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8040))

```rust,ignore
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect
```

- **What it does**: Executes `centered rect`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-5900), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-7993)

<a id="fn-src-bin-hyprpilot-tui-rs-run_oneshot-8059"></a>

#### `run_oneshot` — `private` ([L8059–L8109](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8059))

```rust,ignore
fn run_oneshot(prompt: String) -> Result<()>
```

- **What it does**: Executes `run oneshot`; calls `AppConfig::active_provider`, `HistoryDb::create_conversation`, `HistoryDb::add_message`, `AppConfig::effective_system_prompt`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-508), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-200), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-515), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-490), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-359), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8316)

<a id="fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-8111"></a>

#### `discover_previewable_files` — `private` ([L8111–L8132](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8111))

```rust,ignore
fn discover_previewable_files() -> Vec<String>
```

- **What it does**: Executes `discover previewable files`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3348)

<a id="fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-8134"></a>

#### `load_preview_lines_for_tui` — `private` ([L8134–L8155](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8134))

```rust,ignore
fn load_preview_lines_for_tui(path: &std::path::Path, width: usize) -> Result<Vec<Line<'static>>>
```

- **What it does**: Loads persisted data for `load preview lines for tui`; calls `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`, `extract_pdf_text`.
- **Calls**: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-165), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47)
- **Called by**: [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3362)

<a id="fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-8157"></a>

#### `read_stdin_or_path_markdown` — `private` ([L8157–L8182](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8157))

```rust,ignore
fn read_stdin_or_path_markdown(target: &str) -> Result<String>
```

- **What it does**: Executes `read stdin or path markdown`; calls `expand_user_path`, `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-199), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-165)
- **Called by**: [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-8184), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-8224)

<a id="fn-src-bin-hyprpilot-tui-rs-render_file_stdout-8184"></a>

#### `render_file_stdout` — `private` ([L8184–L8192](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8184))

```rust,ignore
fn render_file_stdout(target: &str) -> Result<()>
```

- **What it does**: Renders `render file stdout`; calls `read_stdin_or_path_markdown`, `render_markdown_ansi`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-8157), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-115)
- **Called by**: [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-8194), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8316)

<a id="fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-8194"></a>

#### `preview_file_terminal` — `private` ([L8194–L8222](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8194))

```rust,ignore
fn preview_file_terminal(target: &str) -> Result<()>
```

- **What it does**: Executes `preview file terminal`; calls `expand_user_path`, `detect_preview_kind`, `inspect_pdf`, `state_dir`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-299), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-86), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-8184)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8316)

<a id="fn-src-bin-hyprpilot-tui-rs-run_file_viewer-8224"></a>

#### `run_file_viewer` — `private` ([L8224–L8278](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8224))

```rust,ignore
fn run_file_viewer(target: &str) -> Result<()>
```

- **What it does**: Executes `run file viewer`; calls `read_stdin_or_path_markdown`, `TerminalGuard::enter`, `prewrap_lines`, `render_markdown_lines`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-8157), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-694), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7704), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8316)

<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-8285"></a>

#### `oneshot_prompt_from_args` — `private` ([L8285–L8314](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8285))

```rust,ignore
fn oneshot_prompt_from_args(args: &[String]) -> std::result::Result<String, String>
```

- **What it does**: Validates CLI arguments that fall through to one-shot prompt mode and returns the prompt. Without this, a mistyped flag (`--verison`) or a missing file (`notes.md`) would be sent to the AI provider as a prompt and saved to history. Anything starting with `-` is rejected unless the user separates the prompt with `--`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8316), [`[test] oneshot_args_reject_unknown_flags_and_missing_files`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-8411), [`[test] oneshot_args_accept_plain_prompts_and_double_dash`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-8420)

<a id="fn-src-bin-hyprpilot-tui-rs-main-8316"></a>

#### `main` — `private` ([L8316–L8400](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8316))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `TuiClient::poll_server`, `TuiClient::render`, `TuiClient::handle_key`, `TuiClient::handle_mouse`.
- **Calls**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1163), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1708), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-655), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-317), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-8184), [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-8194), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-8224), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-8285), [`run_oneshot`](#fn-src-bin-hyprpilot-tui-rs-run_oneshot-8059), [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-833), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-694)
- **Called by**: *entry point / closure / external*

### Unit / Integration Tests

<a id="fn-src-bin-hyprpilot-tui-rs-argv-8406"></a>
- **`argv`** ([L8406–L8408](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8406)) — Automated test verifying: argv. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-8411"></a>
- **`oneshot_args_reject_unknown_flags_and_missing_files`** ([L8411–L8417](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8411)) — Automated test verifying: oneshot args reject unknown flags and missing files. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-8285)
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-8420"></a>
- **`oneshot_args_accept_plain_prompts_and_double_dash`** ([L8420–L8437](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8420)) — Automated test verifying: oneshot args accept plain prompts and double dash. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-8285)
<a id="fn-src-bin-hyprpilot-tui-rs-word_delete_removes_last_word_cleanly-8440"></a>
- **`word_delete_removes_last_word_cleanly`** ([L8440–L8452](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8440)) — Automated test verifying: word delete removes last word cleanly. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-8455"></a>
- **`markdown_and_code_render_without_panicking`** ([L8455–L8467](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8455)) — Automated test verifying: markdown and code render without panicking. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7784)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-8470"></a>
- **`extracts_clean_copy_sections_without_tui_borders`** ([L8470–L8481](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8470)) — Automated test verifying: extracts clean copy sections without tui borders. Exercises: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-322)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-8484"></a>
- **`extracts_markdown_artifacts_and_infers_model_specs`** ([L8484–L8501](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8484)) — Automated test verifying: extracts markdown artifacts and infers model specs. Exercises: [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-523), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-466), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-534)
<a id="fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-8504"></a>
- **`wrap_preserves_border_prefix_and_styles`** ([L8504–L8524](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8504)) — Automated test verifying: wrap preserves border prefix and styles. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7784)
<a id="fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-8527"></a>
- **`pane_selection_strips_borders_and_clamps_to_chat`** ([L8527–L8538](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8527)) — Automated test verifying: pane selection strips borders and clamps to chat. Exercises: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7742)
<a id="fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-8541"></a>
- **`long_prompt_wraps_vertically_without_overflowing`** ([L8541–L8555](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8541)) — Automated test verifying: long prompt wraps vertically without overflowing. Exercises: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-7634)
<a id="fn-src-bin-hyprpilot-tui-rs-make_test_client-8557"></a>
- **`make_test_client`** ([L8557–L8678](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8557)) — Automated test verifying: make test client. Exercises: [`DaemonHandle::from_sender`](../daemon/index.html#fn-src-daemon-rs-daemonhandle-from_sender-2015)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-8681"></a>
- **`scrolling_up_during_stream_keeps_scroll_position`** ([L8681–L8701](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8681)) — Automated test verifying: scrolling up during stream keeps scroll position. Exercises: [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1094), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1163)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-8704"></a>
- **`scrolling_down_to_bottom_re_enables_auto_scroll`** ([L8704–L8717](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8704)) — Automated test verifying: scrolling down to bottom re enables auto scroll. Exercises: [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1099)
<a id="fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-8720"></a>
- **`client_mirrors_idle_stream_and_allows_switching_chats`** ([L8720–L8769](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8720)) — Automated test verifying: client mirrors idle stream and allows switching chats. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1163), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145)
<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-8772"></a>
- **`truncate_ellipsis_handles_bounds_and_unicode`** ([L8772–L8780](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8772)) — Automated test verifying: truncate ellipsis handles bounds and unicode. Exercises: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68)
<a id="fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8783"></a>
- **`edit_command_branches_from_the_chosen_prompt`** ([L8783–L8831](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8783)) — Automated test verifying: edit command branches from the chosen prompt. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2883), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2355)
<a id="fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-8834"></a>
- **`base64_matches_rfc4648_vectors`** ([L8834–L8840](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8834)) — Automated test verifying: base64 matches rfc4648 vectors. Exercises: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-669)
<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-8843"></a>
- **`prewrap_counts_wrapped_rows_for_scroll_limits`** ([L8843–L8849](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8843)) — Automated test verifying: prewrap counts wrapped rows for scroll limits. Exercises: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7704), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7715)
<a id="fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-8852"></a>
- **`render_narrow_and_wide_panes_keep_hitboxes_within_bounds`** ([L8852–L8912](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8852)) — Automated test verifying: render narrow and wide panes keep hitboxes within bounds. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-466)
<a id="fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-8915"></a>
- **`all_modals_and_history_sidebar_render_with_valid_hitboxes`** ([L8915–L9014](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8915)) — Automated test verifying: all modals and history sidebar render with valid hitboxes. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025)
<a id="fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-9017"></a>
- **`tui_config_search_cursor_and_fenced_copy_work_accurately`** ([L9017–L9105](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9017)) — Automated test verifying: tui config search cursor and fenced copy work accurately. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1163), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5025), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2145)

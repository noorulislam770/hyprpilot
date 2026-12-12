# Code Reference: Ratatui TUI & CLI Tools

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/bin/hyprpilot-tui.rs`](#file-src-bin-hyprpilot-tui-rs) ([src](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 9318 | 44 | 88 | 21 |

<a id="file-src-bin-hyprpilot-tui-rs"></a>

## File: `src/bin/hyprpilot-tui.rs` (9318 lines) — [View Full Source](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)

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
- **`struct SessionSnapshot`** (`private`, [L280–L308](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#280))
  - *Fields*: `provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `web_search_enabled: bool`, `preview_side: String`, `pane_ratios: [u16; 3]`, `keybinds: TuiKeybinds`, `auto_preview_md: bool`, `zen_mode: bool`, `start_mode: String`, `show_tips: bool`, `layout_names: Vec<String>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_reply: String`, `status: String`, `providers: Vec<(String, String, String)>, // (id, name, model)`, `models: Vec<String>`
- **`struct CopySection`** (`private`, [L317–L321](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#317))
  - *Fields*: `label: String`, `kind: &'static str`, `content: String`
- **`enum VimMode`** (`private`, [L419–L424](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#419))
  - *Variants*: `Insert`, `Normal`, `Search`, `Command`
- **`enum MouseAction`** (`private`, [L427–L445](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#427))
  - *Variants*: `ToggleMode`, `OpenProvider`, `OpenModel`, `OpenApiKeys`, `ToggleLinux`, `ToggleWeb`, `ToggleAgent`, `TogglePreview`, `SwapSide`, `OpenHistory`, `OpenCopy`, `OpenHelp`, `EnterInsert`, `EnterSearch`, `EnterCommand`, `StopStream`, `CheckOrInstallUpdate`
- **`enum ResizeDivider`** (`private`, [L448–L452](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#448))
  - *Variants*: `LeftCenter`, `CenterRight`, `PreviewSplit`
- **`enum FocusPane`** (`private`, [L455–L459](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#455))
  - *Variants*: `Chat`, `History`, `Inspector`
- **`struct TuiArtifact`** (`private`, [L462–L466](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#462))
  - *Fields*: `title: String`, `kind: String, // "markdown", "html", "svg", "code"`, `content: String`
- **`enum TuiUpdateEvent`** (`private`, [L576–L580](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#576))
  - *Variants*: `CheckFinished`, `InstallProgress`, `InstallFinished`
- **`enum UpdateModalState`** (`private`, [L582–L599](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#582))
  - *Variants*: `Checking`, `UpToDate`, `Available`, `Installing`, `Installed`, `Error`
- **`enum Modal`** (`private`, [L601–L664](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#601))
  - *Variants*: `None`, `Provider`, `Model`, `History`, `Help`, `MarkdownPicker`, `MarkdownViewer`, `PreviewFull`, `ModelSpecs`, `CopyPicker`, `CopyLines`, `EditPicker`, `Update`, `ApiKeys`, `AgentPrompt`
- **`struct TerminalGuard`** (`private`, [L669–L669](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#669))
  - *Purpose*: Owns raw mode + the alternate screen. Created *before* any terminal mode change so an early `?` return, or a panic (via the hook installed in `TerminalGuard::enter`), always restores the user's shell.
- **`type DaemonConn`** (`private`, [L727–L727](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#727))
- **`struct ConnState`** (`private`, [L731–L740](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#731))
  - *Purpose*: Connection bookkeeping that keeps the render loop responsive while the daemon is away.
  - *Fields*: `reconnect: Option<std::sync::mpsc::Receiver<Option<DaemonConn>>>`, `next_attempt: Option<std::time::Instant>`, `attempts: u32`, `disconnected: bool`, `pending_since: Option<std::time::Instant>`
- **`const PENDING_SEND_TIMEOUT`** (`private`, [L744–L744](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#744))
  - *Purpose*: A prompt the daemon never acknowledges (dropped, rejected, daemon busy) must not lock the input forever.
- **`struct TuiClient`** (`private`, [L746–L833](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#746))
  - *Fields*: `daemon: DaemonHandle`, `rx: mpsc::UnboundedReceiver<DaemonEvent>`, `snap: SessionSnapshot`, `input: String`, `input_cursor: usize`, `prompt_history: Vec<String>`, `prompt_history_idx: Option<usize>`, `first_global_sync: bool`, `pending_send: bool`, `conn: ConnState`, `branch_target: Option<(i64, usize)>`, `scroll_offset: u16`, `last_max_scroll: u16`, `auto_scroll: bool`, `modal: Modal`, `modal_filter: String`, `modal_filter_active: bool`, `modal_copy_preview_scroll: u16`, `modal_max_scroll: u16`, `modal_body_height: u16`, `should_quit: bool`, `tick: usize`, `local_notice: Option<String>`, `vim_mode: VimMode`

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68"></a>

#### `truncate_ellipsis` — `private` ([L68–L78](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#68))

```rust,ignore
fn truncate_ellipsis(s: &str, max_cols: usize) -> String
```

- **What it does**: Truncate `s` to at most `max_chars` display characters, appending `'…'` when clipped. Truncates `s` to `max_cols` terminal columns, ending in `…` when shortened. Wide (CJK, emoji) characters count as two columns.
- **Calls**: [`truncate_to_width`](../ai_and_preview/index.html#fn-src-markdown-rs-truncate_to_width-944)
- **Called by**: [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-179), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4358), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4635), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4816), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7961), [`[test] truncate_ellipsis_handles_bounds_and_unicode`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-8962)

<a id="fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81"></a>

#### `render_inner_scrollbar` — `private` ([L81–L102](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#81))

```rust,ignore
fn render_inner_scrollbar( frame: &mut ratatui::Frame<'_>, inner_area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar directly along the right edge of `inner_area`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4358), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4635), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-8182)

<a id="fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105"></a>

#### `render_scrollbar` — `private` ([L105–L123](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#105))

```rust,ignore
fn render_scrollbar( frame: &mut ratatui::Frame<'_>, area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar inside a bordered `Block` (`area` includes top/bottom border rows).
- **Calls**: [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4816), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122)

<a id="fn-src-bin-hyprpilot-tui-rs-key_matches-125"></a>

#### `key_matches` — `private` ([L125–L149](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#125))

```rust,ignore
fn key_matches(code: KeyCode, binding: &str) -> bool
```

- **What it does**: Executes `key matches`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-151"></a>

#### `extract_fenced_blocks` — `private` ([L151–L176](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#151))

```rust,ignore
fn extract_fenced_blocks(content: &str) -> Vec<String>
```

- **What it does**: Extracts structured items from `extract fenced blocks`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_shell-179"></a>

#### `render_modal_shell` — `private` ([L179–L202](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#179))

```rust,ignore
fn render_modal_shell( frame: &mut ratatui::Frame<'_>, area: Rect, title: &str, border_color: Color, title_color: Color, ) -> Rect
```

- **What it does**: Clear a modal region, draw its single outer rounded frame, and return the inner rect.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-8182)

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
- **Called by**: [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4358), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-8182)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-323"></a>

#### `extract_copy_sections` — `private` ([L323–L416](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#323))

```rust,ignore
fn extract_copy_sections(markdown: &str) -> Vec<CopySection>
```

- **What it does**: Extracts structured items from `extract copy sections`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2135), [`[test] extracts_clean_copy_sections_without_tui_borders`](#fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-8659)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_artifacts-468"></a>

#### `extract_artifacts` — `private` ([L468–L523](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#468))

```rust,ignore
fn extract_artifacts(messages: &[WireMessage]) -> Vec<TuiArtifact>
```

- **What it does**: Extracts structured items from `extract artifacts`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1175), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2358), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-8673), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-9042)

<a id="fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-525"></a>

#### `has_rich_md_artifact` — `private` ([L525–L534](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#525))

```rust,ignore
fn has_rich_md_artifact(messages: &[WireMessage]) -> bool
```

- **What it does**: Executes `has rich md artifact`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1175), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-8673)

<a id="fn-src-bin-hyprpilot-tui-rs-infer_model_specs-536"></a>

#### `infer_model_specs` — `private` ([L536–L574](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#536))

```rust,ignore
fn infer_model_specs(model: &str, provider_kind: &str) -> (&'static str, &'static str, &'static str)
```

- **What it does**: Executes `infer model specs`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4816), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-8673)

<a id="fn-src-bin-hyprpilot-tui-rs-base64_encode-672"></a>

#### `base64_encode` — `private` ([L672–L684](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#672))

```rust,ignore
fn base64_encode(data: &[u8]) -> String
```

- **What it does**: Standard (RFC 4648) base64, used for OSC 52 clipboard writes.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1505), [`[test] base64_matches_rfc4648_vectors`](#fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-9024)

<a id="fn-src-bin-hyprpilot-tui-rs-restore_terminal-686"></a>

#### `restore_terminal` — `private` ([L686–L694](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#686))

```rust,ignore
fn restore_terminal()
```

- **What it does**: Executes `restore terminal`.
- **Calls**: *none (leaf)*
- **Called by**: [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-697), [`TerminalGuard::drop`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-722)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-697"></a>

#### `TerminalGuard::enter` — `private` ([L697–L718](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#697))

```rust,ignore
fn enter(mouse_and_keys: bool) -> Result<Self>
```

- **What it does**: Executes `enter` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-686)
- **Called by**: [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-8413), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8505)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-722"></a>

#### `TerminalGuard::drop` — `private` ([L722–L724](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#722))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-686)
- **Called by**: *entry point / closure / external*

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-836"></a>

#### `TuiClient::connect` — `private` ([L836–L961](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#836))

```rust,ignore
fn connect() -> Result<Self>
```

- **What it does**: Establishes connection and initializes client state `connect` on `TuiClient`; calls `ProviderProfile::is_configured`, `TuiClient::send_cmd`, `TuiClient::start_update_check`, `connect_or_spawn_daemon`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1102), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-963), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-2161), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-453)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8505)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-963"></a>

#### `TuiClient::start_update_check` — `private` ([L963–L977](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#963))

```rust,ignore
fn start_update_check(&mut self, manual: bool)
```

- **What it does**: Executes `start update check` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-836), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-979"></a>

#### `TuiClient::start_update_install` — `private` ([L979–L997](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#979))

```rust,ignore
fn start_update_install(&mut self, info: hyprpilot::updater::UpdateInfo)
```

- **What it does**: Executes `start update install` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-999"></a>

#### `TuiClient::poll_updater` — `private` ([L999–L1100](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#999))

```rust,ignore
fn poll_updater(&mut self)
```

- **What it does**: Drains queued events and updates state `poll updater` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1175)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1102"></a>

#### `TuiClient::send_cmd` — `private` ([L1102–L1104](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1102))

```rust,ignore
fn send_cmd(&mut self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send cmd` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-836), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1725), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-2929), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3412), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1106"></a>

#### `TuiClient::scroll_chat_up` — `private` ([L1106–L1109](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1106))

```rust,ignore
fn scroll_chat_up(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat up` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1725), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-8871)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1111"></a>

#### `TuiClient::scroll_chat_down` — `private` ([L1111–L1120](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1111))

```rust,ignore
fn scroll_chat_down(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat down` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1725), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476), [`[test] scrolling_down_to_bottom_re_enables_auto_scroll`](#fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-8894)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1124"></a>

#### `TuiClient::poll_connection` — `private` ([L1124–L1173](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1124))

```rust,ignore
fn poll_connection(&mut self)
```

- **What it does**: Drives the background reconnect (never blocks the render loop) and expires a prompt the daemon never acknowledged.
- **Calls**: [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-2161)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1175)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1175"></a>

#### `TuiClient::poll_server` — `private` ([L1175–L1392](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1175))

```rust,ignore
fn poll_server(&mut self)
```

- **What it does**: Drains queued events and updates state `poll server` on `TuiClient`; calls `TuiClient::poll_connection`, `TuiClient::poll_updater`, `TuiClient::refresh_configured_providers`, `extract_artifacts`.
- **Calls**: [`TuiClient::poll_connection`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1124), [`TuiClient::poll_updater`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-999), [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3326), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-468), [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-525)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8505), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-8871), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-8910), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-9227)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1394"></a>

#### `TuiClient::input_char_len` — `private` ([L1394–L1396](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1394))

```rust,ignore
fn input_char_len(&self) -> usize
```

- **What it does**: Executes `input char len` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1406), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1413), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1424), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1441), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1398"></a>

#### `TuiClient::byte_idx_at_char` — `private` ([L1398–L1404](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1398))

```rust,ignore
fn byte_idx_at_char(&self, char_idx: usize) -> usize
```

- **What it does**: Executes `byte idx at char` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1406), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1413), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1424), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1441)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1406"></a>

#### `TuiClient::insert_char_at_cursor` — `private` ([L1406–L1411](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1406))

```rust,ignore
fn insert_char_at_cursor(&mut self, c: char)
```

- **What it does**: Executes `insert char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1394), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1398)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1413"></a>

#### `TuiClient::delete_char_before_cursor` — `private` ([L1413–L1422](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1413))

```rust,ignore
fn delete_char_before_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char before cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1394), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1398)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1424"></a>

#### `TuiClient::delete_char_at_cursor` — `private` ([L1424–L1433](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1424))

```rust,ignore
fn delete_char_at_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1394), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1398)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1435"></a>

#### `TuiClient::clear_input` — `private` ([L1435–L1439](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1435))

```rust,ignore
fn clear_input(&mut self)
```

- **What it does**: Executes `clear input` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1441"></a>

#### `TuiClient::delete_prev_word` — `private` ([L1441–L1459](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1441))

```rust,ignore
fn delete_prev_word(&mut self)
```

- **What it does**: Deletes persisted record for `delete prev word` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1394), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1398)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1461"></a>

#### `TuiClient::filtered_providers` — `private` ([L1461–L1474](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1461))

```rust,ignore
fn filtered_providers(&self) -> Vec<(String, String, String)>
```

- **What it does**: Executes `filtered providers` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1594), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4318), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1476"></a>

#### `TuiClient::filtered_models` — `private` ([L1476–L1487](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1476))

```rust,ignore
fn filtered_models(&self) -> Vec<String>
```

- **What it does**: Executes `filtered models` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1594), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4318), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1489"></a>

#### `TuiClient::filtered_history` — `private` ([L1489–L1503](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1489))

```rust,ignore
fn filtered_history(&self) -> Vec<WireConversation>
```

- **What it does**: Executes `filtered history` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1594), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4318), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1505"></a>

#### `TuiClient::copy_text_to_clipboard` — `private` ([L1505–L1518](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1505))

```rust,ignore
fn copy_text_to_clipboard(&mut self, text: &str, notice: &str)
```

- **What it does**: Executes `copy text to clipboard` on `TuiClient`; calls `base64_encode`.
- **Calls**: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-672)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1594), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1725), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520"></a>

#### `TuiClient::trigger_mouse_action` — `private` ([L1520–L1592](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1520))

```rust,ignore
fn trigger_mouse_action(&mut self, action: MouseAction)
```

- **What it does**: Executes `trigger mouse action` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_api_keys_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3379), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3396), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3345), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1102), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2358), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3412), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2135), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-963)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1725), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1594"></a>

#### `TuiClient::handle_modal_mouse` — `private` ([L1594–L1723](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1594))

```rust,ignore
fn handle_modal_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle modal mouse` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::copy_text_to_clipboard`, `TuiClient::filtered_providers`, `TuiClient::filtered_models`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1505), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1461), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1476), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1489)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1725)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1725"></a>

#### `TuiClient::handle_mouse` — `private` ([L1725–L2133](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1725))

```rust,ignore
fn handle_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle mouse` on `TuiClient`; calls `TuiClient::handle_modal_mouse`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_preview_full_modal`, `TuiClient::trigger_mouse_action`.
- **Calls**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1594), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1505), [`TuiClient::open_preview_full_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-3457), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1102), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1106), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1111), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7919)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8505)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2135"></a>

#### `TuiClient::open_copy_modal` — `private` ([L2135–L2160](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2135))

```rust,ignore
fn open_copy_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open copy modal` on `TuiClient`; calls `extract_copy_sections`.
- **Calls**: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-323)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162"></a>

#### `TuiClient::handle_key` — `private` ([L2162–L2356](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2162))

```rust,ignore
fn handle_key(&mut self, code: KeyCode, mods: KeyModifiers)
```

- **What it does**: Dispatches and processes `handle key` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::delete_prev_word`, `TuiClient::scroll_chat_down`, `TuiClient::clear_input`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1441), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1111), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1435), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1106), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1394), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1406), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1505), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3379), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3396), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3345), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3412), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3423), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2358), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-2929), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1102), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2135), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2731), [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2834), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7919)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8505), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-8910), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8973), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-9227)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2358"></a>

#### `TuiClient::toggle_artifact_preview` — `private` ([L2358–L2374](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2358))

```rust,ignore
fn toggle_artifact_preview(&mut self)
```

- **What it does**: Toggles state for `toggle artifact preview` on `TuiClient`; calls `extract_artifacts`.
- **Calls**: [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-468)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376"></a>

#### `TuiClient::handle_insert_key` — `private` ([L2376–L2474](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2376))

```rust,ignore
fn handle_insert_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle insert key` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_history_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3379), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3396), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3412), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1102), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1435), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1394), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1424), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1413), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1106), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1111), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1406)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8973)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476"></a>

#### `TuiClient::handle_normal_key` — `private` ([L2476–L2729](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2476))

```rust,ignore
fn handle_normal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle normal key` on `TuiClient`; calls `TuiClient::trigger_mouse_action`, `TuiClient::toggle_artifact_preview`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_copy_modal`.
- **Calls**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2358), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1505), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2135), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1102), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-2929), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1111), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1106), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2817), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3396), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3379), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3412), [`key_matches`](#fn-src-bin-hyprpilot-tui-rs-key_matches-125)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2731"></a>

#### `TuiClient::handle_search_key` — `private` ([L2731–L2756](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2731))

```rust,ignore
fn handle_search_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle search key` on `TuiClient`; calls `TuiClient::jump_to_match_idx`, `TuiClient::update_search_matches`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2801), [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2758)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2758"></a>

#### `TuiClient::update_search_matches` — `private` ([L2758–L2799](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2758))

```rust,ignore
fn update_search_matches(&mut self)
```

- **What it does**: Executes `update search matches` on `TuiClient`; calls `render_styled_message`.
- **Calls**: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7961)
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2731)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2801"></a>

#### `TuiClient::jump_to_match_idx` — `private` ([L2801–L2815](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2801))

```rust,ignore
fn jump_to_match_idx(&mut self, idx: usize)
```

- **What it does**: Executes `jump to match idx` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-2731), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2817)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-2817"></a>

#### `TuiClient::jump_search_match` — `private` ([L2817–L2832](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2817))

```rust,ignore
fn jump_search_match(&mut self, forward: bool)
```

- **What it does**: Executes `jump search match` on `TuiClient`; calls `TuiClient::jump_to_match_idx`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-2801)
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2834"></a>

#### `TuiClient::handle_command_key` — `private` ([L2834–L2852](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2834))

```rust,ignore
fn handle_command_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle command key` on `TuiClient`; calls `TuiClient::execute_vim_command`.
- **Calls**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2856"></a>

#### `TuiClient::start_branch_edit` — `private` ([L2856–L2927](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2856))

```rust,ignore
fn start_branch_edit(&mut self, arg: &str)
```

- **What it does**: `:edit [N]`: loads your Nth prompt of this chat (1-based, default the last) into the input; Enter then resends it as a new branch, keeping the original chat intact.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-2929"></a>

#### `TuiClient::regenerate_last` — `private` ([L2929–L2949](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2929))

```rust,ignore
fn regenerate_last(&mut self)
```

- **What it does**: Executes `regenerate last` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1102)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951"></a>

#### `TuiClient::execute_vim_command` — `private` ([L2951–L3324](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2951))

```rust,ignore
fn execute_vim_command(&mut self, raw: &str)
```

- **What it does**: Executes `execute vim command` on `TuiClient`; calls `TuiClient::send_cmd`, `TuiClient::regenerate_last`, `TuiClient::open_api_keys_modal`, `TuiClient::start_update_check`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1102), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-2929), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3345), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-963), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2358), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2856), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3396), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3379), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3412), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2135), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3423), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3437), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-327), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-331)
- **Called by**: [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-2834), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8973)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3326"></a>

#### `TuiClient::refresh_configured_providers` — `private` ([L3326–L3336](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3326))

```rust,ignore
fn refresh_configured_providers(&mut self)
```

- **What it does**: Rebuilds/refreshes `refresh configured providers` on `TuiClient`; calls `ProviderProfile::is_configured`, `AppConfig::load`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-453)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1175), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3379), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3338"></a>

#### `TuiClient::is_provider_configured` — `private` ([L3338–L3343](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3338))

```rust,ignore
fn is_provider_configured(&self, id: &str) -> bool
```

- **What it does**: Executes `is provider configured` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4816), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3345"></a>

#### `TuiClient::open_api_keys_modal` — `private` ([L3345–L3377](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3345))

```rust,ignore
fn open_api_keys_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open api keys modal` on `TuiClient`; calls `AuthMode::requires_token`, `ProviderProfile::masked_token`, `AppConfig::load`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`ProviderProfile::masked_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-masked_token-71), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-453)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3379"></a>

#### `TuiClient::open_provider_modal` — `private` ([L3379–L3394](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3379))

```rust,ignore
fn open_provider_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open provider modal` on `TuiClient`; calls `TuiClient::refresh_configured_providers`.
- **Calls**: [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3326)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3396"></a>

#### `TuiClient::open_model_modal` — `private` ([L3396–L3410](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3396))

```rust,ignore
fn open_model_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open model modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3412"></a>

#### `TuiClient::open_history_modal` — `private` ([L3412–L3421](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3412))

```rust,ignore
fn open_history_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open history modal` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1102)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1520), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2476), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3423"></a>

#### `TuiClient::open_markdown_picker` — `private` ([L3423–L3435](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3423))

```rust,ignore
fn open_markdown_picker(&mut self)
```

- **What it does**: Opens modal/resource for `open markdown picker` on `TuiClient`; calls `discover_previewable_files`.
- **Calls**: [`discover_previewable_files`](#fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-8300)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3437"></a>

#### `TuiClient::open_markdown_viewer` — `private` ([L3437–L3455](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3437))

```rust,ignore
fn open_markdown_viewer(&mut self, path_str: &str)
```

- **What it does**: Opens modal/resource for `open markdown viewer` on `TuiClient`; calls `expand_user_path`, `load_preview_lines_for_tui`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`load_preview_lines_for_tui`](#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-8323)
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-3457"></a>

#### `TuiClient::open_preview_full_modal` — `private` ([L3457–L3482](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3457))

```rust,ignore
fn open_preview_full_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open preview full modal` on `TuiClient`; calls `render_markdown_lines`, `html_to_readable_markdown`.
- **Calls**: [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-213)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1725)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484"></a>

#### `TuiClient::handle_modal_key` — `private` ([L3484–L4316](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3484))

```rust,ignore
fn handle_modal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle modal key` on `TuiClient`; calls `TuiClient::open_model_modal`, `TuiClient::open_provider_modal`, `TuiClient::send_cmd`, `TuiClient::copy_text_to_clipboard`.
- **Calls**: [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3396), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3379), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1102), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1505), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3437), [`ProviderProfile::masked_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-masked_token-71), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-504), [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3326), [`TuiClient::start_update_install`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-979), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-963), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-2856), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4318), [`TuiClient::modal_state_mut`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-4338), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3345), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1489), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1461), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1476), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-453), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-331)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1594), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-4318"></a>

#### `TuiClient::modal_len` — `private` ([L4318–L4336](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4318))

```rust,ignore
fn modal_len(&self) -> usize
```

- **What it does**: Executes `modal len` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1461), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1476), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1489)
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-4338"></a>

#### `TuiClient::modal_state_mut` — `private` ([L4338–L4356](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4338))

```rust,ignore
fn modal_state_mut(&mut self) -> Option<&mut ListState>
```

- **What it does**: Executes `modal state mut` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-3484)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4358"></a>

#### `TuiClient::render_history_sidebar` — `private` ([L4358–L4633](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4358))

```rust,ignore
fn render_history_sidebar(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render history sidebar` on `TuiClient`; calls `truncate_ellipsis`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-237)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4635"></a>

#### `TuiClient::render_preview_panel` — `private` ([L4635–L4814](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4635))

```rust,ignore
fn render_preview_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render preview panel` on `TuiClient`; calls `truncate_ellipsis`, `render_markdown_lines`, `html_to_readable_markdown`, `prewrap_lines`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-213), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7881), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4816), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4816"></a>

#### `TuiClient::render_inspector_panel` — `private` ([L4816–L5120](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4816))

```rust,ignore
fn render_inspector_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render inspector panel` on `TuiClient`; calls `TuiClient::is_provider_configured`, `TuiClient::render_preview_panel`, `infer_model_specs`, `truncate_ellipsis`.
- **Calls**: [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3338), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4635), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-536), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122"></a>

#### `TuiClient::render` — `private` ([L5122–L6044](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5122))

```rust,ignore
fn render(&mut self, frame: &mut ratatui::Frame<'_>)
```

- **What it does**: Renders `render` on `TuiClient`; calls `TuiClient::render_preview_panel`, `TuiClient::render_history_sidebar`, `TuiClient::render_inspector_panel`, `TuiClient::is_provider_configured`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4635), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-4358), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-4816), [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3338), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-7811), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7961), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-468), [`extract_fenced_blocks`](#fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-151), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-7783), [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-7750), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-105)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8505), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-9042), [`[test] all_modals_and_history_sidebar_render_with_valid_hitboxes`](#fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-9105), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-9227)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046"></a>

#### `TuiClient::render_active_modal` — `private` ([L6046–L7746](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6046))

```rust,ignore
fn render_active_modal(&mut self, frame: &mut ratatui::Frame<'_>, active_modal: &mut Modal)
```

- **What it does**: Renders `render active modal` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::is_provider_configured`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1461), [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3338), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1476), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1489), [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-8229), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-179), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-331), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7881), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-237), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-8182), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-536), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-327), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7892)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_range-7750"></a>

#### `highlight_line_range` — `private` ([L7750–L7781](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7750))

```rust,ignore
fn highlight_line_range(line: &mut Line<'static>, lo: usize, hi: usize, bg: Color)
```

- **What it does**: Executes `highlight line range`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-7783)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-7783"></a>

#### `highlight_line_substring` — `private` ([L7783–L7809](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7783))

```rust,ignore
fn highlight_line_substring(line: &mut Line<'static>, query: &str, bg: Color)
```

- **What it does**: Executes `highlight line substring`; calls `highlight_line_range`.
- **Calls**: [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-7750)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122)

<a id="fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-7811"></a>

#### `wrap_styled_line_preserving_prefix` — `private` ([L7811–L7877](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7811))

```rust,ignore
fn wrap_styled_line_preserving_prefix( line: Line<'static>, prefix_spans_count: usize, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Executes `wrap styled line preserving prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7881), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7961), [`[test] long_prompt_wraps_vertically_without_overflowing`](#fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-8730)

<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7881"></a>

#### `prewrap_lines` — `private` ([L7881–L7889](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7881))

```rust,ignore
fn prewrap_lines(lines: Vec<Line<'static>>, width: usize) -> Vec<Line<'static>>
```

- **What it does**: Wraps every line to `width` columns up front so `lines.len()` equals the rendered row count (scroll limits computed from it then match what a wrapping `Paragraph` displays).
- **Calls**: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-7811)
- **Called by**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-4635), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7892), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-8413), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-9033)

<a id="fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7892"></a>

#### `wrapped_row_count` — `private` ([L7892–L7901](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7892))

```rust,ignore
fn wrapped_row_count(text: &str, width: usize) -> usize
```

- **What it does**: Rows `text` occupies when word-wrapped to `width` columns.
- **Calls**: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7881)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-9033)

<a id="fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-7903"></a>

#### `strip_transcript_row_prefix` — `private` ([L7903–L7917](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7903))

```rust,ignore
fn strip_transcript_row_prefix(row: &str) -> &str
```

- **What it does**: Executes `strip transcript row prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7919)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7919"></a>

#### `extract_pane_selection` — `private` ([L7919–L7959](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7919))

```rust,ignore
fn extract_pane_selection( rows: &[String], anchor: (usize, usize), cursor: (usize, usize), ) -> String
```

- **What it does**: Extracts structured items from `extract pane selection`; calls `strip_transcript_row_prefix`.
- **Calls**: [`strip_transcript_row_prefix`](#fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-7903)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1725), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`[test] pane_selection_strips_borders_and_clamps_to_chat`](#fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-8716)

<a id="fn-src-bin-hyprpilot-tui-rs-render_styled_message-7961"></a>

#### `render_styled_message` — `private` ([L7961–L8180](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7961))

```rust,ignore
fn render_styled_message( out: &mut Vec<Line<'static>>, role: &str, content: &str, model_name: &str, is_streaming: bool, max_width: usize, stats: Option<&ResponseStats>, )
```

- **What it does**: Renders `render styled message`; calls `ResponseStats::format_compact`, `truncate_ellipsis`, `wrap_styled_line_preserving_prefix`, `render_markdown_lines_cached`.
- **Calls**: [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-7811), [`render_markdown_lines_cached`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached-16)
- **Called by**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-2758), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122), [`[test] markdown_and_code_render_without_panicking`](#fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-8644), [`[test] wrap_preserves_border_prefix_and_styles`](#fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-8693)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_list-8182"></a>

#### `render_modal_list` — `private` ([L8182–L8227](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8182))

```rust,ignore
fn render_modal_list( frame: &mut ratatui::Frame<'_>, title: &str, items: Vec<ListItem<'_>>, state: &mut ListState, chips: &[(&str, &str)], ) -> Rect
```

- **What it does**: Renders `render modal list`; calls `centered_rect`, `render_modal_shell`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-8229), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-179), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-81), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-237)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046)

<a id="fn-src-bin-hyprpilot-tui-rs-centered_rect-8229"></a>

#### `centered_rect` — `private` ([L8229–L8246](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8229))

```rust,ignore
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect
```

- **What it does**: Executes `centered rect`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6046), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-8182)

<a id="fn-src-bin-hyprpilot-tui-rs-run_oneshot-8248"></a>

#### `run_oneshot` — `private` ([L8248–L8298](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8248))

```rust,ignore
fn run_oneshot(prompt: String) -> Result<()>
```

- **What it does**: Executes `run oneshot`; calls `AppConfig::active_provider`, `HistoryDb::create_conversation`, `HistoryDb::add_message`, `AppConfig::effective_system_prompt`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-512), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-134), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-200), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-519), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-494), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-359), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-117)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8505)

<a id="fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-8300"></a>

#### `discover_previewable_files` — `private` ([L8300–L8321](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8300))

```rust,ignore
fn discover_previewable_files() -> Vec<String>
```

- **What it does**: Executes `discover previewable files`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3423)

<a id="fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-8323"></a>

#### `load_preview_lines_for_tui` — `private` ([L8323–L8344](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8323))

```rust,ignore
fn load_preview_lines_for_tui(path: &std::path::Path, width: usize) -> Result<Vec<Line<'static>>>
```

- **What it does**: Loads persisted data for `load preview lines for tui`; calls `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`, `extract_pdf_text`.
- **Calls**: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-213), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-165), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47)
- **Called by**: [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3437)

<a id="fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-8346"></a>

#### `read_stdin_or_path_markdown` — `private` ([L8346–L8371](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8346))

```rust,ignore
fn read_stdin_or_path_markdown(target: &str) -> Result<String>
```

- **What it does**: Executes `read stdin or path markdown`; calls `expand_user_path`, `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-213), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-165)
- **Called by**: [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-8373), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-8413)

<a id="fn-src-bin-hyprpilot-tui-rs-render_file_stdout-8373"></a>

#### `render_file_stdout` — `private` ([L8373–L8381](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8373))

```rust,ignore
fn render_file_stdout(target: &str) -> Result<()>
```

- **What it does**: Renders `render file stdout`; calls `read_stdin_or_path_markdown`, `render_markdown_ansi`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-8346), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-115)
- **Called by**: [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-8383), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8505)

<a id="fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-8383"></a>

#### `preview_file_terminal` — `private` ([L8383–L8411](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8383))

```rust,ignore
fn preview_file_terminal(target: &str) -> Result<()>
```

- **What it does**: Executes `preview file terminal`; calls `expand_user_path`, `detect_preview_kind`, `inspect_pdf`, `state_dir`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-50), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-303), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-86), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-8373)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8505)

<a id="fn-src-bin-hyprpilot-tui-rs-run_file_viewer-8413"></a>

#### `run_file_viewer` — `private` ([L8413–L8467](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8413))

```rust,ignore
fn run_file_viewer(target: &str) -> Result<()>
```

- **What it does**: Executes `run file viewer`; calls `read_stdin_or_path_markdown`, `TerminalGuard::enter`, `prewrap_lines`, `render_markdown_lines`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-8346), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-697), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7881), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-47)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8505)

<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-8474"></a>

#### `oneshot_prompt_from_args` — `private` ([L8474–L8503](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8474))

```rust,ignore
fn oneshot_prompt_from_args(args: &[String]) -> std::result::Result<String, String>
```

- **What it does**: Validates CLI arguments that fall through to one-shot prompt mode and returns the prompt. Without this, a mistyped flag (`--verison`) or a missing file (`notes.md`) would be sent to the AI provider as a prompt and saved to history. Anything starting with `-` is rejected unless the user separates the prompt with `--`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-8505), [`[test] oneshot_args_reject_unknown_flags_and_missing_files`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-8600), [`[test] oneshot_args_accept_plain_prompts_and_double_dash`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-8609)

<a id="fn-src-bin-hyprpilot-tui-rs-main-8505"></a>

#### `main` — `private` ([L8505–L8589](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8505))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `TuiClient::poll_server`, `TuiClient::render`, `TuiClient::handle_key`, `TuiClient::handle_mouse`.
- **Calls**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1175), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1725), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-667), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-321), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-8373), [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-8383), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-8413), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-8474), [`run_oneshot`](#fn-src-bin-hyprpilot-tui-rs-run_oneshot-8248), [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-836), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-697)
- **Called by**: *entry point / closure / external*

### Unit / Integration Tests

<a id="fn-src-bin-hyprpilot-tui-rs-argv-8595"></a>
- **`argv`** ([L8595–L8597](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8595)) — Automated test verifying: argv. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-8600"></a>
- **`oneshot_args_reject_unknown_flags_and_missing_files`** ([L8600–L8606](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8600)) — Automated test verifying: oneshot args reject unknown flags and missing files. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-8474)
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-8609"></a>
- **`oneshot_args_accept_plain_prompts_and_double_dash`** ([L8609–L8626](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8609)) — Automated test verifying: oneshot args accept plain prompts and double dash. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-8474)
<a id="fn-src-bin-hyprpilot-tui-rs-word_delete_removes_last_word_cleanly-8629"></a>
- **`word_delete_removes_last_word_cleanly`** ([L8629–L8641](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8629)) — Automated test verifying: word delete removes last word cleanly. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-8644"></a>
- **`markdown_and_code_render_without_panicking`** ([L8644–L8656](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8644)) — Automated test verifying: markdown and code render without panicking. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7961)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-8659"></a>
- **`extracts_clean_copy_sections_without_tui_borders`** ([L8659–L8670](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8659)) — Automated test verifying: extracts clean copy sections without tui borders. Exercises: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-323)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-8673"></a>
- **`extracts_markdown_artifacts_and_infers_model_specs`** ([L8673–L8690](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8673)) — Automated test verifying: extracts markdown artifacts and infers model specs. Exercises: [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-525), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-468), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-536)
<a id="fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-8693"></a>
- **`wrap_preserves_border_prefix_and_styles`** ([L8693–L8713](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8693)) — Automated test verifying: wrap preserves border prefix and styles. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-7961)
<a id="fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-8716"></a>
- **`pane_selection_strips_borders_and_clamps_to_chat`** ([L8716–L8727](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8716)) — Automated test verifying: pane selection strips borders and clamps to chat. Exercises: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-7919)
<a id="fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-8730"></a>
- **`long_prompt_wraps_vertically_without_overflowing`** ([L8730–L8744](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8730)) — Automated test verifying: long prompt wraps vertically without overflowing. Exercises: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-7811)
<a id="fn-src-bin-hyprpilot-tui-rs-make_test_client-8746"></a>
- **`make_test_client`** ([L8746–L8868](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8746)) — Automated test verifying: make test client. Exercises: [`DaemonHandle::from_sender`](../daemon/index.html#fn-src-daemon-rs-daemonhandle-from_sender-2128)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-8871"></a>
- **`scrolling_up_during_stream_keeps_scroll_position`** ([L8871–L8891](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8871)) — Automated test verifying: scrolling up during stream keeps scroll position. Exercises: [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1106), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1175)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-8894"></a>
- **`scrolling_down_to_bottom_re_enables_auto_scroll`** ([L8894–L8907](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8894)) — Automated test verifying: scrolling down to bottom re enables auto scroll. Exercises: [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1111)
<a id="fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-8910"></a>
- **`client_mirrors_idle_stream_and_allows_switching_chats`** ([L8910–L8959](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8910)) — Automated test verifying: client mirrors idle stream and allows switching chats. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1175), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162)
<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-8962"></a>
- **`truncate_ellipsis_handles_bounds_and_unicode`** ([L8962–L8970](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8962)) — Automated test verifying: truncate ellipsis handles bounds and unicode. Exercises: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-68)
<a id="fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-8973"></a>
- **`edit_command_branches_from_the_chosen_prompt`** ([L8973–L9021](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#8973)) — Automated test verifying: edit command branches from the chosen prompt. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-2951), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2376)
<a id="fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-9024"></a>
- **`base64_matches_rfc4648_vectors`** ([L9024–L9030](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9024)) — Automated test verifying: base64 matches rfc4648 vectors. Exercises: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-672)
<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-9033"></a>
- **`prewrap_counts_wrapped_rows_for_scroll_limits`** ([L9033–L9039](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9033)) — Automated test verifying: prewrap counts wrapped rows for scroll limits. Exercises: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-7881), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-7892)
<a id="fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-9042"></a>
- **`render_narrow_and_wide_panes_keep_hitboxes_within_bounds`** ([L9042–L9102](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9042)) — Automated test verifying: render narrow and wide panes keep hitboxes within bounds. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-468)
<a id="fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-9105"></a>
- **`all_modals_and_history_sidebar_render_with_valid_hitboxes`** ([L9105–L9224](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9105)) — Automated test verifying: all modals and history sidebar render with valid hitboxes. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122)
<a id="fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-9227"></a>
- **`tui_config_search_cursor_and_fenced_copy_work_accurately`** ([L9227–L9317](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9227)) — Automated test verifying: tui config search cursor and fenced copy work accurately. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1175), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5122), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2162)

# Code Reference: Ratatui TUI & CLI Tools

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/bin/hyprpilot-tui.rs`](#file-src-bin-hyprpilot-tui-rs) ([src](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 11200 | 44 | 93 | 23 |

<a id="file-src-bin-hyprpilot-tui-rs"></a>

## File: `src/bin/hyprpilot-tui.rs` (11200 lines) — [View Full Source](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)

### Data Structures, Enums & Constants

- **`const BG_CANVAS`** (`pub`, [L29–L29](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#29))
- **`const BG_SURFACE`** (`pub`, [L30–L30](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#30))
- **`const BG_SURFACE_SUBTLE`** (`pub`, [L31–L31](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#31))
- **`const BG_MODAL`** (`pub`, [L32–L32](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#32))
- **`const BORDER_IDLE`** (`pub`, [L34–L34](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#34))
- **`const BORDER_ACTIVE`** (`pub`, [L35–L35](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#35))
- **`const BORDER_WARN`** (`pub`, [L36–L36](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#36))
- **`const RULE_SUBTLE`** (`pub`, [L37–L37](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#37))
- **`const ACCENT_BRAND`** (`pub`, [L40–L40](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#40))
- **`const ACCENT_BRAND_BG`** (`pub`, [L41–L41](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#41))
- **`const ACCENT_PRIMARY`** (`pub`, [L42–L42](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#42))
- **`const ACCENT_SECONDARY`** (`pub`, [L43–L43](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#43))
- **`const ACCENT_WARM`** (`pub`, [L44–L44](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#44))
- **`const ACCENT_OK`** (`pub`, [L45–L45](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#45))
- **`const ACCENT_ERR`** (`pub`, [L46–L46](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#46))
- **`const TEXT_PRIMARY`** (`pub`, [L49–L49](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#49))
- **`const TEXT_SECONDARY`** (`pub`, [L50–L50](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#50))
- **`const TEXT_MUTED`** (`pub`, [L51–L51](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#51))
- **`const BG_SELECT`** (`pub`, [L53–L53](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#53))
- **`const BG_COPY_PILL`** (`pub`, [L54–L54](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#54))
- **`const BG_BADGE_INFO`** (`pub`, [L55–L55](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#55))
- **`const BG_BADGE_LIVE`** (`pub`, [L56–L56](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#56))
- **`const BG_MODE_INSERT`** (`pub`, [L57–L57](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#57))
- **`const BG_MODE_NORMAL`** (`pub`, [L58–L58](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#58))
- **`const BG_CHIP_KEY`** (`pub`, [L59–L59](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#59))
- **`const BG_CHIP_LABEL`** (`pub`, [L60–L60](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#60))
- **`const BG_HEADER`** (`pub`, [L61–L61](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#61))
- **`const SCROLL_TRACK`** (`pub`, [L63–L63](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#63))
- **`const SCROLL_THUMB`** (`pub`, [L64–L64](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#64))
- **`struct SessionSnapshot`** (`private`, [L297–L345](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#297))
  - *Fields*: `provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `web_search_enabled: bool`, `auto_failover: bool`, `failover_provider_order: Vec<String>`, `workspace_context: bool`, `adaptive_profile: bool`, `user_profile_summary: String`, `user_profile_notes: String`, `use_os_keyring: bool`, `mcp_servers_count: usize`, `mcp_tools_count: usize`, `preview_side: String`, `pane_ratios: [u16; 3]`, `keybinds: TuiKeybinds`, `auto_preview_md: bool`, `zen_mode: bool`, `start_mode: String`
- **`struct CopySection`** (`private`, [L352–L356](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#352))
  - *Fields*: `label: String`, `kind: &'static str`, `content: String`
- **`enum VimMode`** (`private`, [L467–L472](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#467))
  - *Variants*: `Insert`, `Normal`, `Search`, `Command`
- **`enum MouseAction`** (`private`, [L475–L493](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#475))
  - *Variants*: `ToggleMode`, `OpenProvider`, `OpenModel`, `OpenApiKeys`, `ToggleWeb`, `ToggleAgent`, `ToggleFailover`, `TogglePreview`, `SwapSide`, `OpenHistory`, `OpenCopy`, `OpenHelp`, `EnterInsert`, `EnterSearch`, `EnterCommand`, `StopStream`, `CheckOrInstallUpdate`
- **`enum ResizeDivider`** (`private`, [L496–L500](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#496))
  - *Variants*: `LeftCenter`, `CenterRight`, `PreviewSplit`
- **`enum FocusPane`** (`private`, [L503–L507](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#503))
  - *Variants*: `Chat`, `History`, `Inspector`
- **`struct TuiArtifact`** (`private`, [L510–L514](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#510))
  - *Fields*: `title: String`, `kind: String, // "markdown", "html", "svg", "code"`, `content: String`
- **`enum TuiUpdateEvent`** (`private`, [L628–L632](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#628))
  - *Variants*: `CheckFinished`, `InstallProgress`, `InstallFinished`
- **`enum UpdateModalState`** (`private`, [L634–L651](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#634))
  - *Variants*: `Checking`, `UpToDate`, `Available`, `Installing`, `Installed`, `Error`
- **`enum Modal`** (`private`, [L653–L723](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#653))
  - *Variants*: `None`, `Provider`, `Model`, `History`, `Help`, `MarkdownPicker`, `MarkdownViewer`, `PreviewFull`, `ModelSpecs`, `CopyPicker`, `CopyLines`, `EditPicker`, `Update`, `ApiKeys`, `AgentPrompt`, `HoloGraph`
- **`struct TerminalGuard`** (`private`, [L728–L728](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#728))
  - *Purpose*: Owns raw mode + the alternate screen. Created *before* any terminal mode change so an early `?` return, or a panic (via the hook installed in `TerminalGuard::enter`), always restores the user's shell.
- **`type DaemonConn`** (`private`, [L799–L799](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#799))
- **`struct ConnState`** (`private`, [L803–L812](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#803))
  - *Purpose*: Connection bookkeeping that keeps the render loop responsive while the daemon is away.
  - *Fields*: `reconnect: Option<std::sync::mpsc::Receiver<Option<DaemonConn>>>`, `next_attempt: Option<std::time::Instant>`, `attempts: u32`, `disconnected: bool`, `pending_since: Option<std::time::Instant>`
- **`const PENDING_SEND_TIMEOUT`** (`private`, [L816–L816](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#816))
  - *Purpose*: A prompt the daemon never acknowledges (dropped, rejected, daemon busy) must not lock the input forever.
- **`struct TuiClient`** (`private`, [L818–L914](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#818))
  - *Fields*: `daemon: DaemonHandle`, `rx: mpsc::UnboundedReceiver<DaemonEvent>`, `snap: SessionSnapshot`, `compact_tool_outputs: bool`, `input: String`, `input_cursor: usize`, `prompt_history: Vec<String>`, `prompt_history_idx: Option<usize>`, `first_global_sync: bool`, `pending_send: bool`, `conn: ConnState`, `branch_target: Option<(i64, usize)>`, `scroll_offset: u16`, `last_max_scroll: u16`, `auto_scroll: bool`, `modal: Modal`, `modal_filter: String`, `modal_filter_active: bool`, `history_search_results: Option<Vec<WireConversation>>`, `history_search_has_more: bool`, `modal_copy_preview_scroll: u16`, `modal_max_scroll: u16`, `modal_body_height: u16`, `should_quit: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70"></a>

#### `truncate_ellipsis` — `private` ([L70–L80](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#70))

```rust,ignore
fn truncate_ellipsis(s: &str, max_cols: usize) -> String
```

- **What it does**: Truncate `s` to at most `max_chars` display characters, appending `'…'` when clipped. Truncates `s` to `max_cols` terminal columns, ending in `…` when shortened. Wide (CJK, emoji) characters count as two columns.
- **Calls**: [`truncate_to_width`](../ai_and_preview/index.html#fn-src-markdown-rs-truncate_to_width-1210)
- **Called by**: [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-189), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-5382), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5665), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5850), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`render_styled_message_with_anim`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9607), [`[test] truncate_ellipsis_handles_bounds_and_unicode`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-10725)

<a id="fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83"></a>

#### `render_inner_scrollbar` — `private` ([L83–L104](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#83))

```rust,ignore
fn render_inner_scrollbar( frame: &mut ratatui::Frame<'_>, inner_area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar directly along the right edge of `inner_area`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-107), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-5382), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5665), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-9870)

<a id="fn-src-bin-hyprpilot-tui-rs-render_scrollbar-107"></a>

#### `render_scrollbar` — `private` ([L107–L132](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#107))

```rust,ignore
fn render_scrollbar( frame: &mut ratatui::Frame<'_>, area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar inside a bordered `Block` (`area` includes top/bottom border rows).
- **Calls**: [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5850), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156)

<a id="fn-src-bin-hyprpilot-tui-rs-key_matches-134"></a>

#### `key_matches` — `private` ([L134–L158](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#134))

```rust,ignore
fn key_matches(code: KeyCode, binding: &str) -> bool
```

- **What it does**: Executes `key matches`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-160"></a>

#### `extract_fenced_blocks` — `private` ([L160–L186](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#160))

```rust,ignore
fn extract_fenced_blocks(content: &str) -> Vec<String>
```

- **What it does**: Extracts structured items from `extract fenced blocks`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_shell-189"></a>

#### `render_modal_shell` — `private` ([L189–L212](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#189))

```rust,ignore
fn render_modal_shell( frame: &mut ratatui::Frame<'_>, area: Rect, title: &str, border_color: Color, title_color: Color, ) -> Rect
```

- **What it does**: Clear a modal region, draw its single outer rounded frame, and return the inner rect.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-9870)

<a id="fn-src-bin-hyprpilot-tui-rs-build_keycap_spans-215"></a>

#### `build_keycap_spans` — `private` ([L215–L244](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#215))

```rust,ignore
fn build_keycap_spans(defs: &[(&str, &str)], max_width: u16) -> Vec<Span<'static>>
```

- **What it does**: Build width-aware two-tone keycap spans (` key ` + `:label `) that never clip mid-chip.
- **Calls**: *none (leaf)*
- **Called by**: [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-247)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_footer-247"></a>

#### `render_modal_footer` — `private` ([L247–L262](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#247))

```rust,ignore
fn render_modal_footer( frame: &mut ratatui::Frame<'_>, rule_area: Rect, bar_area: Rect, chips: &[(&str, &str)], )
```

- **What it does**: Render a 1-row hairline rule and 1-row keycap bar inside a modal's bottom 2 rows.
- **Calls**: [`build_keycap_spans`](#fn-src-bin-hyprpilot-tui-rs-build_keycap_spans-215)
- **Called by**: [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-5382), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-9870)

<a id="fn-src-bin-hyprpilot-tui-rs-default_true_tui-292"></a>

#### `default_true_tui` — `private` ([L292–L294](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#292))

```rust,ignore
fn default_true_tui() -> bool
```

- **What it does**: Executes `default true tui`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-358"></a>

#### `extract_copy_sections` — `private` ([L358–L464](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#358))

```rust,ignore
fn extract_copy_sections(markdown: &str) -> Vec<CopySection>
```

- **What it does**: Extracts structured items from `extract copy sections`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2448), [`[test] extracts_clean_copy_sections_without_tui_borders`](#fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-10404)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_artifacts-516"></a>

#### `extract_artifacts` — `private` ([L516–L572](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#516))

```rust,ignore
fn extract_artifacts(messages: &[WireMessage]) -> Vec<TuiArtifact>
```

- **What it does**: Extracts structured items from `extract artifacts`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2683), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-10418), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-10819)

<a id="fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-574"></a>

#### `has_rich_md_artifact` — `private` ([L574–L583](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#574))

```rust,ignore
fn has_rich_md_artifact(messages: &[WireMessage]) -> bool
```

- **What it does**: Executes `has rich md artifact`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-10418)

<a id="fn-src-bin-hyprpilot-tui-rs-infer_model_specs-585"></a>

#### `infer_model_specs` — `private` ([L585–L626](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#585))

```rust,ignore
fn infer_model_specs( model: &str, provider_kind: &str, ) -> (&'static str, &'static str, &'static str)
```

- **What it does**: Executes `infer model specs`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5850), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-10418)

<a id="fn-src-bin-hyprpilot-tui-rs-base64_encode-731"></a>

#### `base64_encode` — `private` ([L731–L755](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#731))

```rust,ignore
fn base64_encode(data: &[u8]) -> String
```

- **What it does**: Standard (RFC 4648) base64, used for OSC 52 clipboard writes.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1796), [`[test] base64_matches_rfc4648_vectors`](#fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-10801)

<a id="fn-src-bin-hyprpilot-tui-rs-restore_terminal-757"></a>

#### `restore_terminal` — `private` ([L757–L766](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#757))

```rust,ignore
fn restore_terminal()
```

- **What it does**: Executes `restore terminal`.
- **Calls**: *none (leaf)*
- **Called by**: [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-769), [`TerminalGuard::drop`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-794)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-769"></a>

#### `TerminalGuard::enter` — `private` ([L769–L790](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#769))

```rust,ignore
fn enter(mouse_and_keys: bool) -> Result<Self>
```

- **What it does**: Executes `enter` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-757)
- **Called by**: [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-10123), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-794"></a>

#### `TerminalGuard::drop` — `private` ([L794–L796](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#794))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-757)
- **Called by**: *entry point / closure / external*

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-917"></a>

#### `TuiClient::connect` — `private` ([L917–L1059](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#917))

```rust,ignore
fn connect() -> Result<Self>
```

- **What it does**: Establishes connection and initializes client state `connect` on `TuiClient`; calls `ProviderProfile::is_configured`, `TuiClient::send_cmd`, `TuiClient::start_update_check`, `connect_or_spawn_daemon`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1261), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1061), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-4035), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-531)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1061"></a>

#### `TuiClient::start_update_check` — `private` ([L1061–L1075](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1061))

```rust,ignore
fn start_update_check(&mut self, manual: bool)
```

- **What it does**: Executes `start update check` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-917), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-1077"></a>

#### `TuiClient::start_update_install` — `private` ([L1077–L1097](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1077))

```rust,ignore
fn start_update_install(&mut self, info: hyprpilot::updater::UpdateInfo)
```

- **What it does**: Executes `start update install` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-1099"></a>

#### `TuiClient::poll_updater` — `private` ([L1099–L1204](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1099))

```rust,ignore
fn poll_updater(&mut self)
```

- **What it does**: Drains queued events and updates state `poll updater` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_background_actions-1206"></a>

#### `TuiClient::poll_background_actions` — `private` ([L1206–L1259](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1206))

```rust,ignore
fn poll_background_actions(&mut self)
```

- **What it does**: Drains queued events and updates state `poll background actions` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1261"></a>

#### `TuiClient::send_cmd` — `private` ([L1261–L1263](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1261))

```rust,ignore
fn send_cmd(&mut self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send cmd` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-917), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-2022), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3269), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-4153), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1265"></a>

#### `TuiClient::scroll_chat_up` — `private` ([L1265–L1268](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1265))

```rust,ignore
fn scroll_chat_up(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat up` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-2022), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-10634)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1270"></a>

#### `TuiClient::scroll_chat_down` — `private` ([L1270–L1279](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1270))

```rust,ignore
fn scroll_chat_down(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat down` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-2022), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806), [`[test] scrolling_down_to_bottom_re_enables_auto_scroll`](#fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-10657)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1283"></a>

#### `TuiClient::poll_connection` — `private` ([L1283–L1332](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1283))

```rust,ignore
fn poll_connection(&mut self)
```

- **What it does**: Drives the background reconnect (never blocks the render loop) and expires a prompt the daemon never acknowledged.
- **Calls**: [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-4035)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334"></a>

#### `TuiClient::poll_server` — `private` ([L1334–L1640](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1334))

```rust,ignore
fn poll_server(&mut self)
```

- **What it does**: Drains queued events and updates state `poll server` on `TuiClient`; calls `TuiClient::poll_connection`, `TuiClient::poll_updater`, `TuiClient::poll_background_actions`, `TuiClient::refresh_configured_providers`.
- **Calls**: [`TuiClient::poll_connection`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1283), [`TuiClient::poll_updater`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-1099), [`TuiClient::poll_background_actions`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_background_actions-1206), [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-4067), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-516), [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-574)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215), [`[test] trace_command_toggles_compact_tool_output_and_events_update_nodes`](#fn-src-bin-hyprpilot-tui-rs-trace_command_toggles_compact_tool_output_and_events_update_nodes-10379), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-10634), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-10673), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-11016)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1642"></a>

#### `TuiClient::input_char_len` — `private` ([L1642–L1644](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1642))

```rust,ignore
fn input_char_len(&self) -> usize
```

- **What it does**: Executes `input char len` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1654), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1701), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1712), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1729), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1646"></a>

#### `TuiClient::byte_idx_at_char` — `private` ([L1646–L1652](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1646))

```rust,ignore
fn byte_idx_at_char(&self, char_idx: usize) -> usize
```

- **What it does**: Executes `byte idx at char` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1654), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1701), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1712), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1729)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1654"></a>

#### `TuiClient::insert_char_at_cursor` — `private` ([L1654–L1659](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1654))

```rust,ignore
fn insert_char_at_cursor(&mut self, c: char)
```

- **What it does**: Executes `insert char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1642), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1646)
- **Called by**: [`TuiClient::handle_paste`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1661), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1661"></a>

#### `TuiClient::handle_paste` — `private` ([L1661–L1699](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1661))

```rust,ignore
fn handle_paste(&mut self, pasted: &str)
```

- **What it does**: Dispatches and processes `handle paste` on `TuiClient`; calls `TuiClient::update_search_matches`, `TuiClient::insert_char_at_cursor`.
- **Calls**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3088), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1654)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1701"></a>

#### `TuiClient::delete_char_before_cursor` — `private` ([L1701–L1710](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1701))

```rust,ignore
fn delete_char_before_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char before cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1642), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1646)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1712"></a>

#### `TuiClient::delete_char_at_cursor` — `private` ([L1712–L1721](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1712))

```rust,ignore
fn delete_char_at_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1642), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1646)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1723"></a>

#### `TuiClient::clear_input` — `private` ([L1723–L1727](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1723))

```rust,ignore
fn clear_input(&mut self)
```

- **What it does**: Executes `clear input` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1729"></a>

#### `TuiClient::delete_prev_word` — `private` ([L1729–L1747](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1729))

```rust,ignore
fn delete_prev_word(&mut self)
```

- **What it does**: Deletes persisted record for `delete prev word` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1642), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1646)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1749"></a>

#### `TuiClient::filtered_providers` — `private` ([L1749–L1762](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1749))

```rust,ignore
fn filtered_providers(&self) -> Vec<(String, String, String)>
```

- **What it does**: Executes `filtered providers` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1889), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-5340), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1764"></a>

#### `TuiClient::filtered_models` — `private` ([L1764–L1775](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1764))

```rust,ignore
fn filtered_models(&self) -> Vec<String>
```

- **What it does**: Executes `filtered models` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1889), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-5340), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1777"></a>

#### `TuiClient::filtered_history` — `private` ([L1777–L1794](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1777))

```rust,ignore
fn filtered_history(&self) -> Vec<WireConversation>
```

- **What it does**: Executes `filtered history` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1889), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-5340), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1796"></a>

#### `TuiClient::copy_text_to_clipboard` — `private` ([L1796–L1813](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1796))

```rust,ignore
fn copy_text_to_clipboard(&mut self, text: &str, notice: &str)
```

- **What it does**: Executes `copy text to clipboard` on `TuiClient`; calls `base64_encode`.
- **Calls**: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-731)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1889), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-2022), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815"></a>

#### `TuiClient::trigger_mouse_action` — `private` ([L1815–L1887](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1815))

```rust,ignore
fn trigger_mouse_action(&mut self, action: MouseAction)
```

- **What it does**: Executes `trigger mouse action` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_api_keys_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-4120), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-4137), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-4086), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1261), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2683), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-4153), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2448), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1061)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-2022), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1889"></a>

#### `TuiClient::handle_modal_mouse` — `private` ([L1889–L2020](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1889))

```rust,ignore
fn handle_modal_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle modal mouse` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::copy_text_to_clipboard`, `TuiClient::filtered_providers`, `TuiClient::filtered_models`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1796), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1749), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1764), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1777)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-2022)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-2022"></a>

#### `TuiClient::handle_mouse` — `private` ([L2022–L2446](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2022))

```rust,ignore
fn handle_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle mouse` on `TuiClient`; calls `TuiClient::handle_modal_mouse`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_preview_full_modal`, `TuiClient::trigger_mouse_action`.
- **Calls**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1889), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1796), [`TuiClient::open_preview_full_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-4201), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1261), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1265), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1270), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-9537)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2448"></a>

#### `TuiClient::open_copy_modal` — `private` ([L2448–L2473](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2448))

```rust,ignore
fn open_copy_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open copy modal` on `TuiClient`; calls `extract_copy_sections`.
- **Calls**: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-358)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475"></a>

#### `TuiClient::handle_key` — `private` ([L2475–L2681](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2475))

```rust,ignore
fn handle_key(&mut self, code: KeyCode, mods: KeyModifiers)
```

- **What it does**: Dispatches and processes `handle key` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::delete_prev_word`, `TuiClient::scroll_chat_down`, `TuiClient::clear_input`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1729), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1270), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1723), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1265), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1642), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1654), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1796), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-4120), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-4137), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-4086), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-4153), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-4166), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2683), [`TuiClient::open_holo_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_holo_modal-4228), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3269), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1261), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2448), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-3061), [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-3172), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-9537)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-10673), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-10736), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-11016), [`[test] holo_modal_opens_filters_navigates_and_renders_braille_canvas`](#fn-src-bin-hyprpilot-tui-rs-holo_modal_opens_filters_navigates_and_renders_braille_canvas-11123)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2683"></a>

#### `TuiClient::toggle_artifact_preview` — `private` ([L2683–L2699](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2683))

```rust,ignore
fn toggle_artifact_preview(&mut self)
```

- **What it does**: Toggles state for `toggle artifact preview` on `TuiClient`; calls `extract_artifacts`.
- **Calls**: [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-516)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701"></a>

#### `TuiClient::handle_insert_key` — `private` ([L2701–L2804](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2701))

```rust,ignore
fn handle_insert_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle insert key` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_history_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-4120), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-4137), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-4153), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1261), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1723), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1642), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1712), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1701), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1265), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1270), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1654)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-10736)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806"></a>

#### `TuiClient::handle_normal_key` — `private` ([L2806–L3059](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2806))

```rust,ignore
fn handle_normal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle normal key` on `TuiClient`; calls `TuiClient::trigger_mouse_action`, `TuiClient::toggle_artifact_preview`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_copy_modal`.
- **Calls**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2683), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1796), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2448), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1261), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3269), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1270), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1265), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-3155), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-4137), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-4120), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-4153), [`key_matches`](#fn-src-bin-hyprpilot-tui-rs-key_matches-134)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-3061"></a>

#### `TuiClient::handle_search_key` — `private` ([L3061–L3086](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3061))

```rust,ignore
fn handle_search_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle search key` on `TuiClient`; calls `TuiClient::jump_to_match_idx`, `TuiClient::update_search_matches`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-3139), [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3088)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3088"></a>

#### `TuiClient::update_search_matches` — `private` ([L3088–L3137](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3088))

```rust,ignore
fn update_search_matches(&mut self)
```

- **What it does**: Executes `update search matches` on `TuiClient`; calls `render_styled_message`, `render_styled_message_with_anim`.
- **Calls**: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-9583), [`render_styled_message_with_anim`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9607)
- **Called by**: [`TuiClient::handle_paste`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1661), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-3061)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-3139"></a>

#### `TuiClient::jump_to_match_idx` — `private` ([L3139–L3153](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3139))

```rust,ignore
fn jump_to_match_idx(&mut self, idx: usize)
```

- **What it does**: Executes `jump to match idx` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-3061), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-3155)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-3155"></a>

#### `TuiClient::jump_search_match` — `private` ([L3155–L3170](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3155))

```rust,ignore
fn jump_search_match(&mut self, forward: bool)
```

- **What it does**: Executes `jump search match` on `TuiClient`; calls `TuiClient::jump_to_match_idx`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-3139)
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-3172"></a>

#### `TuiClient::handle_command_key` — `private` ([L3172–L3190](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3172))

```rust,ignore
fn handle_command_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle command key` on `TuiClient`; calls `TuiClient::execute_vim_command`.
- **Calls**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-3194"></a>

#### `TuiClient::start_branch_edit` — `private` ([L3194–L3267](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3194))

```rust,ignore
fn start_branch_edit(&mut self, arg: &str)
```

- **What it does**: `:edit [N]`: loads your Nth prompt of this chat (1-based, default the last) into the input; Enter then resends it as a new branch, keeping the original chat intact.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3269"></a>

#### `TuiClient::regenerate_last` — `private` ([L3269–L3289](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3269))

```rust,ignore
fn regenerate_last(&mut self)
```

- **What it does**: Executes `regenerate last` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1261)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291"></a>

#### `TuiClient::execute_vim_command` — `private` ([L3291–L4065](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3291))

```rust,ignore
fn execute_vim_command(&mut self, raw: &str)
```

- **What it does**: Executes `execute vim command` on `TuiClient`; calls `TuiClient::send_cmd`, `AppConfig::ensure_telemetry_install_id`, `AppConfig::save`, `TuiClient::regenerate_last`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1261), [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-687), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-662), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3269), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-4086), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1061), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2683), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-3194), [`TuiClient::open_holo_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_holo_modal-4228), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-4137), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-4120), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-4153), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2448), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-4166), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-4180), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-531), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-404), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-408)
- **Called by**: [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-3172), [`[test] trace_command_toggles_compact_tool_output_and_events_update_nodes`](#fn-src-bin-hyprpilot-tui-rs-trace_command_toggles_compact_tool_output_and_events_update_nodes-10379), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-10736), [`[test] holo_modal_opens_filters_navigates_and_renders_braille_canvas`](#fn-src-bin-hyprpilot-tui-rs-holo_modal_opens_filters_navigates_and_renders_braille_canvas-11123)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-4067"></a>

#### `TuiClient::refresh_configured_providers` — `private` ([L4067–L4077](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4067))

```rust,ignore
fn refresh_configured_providers(&mut self)
```

- **What it does**: Rebuilds/refreshes `refresh configured providers` on `TuiClient`; calls `ProviderProfile::is_configured`, `AppConfig::load`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-531)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-4120), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-4079"></a>

#### `TuiClient::is_provider_configured` — `private` ([L4079–L4084](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4079))

```rust,ignore
fn is_provider_configured(&self, id: &str) -> bool
```

- **What it does**: Executes `is provider configured` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5850), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-4086"></a>

#### `TuiClient::open_api_keys_modal` — `private` ([L4086–L4118](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4086))

```rust,ignore
fn open_api_keys_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open api keys modal` on `TuiClient`; calls `AuthMode::requires_token`, `ProviderProfile::masked_token`, `AppConfig::load`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`ProviderProfile::masked_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-masked_token-84), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-531)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-4120"></a>

#### `TuiClient::open_provider_modal` — `private` ([L4120–L4135](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4120))

```rust,ignore
fn open_provider_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open provider modal` on `TuiClient`; calls `TuiClient::refresh_configured_providers`.
- **Calls**: [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-4067)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-4137"></a>

#### `TuiClient::open_model_modal` — `private` ([L4137–L4151](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4137))

```rust,ignore
fn open_model_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open model modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-4153"></a>

#### `TuiClient::open_history_modal` — `private` ([L4153–L4164](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4153))

```rust,ignore
fn open_history_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open history modal` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1261)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1815), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2806), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-4166"></a>

#### `TuiClient::open_markdown_picker` — `private` ([L4166–L4178](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4166))

```rust,ignore
fn open_markdown_picker(&mut self)
```

- **What it does**: Opens modal/resource for `open markdown picker` on `TuiClient`; calls `discover_previewable_files`.
- **Calls**: [`discover_previewable_files`](#fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-9989)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-4180"></a>

#### `TuiClient::open_markdown_viewer` — `private` ([L4180–L4199](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4180))

```rust,ignore
fn open_markdown_viewer(&mut self, path_str: &str)
```

- **What it does**: Opens modal/resource for `open markdown viewer` on `TuiClient`; calls `expand_user_path`, `load_preview_lines_for_tui`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`load_preview_lines_for_tui`](#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-10019)
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-4201"></a>

#### `TuiClient::open_preview_full_modal` — `private` ([L4201–L4226](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4201))

```rust,ignore
fn open_preview_full_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open preview full modal` on `TuiClient`; calls `render_markdown_lines`, `html_to_readable_markdown`.
- **Calls**: [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-2022)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_holo_modal-4228"></a>

#### `TuiClient::open_holo_modal` — `private` ([L4228–L4264](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4228))

```rust,ignore
fn open_holo_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open holo modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266"></a>

#### `TuiClient::handle_modal_key` — `private` ([L4266–L5338](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4266))

```rust,ignore
fn handle_modal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle modal key` on `TuiClient`; calls `TuiClient::copy_text_to_clipboard`, `TuiClient::open_model_modal`, `TuiClient::open_provider_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1796), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-4137), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-4120), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1261), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-4180), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-675), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`ProviderProfile::masked_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-masked_token-84), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-662), [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-4067), [`TuiClient::start_update_install`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-1077), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1061), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-3194), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-5340), [`TuiClient::modal_state_mut`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-5361), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-4086), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1777), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1749), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1764), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-531), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-408)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1889), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-5340"></a>

#### `TuiClient::modal_len` — `private` ([L5340–L5359](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5340))

```rust,ignore
fn modal_len(&self) -> usize
```

- **What it does**: Executes `modal len` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1749), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1764), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1777)
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-5361"></a>

#### `TuiClient::modal_state_mut` — `private` ([L5361–L5380](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5361))

```rust,ignore
fn modal_state_mut(&mut self) -> Option<&mut ListState>
```

- **What it does**: Executes `modal state mut` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-5382"></a>

#### `TuiClient::render_history_sidebar` — `private` ([L5382–L5663](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5382))

```rust,ignore
fn render_history_sidebar(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render history sidebar` on `TuiClient`; calls `truncate_ellipsis`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-247)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5665"></a>

#### `TuiClient::render_preview_panel` — `private` ([L5665–L5848](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5665))

```rust,ignore
fn render_preview_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render preview panel` on `TuiClient`; calls `truncate_ellipsis`, `render_markdown_lines`, `html_to_readable_markdown`, `prewrap_lines`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9499), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5850), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5850"></a>

#### `TuiClient::render_inspector_panel` — `private` ([L5850–L6154](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5850))

```rust,ignore
fn render_inspector_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render inspector panel` on `TuiClient`; calls `TuiClient::is_provider_configured`, `TuiClient::render_preview_panel`, `infer_model_specs`, `truncate_ellipsis`.
- **Calls**: [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-4079), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5665), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-585), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-107)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156"></a>

#### `TuiClient::render` — `private` ([L6156–L7097](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6156))

```rust,ignore
fn render(&mut self, frame: &mut ratatui::Frame<'_>)
```

- **What it does**: Renders `render` on `TuiClient`; calls `TuiClient::render_preview_panel`, `TuiClient::render_history_sidebar`, `TuiClient::render_inspector_panel`, `TuiClient::is_provider_configured`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5665), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-5382), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5850), [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-4079), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-9418), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-9583), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-516), [`extract_fenced_blocks`](#fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-160), [`render_styled_message_with_anim`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9607), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-9385), [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-9346), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-107)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-10819), [`[test] all_modals_and_history_sidebar_render_with_valid_hitboxes`](#fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-10892), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-11016), [`[test] holo_modal_opens_filters_navigates_and_renders_braille_canvas`](#fn-src-bin-hyprpilot-tui-rs-holo_modal_opens_filters_navigates_and_renders_braille_canvas-11123)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099"></a>

#### `TuiClient::render_active_modal` — `private` ([L7099–L9343](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#7099))

```rust,ignore
fn render_active_modal(&mut self, frame: &mut ratatui::Frame<'_>, active_modal: &mut Modal)
```

- **What it does**: Renders `render active modal` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::is_provider_configured`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1749), [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-4079), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1764), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1777), [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-9917), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-189), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-408), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9499), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-247), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-9870), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-585), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-404), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-9510)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_range-9346"></a>

#### `highlight_line_range` — `private` ([L9346–L9383](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9346))

```rust,ignore
fn highlight_line_range(line: &mut Line<'static>, lo: usize, hi: usize, bg: Color)
```

- **What it does**: Executes `highlight line range`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-9385)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-9385"></a>

#### `highlight_line_substring` — `private` ([L9385–L9416](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9385))

```rust,ignore
fn highlight_line_substring(line: &mut Line<'static>, query: &str, bg: Color)
```

- **What it does**: Executes `highlight line substring`; calls `highlight_line_range`.
- **Calls**: [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-9346)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156)

<a id="fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-9418"></a>

#### `wrap_styled_line_preserving_prefix` — `private` ([L9418–L9495](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9418))

```rust,ignore
fn wrap_styled_line_preserving_prefix( line: Line<'static>, prefix_spans_count: usize, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Executes `wrap styled line preserving prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9499), [`render_styled_message_with_anim`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9607), [`[test] long_prompt_wraps_vertically_without_overflowing`](#fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-10476)

<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9499"></a>

#### `prewrap_lines` — `private` ([L9499–L9507](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9499))

```rust,ignore
fn prewrap_lines(lines: Vec<Line<'static>>, width: usize) -> Vec<Line<'static>>
```

- **What it does**: Wraps every line to `width` columns up front so `lines.len()` equals the rendered row count (scroll limits computed from it then match what a wrapping `Paragraph` displays).
- **Calls**: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-9418)
- **Called by**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5665), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-9510), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-10123), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-10810)

<a id="fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-9510"></a>

#### `wrapped_row_count` — `private` ([L9510–L9519](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9510))

```rust,ignore
fn wrapped_row_count(text: &str, width: usize) -> usize
```

- **What it does**: Rows `text` occupies when word-wrapped to `width` columns.
- **Calls**: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9499)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-10810)

<a id="fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-9521"></a>

#### `strip_transcript_row_prefix` — `private` ([L9521–L9535](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9521))

```rust,ignore
fn strip_transcript_row_prefix(row: &str) -> &str
```

- **What it does**: Executes `strip transcript row prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-9537)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-9537"></a>

#### `extract_pane_selection` — `private` ([L9537–L9581](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9537))

```rust,ignore
fn extract_pane_selection( rows: &[String], anchor: (usize, usize), cursor: (usize, usize), ) -> String
```

- **What it does**: Extracts structured items from `extract pane selection`; calls `strip_transcript_row_prefix`.
- **Calls**: [`strip_transcript_row_prefix`](#fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-9521)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-2022), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`[test] pane_selection_strips_borders_and_clamps_to_chat`](#fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-10462)

<a id="fn-src-bin-hyprpilot-tui-rs-render_styled_message-9583"></a>

#### `render_styled_message` — `private` ([L9583–L9604](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9583))

```rust,ignore
fn render_styled_message( out: &mut Vec<Line<'static>>, role: &str, content: &str, model_name: &str, is_streaming: bool, max_width: usize, stats: Option<&ResponseStats>, compact_tool_cards: bool, )
```

- **What it does**: Renders `render styled message`; calls `render_styled_message_with_anim`.
- **Calls**: [`render_styled_message_with_anim`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9607)
- **Called by**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3088), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156), [`[test] markdown_and_code_render_without_panicking`](#fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-10363), [`[test] wrap_preserves_border_prefix_and_styles`](#fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-10438)

<a id="fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9607"></a>

#### `render_styled_message_with_anim` — `private` ([L9607–L9868](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9607))

```rust,ignore
fn render_styled_message_with_anim( out: &mut Vec<Line<'static>>, role: &str, content: &str, model_name: &str, is_streaming: bool, max_width: usize, stats: Option<&ResponseStats>, compact_tool_cards: bool, anim_tick: Option<usize>, )
```

- **What it does**: Renders `render styled message with anim`; calls `ResponseStats::format_compact`, `truncate_ellipsis`, `wrap_styled_line_preserving_prefix`, `classify_friendly_error`.
- **Calls**: [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-9418), [`classify_friendly_error`](../ai_and_preview/index.html#fn-src-ai-mod-rs-classify_friendly_error-441), [`render_markdown_lines_with_trace_anim`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_with_trace_anim-74), [`render_markdown_lines_cached_with_options`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached_with_options-24)
- **Called by**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3088), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-9583)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_list-9870"></a>

#### `render_modal_list` — `private` ([L9870–L9915](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9870))

```rust,ignore
fn render_modal_list( frame: &mut ratatui::Frame<'_>, title: &str, items: Vec<ListItem<'_>>, state: &mut ListState, chips: &[(&str, &str)], ) -> Rect
```

- **What it does**: Renders `render modal list`; calls `centered_rect`, `render_modal_shell`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-9917), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-189), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-247)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099)

<a id="fn-src-bin-hyprpilot-tui-rs-centered_rect-9917"></a>

#### `centered_rect` — `private` ([L9917–L9934](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9917))

```rust,ignore
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect
```

- **What it does**: Executes `centered rect`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-9870)

<a id="fn-src-bin-hyprpilot-tui-rs-run_oneshot-9936"></a>

#### `run_oneshot` — `private` ([L9936–L9987](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9936))

```rust,ignore
fn run_oneshot(prompt: String) -> Result<()>
```

- **What it does**: Executes `run oneshot`; calls `AppConfig::active_provider`, `HistoryDb::create_conversation`, `HistoryDb::add_message`, `AppConfig::effective_system_prompt`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-675), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-682), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-652), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-645), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-134)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215)

<a id="fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-9989"></a>

#### `discover_previewable_files` — `private` ([L9989–L10017](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9989))

```rust,ignore
fn discover_previewable_files() -> Vec<String>
```

- **What it does**: Executes `discover previewable files`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-4166)

<a id="fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-10019"></a>

#### `load_preview_lines_for_tui` — `private` ([L10019–L10048](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10019))

```rust,ignore
fn load_preview_lines_for_tui(path: &std::path::Path, width: usize) -> Result<Vec<Line<'static>>>
```

- **What it does**: Loads persisted data for `load preview lines for tui`; calls `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`, `extract_pdf_text`.
- **Calls**: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-56), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-171), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57)
- **Called by**: [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-4180)

<a id="fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-10050"></a>

#### `read_stdin_or_path_markdown` — `private` ([L10050–L10081](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10050))

```rust,ignore
fn read_stdin_or_path_markdown(target: &str) -> Result<String>
```

- **What it does**: Executes `read stdin or path markdown`; calls `expand_user_path`, `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-56), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-171)
- **Called by**: [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-10083), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-10123)

<a id="fn-src-bin-hyprpilot-tui-rs-render_file_stdout-10083"></a>

#### `render_file_stdout` — `private` ([L10083–L10091](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10083))

```rust,ignore
fn render_file_stdout(target: &str) -> Result<()>
```

- **What it does**: Renders `render file stdout`; calls `read_stdin_or_path_markdown`, `render_markdown_ansi`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-10050), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-146)
- **Called by**: [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-10093), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215)

<a id="fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-10093"></a>

#### `preview_file_terminal` — `private` ([L10093–L10121](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10093))

```rust,ignore
fn preview_file_terminal(target: &str) -> Result<()>
```

- **What it does**: Executes `preview file terminal`; calls `expand_user_path`, `detect_preview_kind`, `inspect_pdf`, `state_dir`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-56), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-359), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-92), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-10083)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215)

<a id="fn-src-bin-hyprpilot-tui-rs-run_file_viewer-10123"></a>

#### `run_file_viewer` — `private` ([L10123–L10177](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10123))

```rust,ignore
fn run_file_viewer(target: &str) -> Result<()>
```

- **What it does**: Executes `run file viewer`; calls `read_stdin_or_path_markdown`, `TerminalGuard::enter`, `prewrap_lines`, `render_markdown_lines`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-10050), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-769), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9499), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215)

<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-10184"></a>

#### `oneshot_prompt_from_args` — `private` ([L10184–L10213](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10184))

```rust,ignore
fn oneshot_prompt_from_args(args: &[String]) -> std::result::Result<String, String>
```

- **What it does**: Validates CLI arguments that fall through to one-shot prompt mode and returns the prompt. Without this, a mistyped flag (`--verison`) or a missing file (`notes.md`) would be sent to the AI provider as a prompt and saved to history. Anything starting with `-` is rejected unless the user separates the prompt with `--`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10215), [`[test] oneshot_args_reject_unknown_flags_and_missing_files`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-10319), [`[test] oneshot_args_accept_plain_prompts_and_double_dash`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-10328)

<a id="fn-src-bin-hyprpilot-tui-rs-main-10215"></a>

#### `main` — `private` ([L10215–L10308](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10215))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `TuiClient::poll_server`, `TuiClient::render`, `TuiClient::handle_key`, `TuiClient::handle_mouse`.
- **Calls**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-2022), [`TuiClient::handle_paste`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1661), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-908), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-398), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-10083), [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-10093), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-10123), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-10184), [`run_oneshot`](#fn-src-bin-hyprpilot-tui-rs-run_oneshot-9936), [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-917), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-769), [`stop_running_daemon_for_upgrade`](../daemon/index.html#fn-src-daemon-rs-stop_running_daemon_for_upgrade-4189)
- **Called by**: *entry point / closure / external*

### Unit / Integration Tests

<a id="fn-src-bin-hyprpilot-tui-rs-argv-10314"></a>
- **`argv`** ([L10314–L10316](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10314)) — Automated test verifying: argv. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-10319"></a>
- **`oneshot_args_reject_unknown_flags_and_missing_files`** ([L10319–L10325](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10319)) — Automated test verifying: oneshot args reject unknown flags and missing files. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-10184)
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-10328"></a>
- **`oneshot_args_accept_plain_prompts_and_double_dash`** ([L10328–L10345](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10328)) — Automated test verifying: oneshot args accept plain prompts and double dash. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-10184)
<a id="fn-src-bin-hyprpilot-tui-rs-word_delete_removes_last_word_cleanly-10348"></a>
- **`word_delete_removes_last_word_cleanly`** ([L10348–L10360](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10348)) — Automated test verifying: word delete removes last word cleanly. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-10363"></a>
- **`markdown_and_code_render_without_panicking`** ([L10363–L10376](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10363)) — Automated test verifying: markdown and code render without panicking. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-9583)
<a id="fn-src-bin-hyprpilot-tui-rs-trace_command_toggles_compact_tool_output_and_events_update_nodes-10379"></a>
- **`trace_command_toggles_compact_tool_output_and_events_update_nodes`** ([L10379–L10401](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10379)) — Automated test verifying: trace command toggles compact tool output and events update nodes. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-10404"></a>
- **`extracts_clean_copy_sections_without_tui_borders`** ([L10404–L10415](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10404)) — Automated test verifying: extracts clean copy sections without tui borders. Exercises: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-358)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-10418"></a>
- **`extracts_markdown_artifacts_and_infers_model_specs`** ([L10418–L10435](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10418)) — Automated test verifying: extracts markdown artifacts and infers model specs. Exercises: [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-574), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-516), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-585)
<a id="fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-10438"></a>
- **`wrap_preserves_border_prefix_and_styles`** ([L10438–L10459](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10438)) — Automated test verifying: wrap preserves border prefix and styles. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-9583)
<a id="fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-10462"></a>
- **`pane_selection_strips_borders_and_clamps_to_chat`** ([L10462–L10473](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10462)) — Automated test verifying: pane selection strips borders and clamps to chat. Exercises: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-9537)
<a id="fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-10476"></a>
- **`long_prompt_wraps_vertically_without_overflowing`** ([L10476–L10490](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10476)) — Automated test verifying: long prompt wraps vertically without overflowing. Exercises: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-9418)
<a id="fn-src-bin-hyprpilot-tui-rs-make_test_client-10492"></a>
- **`make_test_client`** ([L10492–L10631](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10492)) — Automated test verifying: make test client. Exercises: [`DaemonHandle::from_sender`](../daemon/index.html#fn-src-daemon-rs-daemonhandle-from_sender-4002)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-10634"></a>
- **`scrolling_up_during_stream_keeps_scroll_position`** ([L10634–L10654](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10634)) — Automated test verifying: scrolling up during stream keeps scroll position. Exercises: [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1265), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-10657"></a>
- **`scrolling_down_to_bottom_re_enables_auto_scroll`** ([L10657–L10670](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10657)) — Automated test verifying: scrolling down to bottom re enables auto scroll. Exercises: [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1270)
<a id="fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-10673"></a>
- **`client_mirrors_idle_stream_and_allows_switching_chats`** ([L10673–L10722](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10673)) — Automated test verifying: client mirrors idle stream and allows switching chats. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475)
<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-10725"></a>
- **`truncate_ellipsis_handles_bounds_and_unicode`** ([L10725–L10733](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10725)) — Automated test verifying: truncate ellipsis handles bounds and unicode. Exercises: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70)
<a id="fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-10736"></a>
- **`edit_command_branches_from_the_chosen_prompt`** ([L10736–L10798](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10736)) — Automated test verifying: edit command branches from the chosen prompt. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2701)
<a id="fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-10801"></a>
- **`base64_matches_rfc4648_vectors`** ([L10801–L10807](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10801)) — Automated test verifying: base64 matches rfc4648 vectors. Exercises: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-731)
<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-10810"></a>
- **`prewrap_counts_wrapped_rows_for_scroll_limits`** ([L10810–L10816](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10810)) — Automated test verifying: prewrap counts wrapped rows for scroll limits. Exercises: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9499), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-9510)
<a id="fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-10819"></a>
- **`render_narrow_and_wide_panes_keep_hitboxes_within_bounds`** ([L10819–L10889](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10819)) — Automated test verifying: render narrow and wide panes keep hitboxes within bounds. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-516)
<a id="fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-10892"></a>
- **`all_modals_and_history_sidebar_render_with_valid_hitboxes`** ([L10892–L11013](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10892)) — Automated test verifying: all modals and history sidebar render with valid hitboxes. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156)
<a id="fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-11016"></a>
- **`tui_config_search_cursor_and_fenced_copy_work_accurately`** ([L11016–L11120](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#11016)) — Automated test verifying: tui config search cursor and fenced copy work accurately. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1334), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475)
<a id="fn-src-bin-hyprpilot-tui-rs-holo_modal_opens_filters_navigates_and_renders_braille_canvas-11123"></a>
- **`holo_modal_opens_filters_navigates_and_renders_braille_canvas`** ([L11123–L11199](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#11123)) — Automated test verifying: holo modal opens filters navigates and renders braille canvas. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-6156), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2475)

# Code Reference: Ratatui TUI & CLI Tools

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/bin/hyprpilot-tui.rs`](#file-src-bin-hyprpilot-tui-rs) ([src](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)) | 10989 | 44 | 93 | 23 |

<a id="file-src-bin-hyprpilot-tui-rs"></a>

## File: `src/bin/hyprpilot-tui.rs` (10989 lines) — [View Full Source](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html)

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
- **`struct SessionSnapshot`** (`private`, [L297–L333](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#297))
  - *Fields*: `provider_id: String`, `provider_name: String`, `provider_kind: String`, `provider_auth: String`, `provider_base_url: String`, `model: String`, `linux_quick_mode: bool`, `agent_mode: bool`, `web_search_enabled: bool`, `auto_failover: bool`, `adaptive_profile: bool`, `user_profile_summary: String`, `preview_side: String`, `pane_ratios: [u16; 3]`, `keybinds: TuiKeybinds`, `auto_preview_md: bool`, `zen_mode: bool`, `start_mode: String`, `show_tips: bool`, `layout_names: Vec<String>`, `active_conversation_id: Option<i64>`, `messages: Vec<WireMessage>`, `streaming: bool`, `streaming_reply: String`
- **`struct CopySection`** (`private`, [L340–L344](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#340))
  - *Fields*: `label: String`, `kind: &'static str`, `content: String`
- **`enum VimMode`** (`private`, [L455–L460](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#455))
  - *Variants*: `Insert`, `Normal`, `Search`, `Command`
- **`enum MouseAction`** (`private`, [L463–L481](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#463))
  - *Variants*: `ToggleMode`, `OpenProvider`, `OpenModel`, `OpenApiKeys`, `ToggleWeb`, `ToggleAgent`, `ToggleFailover`, `TogglePreview`, `SwapSide`, `OpenHistory`, `OpenCopy`, `OpenHelp`, `EnterInsert`, `EnterSearch`, `EnterCommand`, `StopStream`, `CheckOrInstallUpdate`
- **`enum ResizeDivider`** (`private`, [L484–L488](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#484))
  - *Variants*: `LeftCenter`, `CenterRight`, `PreviewSplit`
- **`enum FocusPane`** (`private`, [L491–L495](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#491))
  - *Variants*: `Chat`, `History`, `Inspector`
- **`struct TuiArtifact`** (`private`, [L498–L502](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#498))
  - *Fields*: `title: String`, `kind: String, // "markdown", "html", "svg", "code"`, `content: String`
- **`enum TuiUpdateEvent`** (`private`, [L616–L620](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#616))
  - *Variants*: `CheckFinished`, `InstallProgress`, `InstallFinished`
- **`enum UpdateModalState`** (`private`, [L622–L639](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#622))
  - *Variants*: `Checking`, `UpToDate`, `Available`, `Installing`, `Installed`, `Error`
- **`enum Modal`** (`private`, [L641–L711](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#641))
  - *Variants*: `None`, `Provider`, `Model`, `History`, `Help`, `MarkdownPicker`, `MarkdownViewer`, `PreviewFull`, `ModelSpecs`, `CopyPicker`, `CopyLines`, `EditPicker`, `Update`, `ApiKeys`, `AgentPrompt`, `HoloGraph`
- **`struct TerminalGuard`** (`private`, [L716–L716](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#716))
  - *Purpose*: Owns raw mode + the alternate screen. Created *before* any terminal mode change so an early `?` return, or a panic (via the hook installed in `TerminalGuard::enter`), always restores the user's shell.
- **`type DaemonConn`** (`private`, [L787–L787](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#787))
- **`struct ConnState`** (`private`, [L791–L800](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#791))
  - *Purpose*: Connection bookkeeping that keeps the render loop responsive while the daemon is away.
  - *Fields*: `reconnect: Option<std::sync::mpsc::Receiver<Option<DaemonConn>>>`, `next_attempt: Option<std::time::Instant>`, `attempts: u32`, `disconnected: bool`, `pending_since: Option<std::time::Instant>`
- **`const PENDING_SEND_TIMEOUT`** (`private`, [L804–L804](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#804))
  - *Purpose*: A prompt the daemon never acknowledges (dropped, rejected, daemon busy) must not lock the input forever.
- **`struct TuiClient`** (`private`, [L806–L902](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#806))
  - *Fields*: `daemon: DaemonHandle`, `rx: mpsc::UnboundedReceiver<DaemonEvent>`, `snap: SessionSnapshot`, `compact_tool_outputs: bool`, `input: String`, `input_cursor: usize`, `prompt_history: Vec<String>`, `prompt_history_idx: Option<usize>`, `first_global_sync: bool`, `pending_send: bool`, `conn: ConnState`, `branch_target: Option<(i64, usize)>`, `scroll_offset: u16`, `last_max_scroll: u16`, `auto_scroll: bool`, `modal: Modal`, `modal_filter: String`, `modal_filter_active: bool`, `history_search_results: Option<Vec<WireConversation>>`, `history_search_has_more: bool`, `modal_copy_preview_scroll: u16`, `modal_max_scroll: u16`, `modal_body_height: u16`, `should_quit: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70"></a>

#### `truncate_ellipsis` — `private` ([L70–L80](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#70))

```rust,ignore
fn truncate_ellipsis(s: &str, max_cols: usize) -> String
```

- **What it does**: Truncate `s` to at most `max_chars` display characters, appending `'…'` when clipped. Truncates `s` to `max_cols` terminal columns, ending in `…` when shortened. Wide (CJK, emoji) characters count as two columns.
- **Calls**: [`truncate_to_width`](../ai_and_preview/index.html#fn-src-markdown-rs-truncate_to_width-1210)
- **Called by**: [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-189), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-5187), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5470), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5655), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904), [`render_styled_message_with_anim`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9409), [`[test] truncate_ellipsis_handles_bounds_and_unicode`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-10521)

<a id="fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83"></a>

#### `render_inner_scrollbar` — `private` ([L83–L104](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#83))

```rust,ignore
fn render_inner_scrollbar( frame: &mut ratatui::Frame<'_>, inner_area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar directly along the right edge of `inner_area`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-107), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-5187), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5470), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-9672)

<a id="fn-src-bin-hyprpilot-tui-rs-render_scrollbar-107"></a>

#### `render_scrollbar` — `private` ([L107–L132](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#107))

```rust,ignore
fn render_scrollbar( frame: &mut ratatui::Frame<'_>, area: Rect, total_items: usize, viewport_len: usize, position: usize, thumb_color: Color, )
```

- **What it does**: Render a vertical right scrollbar inside a bordered `Block` (`area` includes top/bottom border rows).
- **Calls**: [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5655), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961)

<a id="fn-src-bin-hyprpilot-tui-rs-key_matches-134"></a>

#### `key_matches` — `private` ([L134–L158](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#134))

```rust,ignore
fn key_matches(code: KeyCode, binding: &str) -> bool
```

- **What it does**: Executes `key matches`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-160"></a>

#### `extract_fenced_blocks` — `private` ([L160–L186](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#160))

```rust,ignore
fn extract_fenced_blocks(content: &str) -> Vec<String>
```

- **What it does**: Extracts structured items from `extract fenced blocks`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_shell-189"></a>

#### `render_modal_shell` — `private` ([L189–L212](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#189))

```rust,ignore
fn render_modal_shell( frame: &mut ratatui::Frame<'_>, area: Rect, title: &str, border_color: Color, title_color: Color, ) -> Rect
```

- **What it does**: Clear a modal region, draw its single outer rounded frame, and return the inner rect.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-9672)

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
- **Called by**: [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-5187), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-9672)

<a id="fn-src-bin-hyprpilot-tui-rs-default_true_tui-292"></a>

#### `default_true_tui` — `private` ([L292–L294](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#292))

```rust,ignore
fn default_true_tui() -> bool
```

- **What it does**: Executes `default true tui`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-346"></a>

#### `extract_copy_sections` — `private` ([L346–L452](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#346))

```rust,ignore
fn extract_copy_sections(markdown: &str) -> Vec<CopySection>
```

- **What it does**: Extracts structured items from `extract copy sections`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2424), [`[test] extracts_clean_copy_sections_without_tui_borders`](#fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-10206)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_artifacts-504"></a>

#### `extract_artifacts` — `private` ([L504–L560](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#504))

```rust,ignore
fn extract_artifacts(messages: &[WireMessage]) -> Vec<TuiArtifact>
```

- **What it does**: Extracts structured items from `extract artifacts`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2659), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-10220), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-10614)

<a id="fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-562"></a>

#### `has_rich_md_artifact` — `private` ([L562–L571](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#562))

```rust,ignore
fn has_rich_md_artifact(messages: &[WireMessage]) -> bool
```

- **What it does**: Executes `has rich md artifact`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-10220)

<a id="fn-src-bin-hyprpilot-tui-rs-infer_model_specs-573"></a>

#### `infer_model_specs` — `private` ([L573–L614](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#573))

```rust,ignore
fn infer_model_specs( model: &str, provider_kind: &str, ) -> (&'static str, &'static str, &'static str)
```

- **What it does**: Executes `infer model specs`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5655), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904), [`[test] extracts_markdown_artifacts_and_infers_model_specs`](#fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-10220)

<a id="fn-src-bin-hyprpilot-tui-rs-base64_encode-719"></a>

#### `base64_encode` — `private` ([L719–L743](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#719))

```rust,ignore
fn base64_encode(data: &[u8]) -> String
```

- **What it does**: Standard (RFC 4648) base64, used for OSC 52 clipboard writes.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1772), [`[test] base64_matches_rfc4648_vectors`](#fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-10596)

<a id="fn-src-bin-hyprpilot-tui-rs-restore_terminal-745"></a>

#### `restore_terminal` — `private` ([L745–L754](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#745))

```rust,ignore
fn restore_terminal()
```

- **What it does**: Executes `restore terminal`.
- **Calls**: *none (leaf)*
- **Called by**: [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-757), [`TerminalGuard::drop`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-782)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-757"></a>

#### `TerminalGuard::enter` — `private` ([L757–L778](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#757))

```rust,ignore
fn enter(mouse_and_keys: bool) -> Result<Self>
```

- **What it does**: Executes `enter` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-745)
- **Called by**: [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-9925), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017)

<a id="fn-src-bin-hyprpilot-tui-rs-terminalguard-drop-782"></a>

#### `TerminalGuard::drop` — `private` ([L782–L784](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#782))

```rust,ignore
fn drop(&mut self)
```

- **What it does**: Executes `drop` on `TerminalGuard`; calls `restore_terminal`.
- **Calls**: [`restore_terminal`](#fn-src-bin-hyprpilot-tui-rs-restore_terminal-745)
- **Called by**: *entry point / closure / external*

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-905"></a>

#### `TuiClient::connect` — `private` ([L905–L1041](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#905))

```rust,ignore
fn connect() -> Result<Self>
```

- **What it does**: Establishes connection and initializes client state `connect` on `TuiClient`; calls `ProviderProfile::is_configured`, `TuiClient::send_cmd`, `TuiClient::start_update_check`, `connect_or_spawn_daemon`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1243), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1043), [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-3630), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-522)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1043"></a>

#### `TuiClient::start_update_check` — `private` ([L1043–L1057](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1043))

```rust,ignore
fn start_update_check(&mut self, manual: bool)
```

- **What it does**: Executes `start update check` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-905), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-1059"></a>

#### `TuiClient::start_update_install` — `private` ([L1059–L1079](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1059))

```rust,ignore
fn start_update_install(&mut self, info: hyprpilot::updater::UpdateInfo)
```

- **What it does**: Executes `start update install` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-1081"></a>

#### `TuiClient::poll_updater` — `private` ([L1081–L1186](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1081))

```rust,ignore
fn poll_updater(&mut self)
```

- **What it does**: Drains queued events and updates state `poll updater` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_background_actions-1188"></a>

#### `TuiClient::poll_background_actions` — `private` ([L1188–L1241](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1188))

```rust,ignore
fn poll_background_actions(&mut self)
```

- **What it does**: Drains queued events and updates state `poll background actions` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1243"></a>

#### `TuiClient::send_cmd` — `private` ([L1243–L1245](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1243))

```rust,ignore
fn send_cmd(&mut self, cmd: DaemonCmd)
```

- **What it does**: Serializes and transmits `send cmd` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-905), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1998), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3240), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3958), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1247"></a>

#### `TuiClient::scroll_chat_up` — `private` ([L1247–L1250](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1247))

```rust,ignore
fn scroll_chat_up(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat up` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1998), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-10430)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1252"></a>

#### `TuiClient::scroll_chat_down` — `private` ([L1252–L1261](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1252))

```rust,ignore
fn scroll_chat_down(&mut self, lines: u16)
```

- **What it does**: Updates scroll offset for `scroll chat down` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1998), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777), [`[test] scrolling_down_to_bottom_re_enables_auto_scroll`](#fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-10453)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1265"></a>

#### `TuiClient::poll_connection` — `private` ([L1265–L1314](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1265))

```rust,ignore
fn poll_connection(&mut self)
```

- **What it does**: Drives the background reconnect (never blocks the render loop) and expires a prompt the daemon never acknowledged.
- **Calls**: [`connect_or_spawn_daemon`](../daemon/index.html#fn-src-daemon-rs-connect_or_spawn_daemon-3630)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316"></a>

#### `TuiClient::poll_server` — `private` ([L1316–L1616](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1316))

```rust,ignore
fn poll_server(&mut self)
```

- **What it does**: Drains queued events and updates state `poll server` on `TuiClient`; calls `TuiClient::poll_connection`, `TuiClient::poll_updater`, `TuiClient::poll_background_actions`, `TuiClient::refresh_configured_providers`.
- **Calls**: [`TuiClient::poll_connection`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_connection-1265), [`TuiClient::poll_updater`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_updater-1081), [`TuiClient::poll_background_actions`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_background_actions-1188), [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3872), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-504), [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-562)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017), [`[test] trace_command_toggles_compact_tool_output_and_events_update_nodes`](#fn-src-bin-hyprpilot-tui-rs-trace_command_toggles_compact_tool_output_and_events_update_nodes-10181), [`[test] scrolling_up_during_stream_keeps_scroll_position`](#fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-10430), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-10469), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-10811)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1618"></a>

#### `TuiClient::input_char_len` — `private` ([L1618–L1620](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1618))

```rust,ignore
fn input_char_len(&self) -> usize
```

- **What it does**: Executes `input char len` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1630), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1677), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1688), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1705), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1622"></a>

#### `TuiClient::byte_idx_at_char` — `private` ([L1622–L1628](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1622))

```rust,ignore
fn byte_idx_at_char(&self, char_idx: usize) -> usize
```

- **What it does**: Executes `byte idx at char` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1630), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1677), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1688), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1705)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1630"></a>

#### `TuiClient::insert_char_at_cursor` — `private` ([L1630–L1635](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1630))

```rust,ignore
fn insert_char_at_cursor(&mut self, c: char)
```

- **What it does**: Executes `insert char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1618), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1622)
- **Called by**: [`TuiClient::handle_paste`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1637), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1637"></a>

#### `TuiClient::handle_paste` — `private` ([L1637–L1675](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1637))

```rust,ignore
fn handle_paste(&mut self, pasted: &str)
```

- **What it does**: Dispatches and processes `handle paste` on `TuiClient`; calls `TuiClient::update_search_matches`, `TuiClient::insert_char_at_cursor`.
- **Calls**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3059), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1630)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1677"></a>

#### `TuiClient::delete_char_before_cursor` — `private` ([L1677–L1686](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1677))

```rust,ignore
fn delete_char_before_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char before cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1618), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1622)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1688"></a>

#### `TuiClient::delete_char_at_cursor` — `private` ([L1688–L1697](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1688))

```rust,ignore
fn delete_char_at_cursor(&mut self)
```

- **What it does**: Deletes persisted record for `delete char at cursor` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1618), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1622)
- **Called by**: [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1699"></a>

#### `TuiClient::clear_input` — `private` ([L1699–L1703](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1699))

```rust,ignore
fn clear_input(&mut self)
```

- **What it does**: Executes `clear input` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1705"></a>

#### `TuiClient::delete_prev_word` — `private` ([L1705–L1723](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1705))

```rust,ignore
fn delete_prev_word(&mut self)
```

- **What it does**: Deletes persisted record for `delete prev word` on `TuiClient`; calls `TuiClient::input_char_len`, `TuiClient::byte_idx_at_char`.
- **Calls**: [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1618), [`TuiClient::byte_idx_at_char`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-byte_idx_at_char-1622)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1725"></a>

#### `TuiClient::filtered_providers` — `private` ([L1725–L1738](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1725))

```rust,ignore
fn filtered_providers(&self) -> Vec<(String, String, String)>
```

- **What it does**: Executes `filtered providers` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1865), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-5145), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1740"></a>

#### `TuiClient::filtered_models` — `private` ([L1740–L1751](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1740))

```rust,ignore
fn filtered_models(&self) -> Vec<String>
```

- **What it does**: Executes `filtered models` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1865), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-5145), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1753"></a>

#### `TuiClient::filtered_history` — `private` ([L1753–L1770](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1753))

```rust,ignore
fn filtered_history(&self) -> Vec<WireConversation>
```

- **What it does**: Executes `filtered history` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1865), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-5145), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1772"></a>

#### `TuiClient::copy_text_to_clipboard` — `private` ([L1772–L1789](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1772))

```rust,ignore
fn copy_text_to_clipboard(&mut self, text: &str, notice: &str)
```

- **What it does**: Executes `copy text to clipboard` on `TuiClient`; calls `base64_encode`.
- **Calls**: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-719)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1865), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1998), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791"></a>

#### `TuiClient::trigger_mouse_action` — `private` ([L1791–L1863](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1791))

```rust,ignore
fn trigger_mouse_action(&mut self, action: MouseAction)
```

- **What it does**: Executes `trigger mouse action` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_api_keys_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3925), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3942), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3891), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1243), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2659), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3958), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2424), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1043)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1998), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1865"></a>

#### `TuiClient::handle_modal_mouse` — `private` ([L1865–L1996](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1865))

```rust,ignore
fn handle_modal_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle modal mouse` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::copy_text_to_clipboard`, `TuiClient::filtered_providers`, `TuiClient::filtered_models`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1772), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1725), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1740), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1753)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1998)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1998"></a>

#### `TuiClient::handle_mouse` — `private` ([L1998–L2422](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#1998))

```rust,ignore
fn handle_mouse(&mut self, me: MouseEvent)
```

- **What it does**: Dispatches and processes `handle mouse` on `TuiClient`; calls `TuiClient::handle_modal_mouse`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_preview_full_modal`, `TuiClient::trigger_mouse_action`.
- **Calls**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1865), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1772), [`TuiClient::open_preview_full_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-4006), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1243), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1247), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1252), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-9339)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2424"></a>

#### `TuiClient::open_copy_modal` — `private` ([L2424–L2449](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2424))

```rust,ignore
fn open_copy_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open copy modal` on `TuiClient`; calls `extract_copy_sections`.
- **Calls**: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-346)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451"></a>

#### `TuiClient::handle_key` — `private` ([L2451–L2657](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2451))

```rust,ignore
fn handle_key(&mut self, code: KeyCode, mods: KeyModifiers)
```

- **What it does**: Dispatches and processes `handle key` on `TuiClient`; calls `TuiClient::handle_modal_key`, `TuiClient::delete_prev_word`, `TuiClient::scroll_chat_down`, `TuiClient::clear_input`.
- **Calls**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071), [`TuiClient::delete_prev_word`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_prev_word-1705), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1252), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1699), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1247), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1618), [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1630), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1772), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3925), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3942), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3891), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3958), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3971), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2659), [`TuiClient::open_holo_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_holo_modal-4033), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3240), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1243), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2424), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-3032), [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-3143), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677), [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-9339)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017), [`[test] client_mirrors_idle_stream_and_allows_switching_chats`](#fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-10469), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-10532), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-10811), [`[test] holo_modal_opens_filters_navigates_and_renders_braille_canvas`](#fn-src-bin-hyprpilot-tui-rs-holo_modal_opens_filters_navigates_and_renders_braille_canvas-10912)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2659"></a>

#### `TuiClient::toggle_artifact_preview` — `private` ([L2659–L2675](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2659))

```rust,ignore
fn toggle_artifact_preview(&mut self)
```

- **What it does**: Toggles state for `toggle artifact preview` on `TuiClient`; calls `extract_artifacts`.
- **Calls**: [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-504)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677"></a>

#### `TuiClient::handle_insert_key` — `private` ([L2677–L2775](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2677))

```rust,ignore
fn handle_insert_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle insert key` on `TuiClient`; calls `TuiClient::open_provider_modal`, `TuiClient::open_model_modal`, `TuiClient::open_history_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3925), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3942), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3958), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1243), [`TuiClient::clear_input`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-clear_input-1699), [`TuiClient::input_char_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-input_char_len-1618), [`TuiClient::delete_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_at_cursor-1688), [`TuiClient::delete_char_before_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-delete_char_before_cursor-1677), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1247), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1252), [`TuiClient::insert_char_at_cursor`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-insert_char_at_cursor-1630)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-10532)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777"></a>

#### `TuiClient::handle_normal_key` — `private` ([L2777–L3030](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#2777))

```rust,ignore
fn handle_normal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle normal key` on `TuiClient`; calls `TuiClient::trigger_mouse_action`, `TuiClient::toggle_artifact_preview`, `TuiClient::copy_text_to_clipboard`, `TuiClient::open_copy_modal`.
- **Calls**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2659), [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1772), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2424), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1243), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3240), [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1252), [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1247), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-3126), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3942), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3925), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3958), [`key_matches`](#fn-src-bin-hyprpilot-tui-rs-key_matches-134)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-3032"></a>

#### `TuiClient::handle_search_key` — `private` ([L3032–L3057](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3032))

```rust,ignore
fn handle_search_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle search key` on `TuiClient`; calls `TuiClient::jump_to_match_idx`, `TuiClient::update_search_matches`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-3110), [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3059)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3059"></a>

#### `TuiClient::update_search_matches` — `private` ([L3059–L3108](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3059))

```rust,ignore
fn update_search_matches(&mut self)
```

- **What it does**: Executes `update search matches` on `TuiClient`; calls `render_styled_message`, `render_styled_message_with_anim`.
- **Calls**: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-9385), [`render_styled_message_with_anim`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9409)
- **Called by**: [`TuiClient::handle_paste`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1637), [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-3032)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-3110"></a>

#### `TuiClient::jump_to_match_idx` — `private` ([L3110–L3124](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3110))

```rust,ignore
fn jump_to_match_idx(&mut self, idx: usize)
```

- **What it does**: Executes `jump to match idx` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_search_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_search_key-3032), [`TuiClient::jump_search_match`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-3126)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_search_match-3126"></a>

#### `TuiClient::jump_search_match` — `private` ([L3126–L3141](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3126))

```rust,ignore
fn jump_search_match(&mut self, forward: bool)
```

- **What it does**: Executes `jump search match` on `TuiClient`; calls `TuiClient::jump_to_match_idx`.
- **Calls**: [`TuiClient::jump_to_match_idx`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-jump_to_match_idx-3110)
- **Called by**: [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-3143"></a>

#### `TuiClient::handle_command_key` — `private` ([L3143–L3161](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3143))

```rust,ignore
fn handle_command_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle command key` on `TuiClient`; calls `TuiClient::execute_vim_command`.
- **Calls**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-3165"></a>

#### `TuiClient::start_branch_edit` — `private` ([L3165–L3238](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3165))

```rust,ignore
fn start_branch_edit(&mut self, arg: &str)
```

- **What it does**: `:edit [N]`: loads your Nth prompt of this chat (1-based, default the last) into the input; Enter then resends it as a new branch, keeping the original chat intact.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3240"></a>

#### `TuiClient::regenerate_last` — `private` ([L3240–L3260](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3240))

```rust,ignore
fn regenerate_last(&mut self)
```

- **What it does**: Executes `regenerate last` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1243)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262"></a>

#### `TuiClient::execute_vim_command` — `private` ([L3262–L3870](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3262))

```rust,ignore
fn execute_vim_command(&mut self, raw: &str)
```

- **What it does**: Executes `execute vim command` on `TuiClient`; calls `TuiClient::send_cmd`, `AppConfig::ensure_telemetry_install_id`, `AppConfig::save`, `TuiClient::regenerate_last`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1243), [`AppConfig::ensure_telemetry_install_id`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-ensure_telemetry_install_id-605), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-585), [`TuiClient::regenerate_last`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-regenerate_last-3240), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3891), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1043), [`TuiClient::toggle_artifact_preview`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-toggle_artifact_preview-2659), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-3165), [`TuiClient::open_holo_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_holo_modal-4033), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3942), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3925), [`TuiClient::open_history_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3958), [`TuiClient::open_copy_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_copy_modal-2424), [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3971), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3985), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-522), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-395), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-399)
- **Called by**: [`TuiClient::handle_command_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_command_key-3143), [`[test] trace_command_toggles_compact_tool_output_and_events_update_nodes`](#fn-src-bin-hyprpilot-tui-rs-trace_command_toggles_compact_tool_output_and_events_update_nodes-10181), [`[test] edit_command_branches_from_the_chosen_prompt`](#fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-10532), [`[test] holo_modal_opens_filters_navigates_and_renders_braille_canvas`](#fn-src-bin-hyprpilot-tui-rs-holo_modal_opens_filters_navigates_and_renders_braille_canvas-10912)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3872"></a>

#### `TuiClient::refresh_configured_providers` — `private` ([L3872–L3882](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3872))

```rust,ignore
fn refresh_configured_providers(&mut self)
```

- **What it does**: Rebuilds/refreshes `refresh configured providers` on `TuiClient`; calls `ProviderProfile::is_configured`, `AppConfig::load`.
- **Calls**: [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-522)
- **Called by**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3925), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3884"></a>

#### `TuiClient::is_provider_configured` — `private` ([L3884–L3889](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3884))

```rust,ignore
fn is_provider_configured(&self, id: &str) -> bool
```

- **What it does**: Executes `is provider configured` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5655), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3891"></a>

#### `TuiClient::open_api_keys_modal` — `private` ([L3891–L3923](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3891))

```rust,ignore
fn open_api_keys_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open api keys modal` on `TuiClient`; calls `AuthMode::requires_token`, `ProviderProfile::masked_token`, `AppConfig::load`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`ProviderProfile::masked_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-masked_token-84), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-522)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3925"></a>

#### `TuiClient::open_provider_modal` — `private` ([L3925–L3940](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3925))

```rust,ignore
fn open_provider_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open provider modal` on `TuiClient`; calls `TuiClient::refresh_configured_providers`.
- **Calls**: [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3872)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3942"></a>

#### `TuiClient::open_model_modal` — `private` ([L3942–L3956](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3942))

```rust,ignore
fn open_model_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open model modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_history_modal-3958"></a>

#### `TuiClient::open_history_modal` — `private` ([L3958–L3969](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3958))

```rust,ignore
fn open_history_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open history modal` on `TuiClient`; calls `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1243)
- **Called by**: [`TuiClient::trigger_mouse_action`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-trigger_mouse_action-1791), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677), [`TuiClient::handle_normal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_normal_key-2777), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3971"></a>

#### `TuiClient::open_markdown_picker` — `private` ([L3971–L3983](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3971))

```rust,ignore
fn open_markdown_picker(&mut self)
```

- **What it does**: Opens modal/resource for `open markdown picker` on `TuiClient`; calls `discover_previewable_files`.
- **Calls**: [`discover_previewable_files`](#fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-9791)
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3985"></a>

#### `TuiClient::open_markdown_viewer` — `private` ([L3985–L4004](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#3985))

```rust,ignore
fn open_markdown_viewer(&mut self, path_str: &str)
```

- **What it does**: Opens modal/resource for `open markdown viewer` on `TuiClient`; calls `expand_user_path`, `load_preview_lines_for_tui`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`load_preview_lines_for_tui`](#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-9821)
- **Called by**: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262), [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-4006"></a>

#### `TuiClient::open_preview_full_modal` — `private` ([L4006–L4031](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4006))

```rust,ignore
fn open_preview_full_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open preview full modal` on `TuiClient`; calls `render_markdown_lines`, `html_to_readable_markdown`.
- **Calls**: [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1998)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-open_holo_modal-4033"></a>

#### `TuiClient::open_holo_modal` — `private` ([L4033–L4069](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4033))

```rust,ignore
fn open_holo_modal(&mut self)
```

- **What it does**: Opens modal/resource for `open holo modal` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071"></a>

#### `TuiClient::handle_modal_key` — `private` ([L4071–L5143](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#4071))

```rust,ignore
fn handle_modal_key(&mut self, code: KeyCode)
```

- **What it does**: Dispatches and processes `handle modal key` on `TuiClient`; calls `TuiClient::copy_text_to_clipboard`, `TuiClient::open_model_modal`, `TuiClient::open_provider_modal`, `TuiClient::send_cmd`.
- **Calls**: [`TuiClient::copy_text_to_clipboard`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-copy_text_to_clipboard-1772), [`TuiClient::open_model_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_model_modal-3942), [`TuiClient::open_provider_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_provider_modal-3925), [`TuiClient::send_cmd`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-send_cmd-1243), [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3985), [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-593), [`ProviderProfile::is_configured`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-is_configured-66), [`ProviderProfile::masked_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-providerprofile-masked_token-84), [`AppConfig::save`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-save-585), [`TuiClient::refresh_configured_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-refresh_configured_providers-3872), [`TuiClient::start_update_install`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_install-1059), [`TuiClient::start_update_check`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_update_check-1043), [`TuiClient::start_branch_edit`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-start_branch_edit-3165), [`TuiClient::modal_len`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-5145), [`TuiClient::modal_state_mut`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-5166), [`TuiClient::open_api_keys_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_api_keys_modal-3891), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1753), [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1725), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1740), [`AppConfig::load`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load-522), [`fetch_available_models`](../ai_and_preview/index.html#fn-src-ai-models-rs-fetch_available_models-14), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-399)
- **Called by**: [`TuiClient::handle_modal_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_mouse-1865), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_len-5145"></a>

#### `TuiClient::modal_len` — `private` ([L5145–L5164](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5145))

```rust,ignore
fn modal_len(&self) -> usize
```

- **What it does**: Executes `modal len` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1725), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1740), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1753)
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-modal_state_mut-5166"></a>

#### `TuiClient::modal_state_mut` — `private` ([L5166–L5185](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5166))

```rust,ignore
fn modal_state_mut(&mut self) -> Option<&mut ListState>
```

- **What it does**: Executes `modal state mut` on `TuiClient`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::handle_modal_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4071)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-5187"></a>

#### `TuiClient::render_history_sidebar` — `private` ([L5187–L5468](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5187))

```rust,ignore
fn render_history_sidebar(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render history sidebar` on `TuiClient`; calls `truncate_ellipsis`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-247)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5470"></a>

#### `TuiClient::render_preview_panel` — `private` ([L5470–L5653](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5470))

```rust,ignore
fn render_preview_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render preview panel` on `TuiClient`; calls `truncate_ellipsis`, `render_markdown_lines`, `html_to_readable_markdown`, `prewrap_lines`.
- **Calls**: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9301), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83)
- **Called by**: [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5655), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5655"></a>

#### `TuiClient::render_inspector_panel` — `private` ([L5655–L5959](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5655))

```rust,ignore
fn render_inspector_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect)
```

- **What it does**: Renders `render inspector panel` on `TuiClient`; calls `TuiClient::is_provider_configured`, `TuiClient::render_preview_panel`, `infer_model_specs`, `truncate_ellipsis`.
- **Calls**: [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3884), [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5470), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-573), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-107)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961"></a>

#### `TuiClient::render` — `private` ([L5961–L6902](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#5961))

```rust,ignore
fn render(&mut self, frame: &mut ratatui::Frame<'_>)
```

- **What it does**: Renders `render` on `TuiClient`; calls `TuiClient::render_preview_panel`, `TuiClient::render_history_sidebar`, `TuiClient::render_inspector_panel`, `TuiClient::is_provider_configured`.
- **Calls**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5470), [`TuiClient::render_history_sidebar`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_history_sidebar-5187), [`TuiClient::render_inspector_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5655), [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3884), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-9220), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-9385), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-504), [`extract_fenced_blocks`](#fn-src-bin-hyprpilot-tui-rs-extract_fenced_blocks-160), [`render_styled_message_with_anim`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9409), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-9187), [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-9148), [`render_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_scrollbar-107)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017), [`[test] render_narrow_and_wide_panes_keep_hitboxes_within_bounds`](#fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-10614), [`[test] all_modals_and_history_sidebar_render_with_valid_hitboxes`](#fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-10687), [`[test] tui_config_search_cursor_and_fenced_copy_work_accurately`](#fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-10811), [`[test] holo_modal_opens_filters_navigates_and_renders_braille_canvas`](#fn-src-bin-hyprpilot-tui-rs-holo_modal_opens_filters_navigates_and_renders_braille_canvas-10912)

<a id="fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904"></a>

#### `TuiClient::render_active_modal` — `private` ([L6904–L9145](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#6904))

```rust,ignore
fn render_active_modal(&mut self, frame: &mut ratatui::Frame<'_>, active_modal: &mut Modal)
```

- **What it does**: Renders `render active modal` on `TuiClient`; calls `TuiClient::filtered_providers`, `TuiClient::is_provider_configured`, `TuiClient::filtered_models`, `TuiClient::filtered_history`.
- **Calls**: [`TuiClient::filtered_providers`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_providers-1725), [`TuiClient::is_provider_configured`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-is_provider_configured-3884), [`TuiClient::filtered_models`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_models-1740), [`TuiClient::filtered_history`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-filtered_history-1753), [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-9719), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-189), [`tui_config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-tui_config_path-399), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9301), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-247), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-9672), [`classify_model_tier`](../ai_and_preview/index.html#fn-src-ai-models-rs-classify_model_tier-427), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-573), [`config_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-config_path-395), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-9312)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_range-9148"></a>

#### `highlight_line_range` — `private` ([L9148–L9185](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9148))

```rust,ignore
fn highlight_line_range(line: &mut Line<'static>, lo: usize, hi: usize, bg: Color)
```

- **What it does**: Executes `highlight line range`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961), [`highlight_line_substring`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-9187)

<a id="fn-src-bin-hyprpilot-tui-rs-highlight_line_substring-9187"></a>

#### `highlight_line_substring` — `private` ([L9187–L9218](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9187))

```rust,ignore
fn highlight_line_substring(line: &mut Line<'static>, query: &str, bg: Color)
```

- **What it does**: Executes `highlight line substring`; calls `highlight_line_range`.
- **Calls**: [`highlight_line_range`](#fn-src-bin-hyprpilot-tui-rs-highlight_line_range-9148)
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961)

<a id="fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-9220"></a>

#### `wrap_styled_line_preserving_prefix` — `private` ([L9220–L9297](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9220))

```rust,ignore
fn wrap_styled_line_preserving_prefix( line: Line<'static>, prefix_spans_count: usize, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Executes `wrap styled line preserving prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9301), [`render_styled_message_with_anim`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9409), [`[test] long_prompt_wraps_vertically_without_overflowing`](#fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-10278)

<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9301"></a>

#### `prewrap_lines` — `private` ([L9301–L9309](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9301))

```rust,ignore
fn prewrap_lines(lines: Vec<Line<'static>>, width: usize) -> Vec<Line<'static>>
```

- **What it does**: Wraps every line to `width` columns up front so `lines.len()` equals the rendered row count (scroll limits computed from it then match what a wrapping `Paragraph` displays).
- **Calls**: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-9220)
- **Called by**: [`TuiClient::render_preview_panel`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5470), [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-9312), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-9925), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-10605)

<a id="fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-9312"></a>

#### `wrapped_row_count` — `private` ([L9312–L9321](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9312))

```rust,ignore
fn wrapped_row_count(text: &str, width: usize) -> usize
```

- **What it does**: Rows `text` occupies when word-wrapped to `width` columns.
- **Calls**: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9301)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904), [`[test] prewrap_counts_wrapped_rows_for_scroll_limits`](#fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-10605)

<a id="fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-9323"></a>

#### `strip_transcript_row_prefix` — `private` ([L9323–L9337](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9323))

```rust,ignore
fn strip_transcript_row_prefix(row: &str) -> &str
```

- **What it does**: Executes `strip transcript row prefix`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-9339)

<a id="fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-9339"></a>

#### `extract_pane_selection` — `private` ([L9339–L9383](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9339))

```rust,ignore
fn extract_pane_selection( rows: &[String], anchor: (usize, usize), cursor: (usize, usize), ) -> String
```

- **What it does**: Extracts structured items from `extract pane selection`; calls `strip_transcript_row_prefix`.
- **Calls**: [`strip_transcript_row_prefix`](#fn-src-bin-hyprpilot-tui-rs-strip_transcript_row_prefix-9323)
- **Called by**: [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1998), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`[test] pane_selection_strips_borders_and_clamps_to_chat`](#fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-10264)

<a id="fn-src-bin-hyprpilot-tui-rs-render_styled_message-9385"></a>

#### `render_styled_message` — `private` ([L9385–L9406](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9385))

```rust,ignore
fn render_styled_message( out: &mut Vec<Line<'static>>, role: &str, content: &str, model_name: &str, is_streaming: bool, max_width: usize, stats: Option<&ResponseStats>, compact_tool_cards: bool, )
```

- **What it does**: Renders `render styled message`; calls `render_styled_message_with_anim`.
- **Calls**: [`render_styled_message_with_anim`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9409)
- **Called by**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3059), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961), [`[test] markdown_and_code_render_without_panicking`](#fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-10165), [`[test] wrap_preserves_border_prefix_and_styles`](#fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-10240)

<a id="fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9409"></a>

#### `render_styled_message_with_anim` — `private` ([L9409–L9670](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9409))

```rust,ignore
fn render_styled_message_with_anim( out: &mut Vec<Line<'static>>, role: &str, content: &str, model_name: &str, is_streaming: bool, max_width: usize, stats: Option<&ResponseStats>, compact_tool_cards: bool, anim_tick: Option<usize>, )
```

- **What it does**: Renders `render styled message with anim`; calls `ResponseStats::format_compact`, `truncate_ellipsis`, `wrap_styled_line_preserving_prefix`, `classify_friendly_error`.
- **Calls**: [`ResponseStats::format_compact`](../ai_and_preview/index.html#fn-src-ai-mod-rs-responsestats-format_compact-88), [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-9220), [`classify_friendly_error`](../ai_and_preview/index.html#fn-src-ai-mod-rs-classify_friendly_error-424), [`render_markdown_lines_with_trace_anim`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_with_trace_anim-74), [`render_markdown_lines_cached_with_options`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines_cached_with_options-24)
- **Called by**: [`TuiClient::update_search_matches`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-update_search_matches-3059), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961), [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-9385)

<a id="fn-src-bin-hyprpilot-tui-rs-render_modal_list-9672"></a>

#### `render_modal_list` — `private` ([L9672–L9717](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9672))

```rust,ignore
fn render_modal_list( frame: &mut ratatui::Frame<'_>, title: &str, items: Vec<ListItem<'_>>, state: &mut ListState, chips: &[(&str, &str)], ) -> Rect
```

- **What it does**: Renders `render modal list`; calls `centered_rect`, `render_modal_shell`, `render_inner_scrollbar`, `render_modal_footer`.
- **Calls**: [`centered_rect`](#fn-src-bin-hyprpilot-tui-rs-centered_rect-9719), [`render_modal_shell`](#fn-src-bin-hyprpilot-tui-rs-render_modal_shell-189), [`render_inner_scrollbar`](#fn-src-bin-hyprpilot-tui-rs-render_inner_scrollbar-83), [`render_modal_footer`](#fn-src-bin-hyprpilot-tui-rs-render_modal_footer-247)
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904)

<a id="fn-src-bin-hyprpilot-tui-rs-centered_rect-9719"></a>

#### `centered_rect` — `private` ([L9719–L9736](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9719))

```rust,ignore
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect
```

- **What it does**: Executes `centered rect`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_active_modal`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-6904), [`render_modal_list`](#fn-src-bin-hyprpilot-tui-rs-render_modal_list-9672)

<a id="fn-src-bin-hyprpilot-tui-rs-run_oneshot-9738"></a>

#### `run_oneshot` — `private` ([L9738–L9789](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9738))

```rust,ignore
fn run_oneshot(prompt: String) -> Result<()>
```

- **What it does**: Executes `run oneshot`; calls `AppConfig::active_provider`, `HistoryDb::create_conversation`, `HistoryDb::add_message`, `AppConfig::effective_system_prompt`.
- **Calls**: [`AppConfig::active_provider`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-active_provider-593), [`HistoryDb::create_conversation`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-create_conversation-173), [`HistoryDb::add_message`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-add_message-240), [`AppConfig::effective_system_prompt`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-effective_system_prompt-600), [`AppConfig::load_or_recover`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-appconfig-load_or_recover-575), [`HistoryDb::open_default`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-historydb-open_default-36), [`derive_title_from_prompt`](../storage_and_hyprland/index.html#fn-src-storage-db-rs-derive_title_from_prompt-645), [`stream_chat`](../ai_and_preview/index.html#fn-src-ai-mod-rs-stream_chat-133)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017)

<a id="fn-src-bin-hyprpilot-tui-rs-discover_previewable_files-9791"></a>

#### `discover_previewable_files` — `private` ([L9791–L9819](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9791))

```rust,ignore
fn discover_previewable_files() -> Vec<String>
```

- **What it does**: Executes `discover previewable files`.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_markdown_picker`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_picker-3971)

<a id="fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-9821"></a>

#### `load_preview_lines_for_tui` — `private` ([L9821–L9850](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9821))

```rust,ignore
fn load_preview_lines_for_tui(path: &std::path::Path, width: usize) -> Result<Vec<Line<'static>>>
```

- **What it does**: Loads persisted data for `load preview lines for tui`; calls `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`, `extract_pdf_text`.
- **Calls**: [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-56), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-171), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57)
- **Called by**: [`TuiClient::open_markdown_viewer`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-3985)

<a id="fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-9852"></a>

#### `read_stdin_or_path_markdown` — `private` ([L9852–L9883](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9852))

```rust,ignore
fn read_stdin_or_path_markdown(target: &str) -> Result<String>
```

- **What it does**: Executes `read stdin or path markdown`; calls `expand_user_path`, `detect_preview_kind`, `html_to_readable_markdown`, `inspect_pdf`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`html_to_readable_markdown`](../ai_and_preview/index.html#fn-src-preview-rs-html_to_readable_markdown-219), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-56), [`extract_pdf_text`](../ai_and_preview/index.html#fn-src-preview-rs-extract_pdf_text-171)
- **Called by**: [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-9885), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-9925)

<a id="fn-src-bin-hyprpilot-tui-rs-render_file_stdout-9885"></a>

#### `render_file_stdout` — `private` ([L9885–L9893](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9885))

```rust,ignore
fn render_file_stdout(target: &str) -> Result<()>
```

- **What it does**: Renders `render file stdout`; calls `read_stdin_or_path_markdown`, `render_markdown_ansi`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-9852), [`render_markdown_ansi`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_ansi-146)
- **Called by**: [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-9895), [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017)

<a id="fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-9895"></a>

#### `preview_file_terminal` — `private` ([L9895–L9923](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9895))

```rust,ignore
fn preview_file_terminal(target: &str) -> Result<()>
```

- **What it does**: Executes `preview file terminal`; calls `expand_user_path`, `detect_preview_kind`, `inspect_pdf`, `state_dir`.
- **Calls**: [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`detect_preview_kind`](../ai_and_preview/index.html#fn-src-preview-rs-detect_preview_kind-24), [`inspect_pdf`](../ai_and_preview/index.html#fn-src-preview-rs-inspect_pdf-56), [`state_dir`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-state_dir-350), [`render_pdf_page_png`](../ai_and_preview/index.html#fn-src-preview-rs-render_pdf_page_png-92), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-9885)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017)

<a id="fn-src-bin-hyprpilot-tui-rs-run_file_viewer-9925"></a>

#### `run_file_viewer` — `private` ([L9925–L9979](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9925))

```rust,ignore
fn run_file_viewer(target: &str) -> Result<()>
```

- **What it does**: Executes `run file viewer`; calls `read_stdin_or_path_markdown`, `TerminalGuard::enter`, `prewrap_lines`, `render_markdown_lines`.
- **Calls**: [`read_stdin_or_path_markdown`](#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-9852), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-757), [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9301), [`render_markdown_lines`](../ai_and_preview/index.html#fn-src-markdown-rs-render_markdown_lines-57)
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017)

<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-9986"></a>

#### `oneshot_prompt_from_args` — `private` ([L9986–L10015](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#9986))

```rust,ignore
fn oneshot_prompt_from_args(args: &[String]) -> std::result::Result<String, String>
```

- **What it does**: Validates CLI arguments that fall through to one-shot prompt mode and returns the prompt. Without this, a mistyped flag (`--verison`) or a missing file (`notes.md`) would be sent to the AI provider as a prompt and saved to history. Anything starting with `-` is rejected unless the user separates the prompt with `--`.
- **Calls**: *none (leaf)*
- **Called by**: [`src/bin/hyprpilot-tui.rs::main`](#fn-src-bin-hyprpilot-tui-rs-main-10017), [`[test] oneshot_args_reject_unknown_flags_and_missing_files`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-10121), [`[test] oneshot_args_accept_plain_prompts_and_double_dash`](#fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-10130)

<a id="fn-src-bin-hyprpilot-tui-rs-main-10017"></a>

#### `main` — `private` ([L10017–L10110](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10017))

```rust,ignore
fn main() -> Result<()>
```

- **What it does**: Executes `main`; calls `TuiClient::poll_server`, `TuiClient::render`, `TuiClient::handle_key`, `TuiClient::handle_mouse`.
- **Calls**: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_mouse`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_mouse-1998), [`TuiClient::handle_paste`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_paste-1637), [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-833), [`daemon_socket_path`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-daemon_socket_path-389), [`render_file_stdout`](#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-9885), [`preview_file_terminal`](#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-9895), [`run_file_viewer`](#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-9925), [`expand_user_path`](../ai_and_preview/index.html#fn-src-preview-rs-expand_user_path-40), [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-9986), [`run_oneshot`](#fn-src-bin-hyprpilot-tui-rs-run_oneshot-9738), [`TuiClient::connect`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-connect-905), [`TerminalGuard::enter`](#fn-src-bin-hyprpilot-tui-rs-terminalguard-enter-757), [`stop_running_daemon_for_upgrade`](../daemon/index.html#fn-src-daemon-rs-stop_running_daemon_for_upgrade-3784)
- **Called by**: *entry point / closure / external*

### Unit / Integration Tests

<a id="fn-src-bin-hyprpilot-tui-rs-argv-10116"></a>
- **`argv`** ([L10116–L10118](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10116)) — Automated test verifying: argv. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_reject_unknown_flags_and_missing_files-10121"></a>
- **`oneshot_args_reject_unknown_flags_and_missing_files`** ([L10121–L10127](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10121)) — Automated test verifying: oneshot args reject unknown flags and missing files. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-9986)
<a id="fn-src-bin-hyprpilot-tui-rs-oneshot_args_accept_plain_prompts_and_double_dash-10130"></a>
- **`oneshot_args_accept_plain_prompts_and_double_dash`** ([L10130–L10147](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10130)) — Automated test verifying: oneshot args accept plain prompts and double dash. Exercises: [`oneshot_prompt_from_args`](#fn-src-bin-hyprpilot-tui-rs-oneshot_prompt_from_args-9986)
<a id="fn-src-bin-hyprpilot-tui-rs-word_delete_removes_last_word_cleanly-10150"></a>
- **`word_delete_removes_last_word_cleanly`** ([L10150–L10162](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10150)) — Automated test verifying: word delete removes last word cleanly. Exercises: *self-contained*
<a id="fn-src-bin-hyprpilot-tui-rs-markdown_and_code_render_without_panicking-10165"></a>
- **`markdown_and_code_render_without_panicking`** ([L10165–L10178](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10165)) — Automated test verifying: markdown and code render without panicking. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-9385)
<a id="fn-src-bin-hyprpilot-tui-rs-trace_command_toggles_compact_tool_output_and_events_update_nodes-10181"></a>
- **`trace_command_toggles_compact_tool_output_and_events_update_nodes`** ([L10181–L10203](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10181)) — Automated test verifying: trace command toggles compact tool output and events update nodes. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_clean_copy_sections_without_tui_borders-10206"></a>
- **`extracts_clean_copy_sections_without_tui_borders`** ([L10206–L10217](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10206)) — Automated test verifying: extracts clean copy sections without tui borders. Exercises: [`extract_copy_sections`](#fn-src-bin-hyprpilot-tui-rs-extract_copy_sections-346)
<a id="fn-src-bin-hyprpilot-tui-rs-extracts_markdown_artifacts_and_infers_model_specs-10220"></a>
- **`extracts_markdown_artifacts_and_infers_model_specs`** ([L10220–L10237](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10220)) — Automated test verifying: extracts markdown artifacts and infers model specs. Exercises: [`has_rich_md_artifact`](#fn-src-bin-hyprpilot-tui-rs-has_rich_md_artifact-562), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-504), [`infer_model_specs`](#fn-src-bin-hyprpilot-tui-rs-infer_model_specs-573)
<a id="fn-src-bin-hyprpilot-tui-rs-wrap_preserves_border_prefix_and_styles-10240"></a>
- **`wrap_preserves_border_prefix_and_styles`** ([L10240–L10261](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10240)) — Automated test verifying: wrap preserves border prefix and styles. Exercises: [`render_styled_message`](#fn-src-bin-hyprpilot-tui-rs-render_styled_message-9385)
<a id="fn-src-bin-hyprpilot-tui-rs-pane_selection_strips_borders_and_clamps_to_chat-10264"></a>
- **`pane_selection_strips_borders_and_clamps_to_chat`** ([L10264–L10275](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10264)) — Automated test verifying: pane selection strips borders and clamps to chat. Exercises: [`extract_pane_selection`](#fn-src-bin-hyprpilot-tui-rs-extract_pane_selection-9339)
<a id="fn-src-bin-hyprpilot-tui-rs-long_prompt_wraps_vertically_without_overflowing-10278"></a>
- **`long_prompt_wraps_vertically_without_overflowing`** ([L10278–L10292](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10278)) — Automated test verifying: long prompt wraps vertically without overflowing. Exercises: [`wrap_styled_line_preserving_prefix`](#fn-src-bin-hyprpilot-tui-rs-wrap_styled_line_preserving_prefix-9220)
<a id="fn-src-bin-hyprpilot-tui-rs-make_test_client-10294"></a>
- **`make_test_client`** ([L10294–L10427](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10294)) — Automated test verifying: make test client. Exercises: [`DaemonHandle::from_sender`](../daemon/index.html#fn-src-daemon-rs-daemonhandle-from_sender-3597)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_up_during_stream_keeps_scroll_position-10430"></a>
- **`scrolling_up_during_stream_keeps_scroll_position`** ([L10430–L10450](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10430)) — Automated test verifying: scrolling up during stream keeps scroll position. Exercises: [`TuiClient::scroll_chat_up`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_up-1247), [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316)
<a id="fn-src-bin-hyprpilot-tui-rs-scrolling_down_to_bottom_re_enables_auto_scroll-10453"></a>
- **`scrolling_down_to_bottom_re_enables_auto_scroll`** ([L10453–L10466](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10453)) — Automated test verifying: scrolling down to bottom re enables auto scroll. Exercises: [`TuiClient::scroll_chat_down`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-scroll_chat_down-1252)
<a id="fn-src-bin-hyprpilot-tui-rs-client_mirrors_idle_stream_and_allows_switching_chats-10469"></a>
- **`client_mirrors_idle_stream_and_allows_switching_chats`** ([L10469–L10518](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10469)) — Automated test verifying: client mirrors idle stream and allows switching chats. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451)
<a id="fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis_handles_bounds_and_unicode-10521"></a>
- **`truncate_ellipsis_handles_bounds_and_unicode`** ([L10521–L10529](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10521)) — Automated test verifying: truncate ellipsis handles bounds and unicode. Exercises: [`truncate_ellipsis`](#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70)
<a id="fn-src-bin-hyprpilot-tui-rs-edit_command_branches_from_the_chosen_prompt-10532"></a>
- **`edit_command_branches_from_the_chosen_prompt`** ([L10532–L10593](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10532)) — Automated test verifying: edit command branches from the chosen prompt. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451), [`TuiClient::handle_insert_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_insert_key-2677)
<a id="fn-src-bin-hyprpilot-tui-rs-base64_matches_rfc4648_vectors-10596"></a>
- **`base64_matches_rfc4648_vectors`** ([L10596–L10602](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10596)) — Automated test verifying: base64 matches rfc4648 vectors. Exercises: [`base64_encode`](#fn-src-bin-hyprpilot-tui-rs-base64_encode-719)
<a id="fn-src-bin-hyprpilot-tui-rs-prewrap_counts_wrapped_rows_for_scroll_limits-10605"></a>
- **`prewrap_counts_wrapped_rows_for_scroll_limits`** ([L10605–L10611](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10605)) — Automated test verifying: prewrap counts wrapped rows for scroll limits. Exercises: [`prewrap_lines`](#fn-src-bin-hyprpilot-tui-rs-prewrap_lines-9301), [`wrapped_row_count`](#fn-src-bin-hyprpilot-tui-rs-wrapped_row_count-9312)
<a id="fn-src-bin-hyprpilot-tui-rs-render_narrow_and_wide_panes_keep_hitboxes_within_bounds-10614"></a>
- **`render_narrow_and_wide_panes_keep_hitboxes_within_bounds`** ([L10614–L10684](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10614)) — Automated test verifying: render narrow and wide panes keep hitboxes within bounds. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961), [`extract_artifacts`](#fn-src-bin-hyprpilot-tui-rs-extract_artifacts-504)
<a id="fn-src-bin-hyprpilot-tui-rs-all_modals_and_history_sidebar_render_with_valid_hitboxes-10687"></a>
- **`all_modals_and_history_sidebar_render_with_valid_hitboxes`** ([L10687–L10808](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10687)) — Automated test verifying: all modals and history sidebar render with valid hitboxes. Exercises: [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961)
<a id="fn-src-bin-hyprpilot-tui-rs-tui_config_search_cursor_and_fenced_copy_work_accurately-10811"></a>
- **`tui_config_search_cursor_and_fenced_copy_work_accurately`** ([L10811–L10909](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10811)) — Automated test verifying: tui config search cursor and fenced copy work accurately. Exercises: [`TuiClient::poll_server`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-poll_server-1316), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451)
<a id="fn-src-bin-hyprpilot-tui-rs-holo_modal_opens_filters_navigates_and_renders_braille_canvas-10912"></a>
- **`holo_modal_opens_filters_navigates_and_renders_braille_canvas`** ([L10912–L10988](../../../../src/hyprpilot_tui/hyprpilot-tui.rs.html#10912)) — Automated test verifying: holo modal opens filters navigates and renders braille canvas. Exercises: [`TuiClient::execute_vim_command`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3262), [`TuiClient::render`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-5961), [`TuiClient::handle_key`](#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_key-2451)

# Code Reference: AI Streaming, Telemetry, Markdown & Preview Engines

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/ai/mod.rs`](#file-src-ai-mod-rs) ([src](../../../../src/hyprpilot/ai/mod.rs.html)) | 211 | 3 | 6 | 0 |
| [`src/ai/openai_compat.rs`](#file-src-ai-openai_compat-rs) ([src](../../../../src/hyprpilot/ai/openai_compat.rs.html)) | 94 | 0 | 3 | 1 |
| [`src/ai/anthropic.rs`](#file-src-ai-anthropic-rs) ([src](../../../../src/hyprpilot/ai/anthropic.rs.html)) | 132 | 0 | 3 | 1 |
| [`src/ai/gemini.rs`](#file-src-ai-gemini-rs) ([src](../../../../src/hyprpilot/ai/gemini.rs.html)) | 115 | 0 | 3 | 1 |
| [`src/ai/models.rs`](#file-src-ai-models-rs) ([src](../../../../src/hyprpilot/ai/models.rs.html)) | 326 | 2 | 7 | 3 |
| [`src/preview.rs`](#file-src-preview-rs) ([src](../../../../src/hyprpilot/preview.rs.html)) | 230 | 2 | 8 | 3 |
| [`src/markdown.rs`](#file-src-markdown-rs) ([src](../../../../src/hyprpilot/markdown.rs.html)) | 655 | 2 | 19 | 2 |

<a id="file-src-ai-mod-rs"></a>

## File: `src/ai/mod.rs` (211 lines) — [View Full Source](../../../../src/hyprpilot/ai/mod.rs.html)

> Streaming AI provider clients, model discovery, and SSE token/latency telemetry.

### Data Structures, Enums & Constants

- **`struct AiMessage`** (`pub`, [L18–L21](../../../../src/hyprpilot/ai/mod.rs.html#18))
  - *Fields*: `role: String`, `content: String`
- **`struct ResponseStats`** (`pub`, [L24–L35](../../../../src/hyprpilot/ai/mod.rs.html#24))
  - *Fields*: `input_tokens: Option<u64>`, `output_tokens: Option<u64>`, `total_tokens: Option<u64>`, `duration_ms: u64`, `finish_reason: Option<String>`
- **`enum StreamEvent`** (`pub`, [L80–L85](../../../../src/hyprpilot/ai/mod.rs.html#80))
  - *Variants*: `Delta`, `Stats`, `Done`, `Error`

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-mod-rs-responsestats-merge-38"></a>

#### `ResponseStats::merge` — `pub` ([L38–L56](../../../../src/hyprpilot/ai/mod.rs.html#38))

```rust,ignore
pub fn merge(&mut self, other: ResponseStats)
```

- **What it does**: Executes `merge` on `ResponseStats`.
- **Calls**: *none (leaf)*
- **Called by**: [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-149)

<a id="fn-src-ai-mod-rs-responsestats-format_compact-58"></a>

#### `ResponseStats::format_compact` — `pub` ([L58–L76](../../../../src/hyprpilot/ai/mod.rs.html#58))

```rust,ignore
pub fn format_compact(&self) -> String
```

- **What it does**: Executes `format compact` on `ResponseStats`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-978), [`render_styled_message`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-render_styled_message-4176)

<a id="fn-src-ai-mod-rs-stream_chat-87"></a>

#### `stream_chat` — `pub` ([L87–L118](../../../../src/hyprpilot/ai/mod.rs.html#87))

```rust,ignore
pub async fn stream_chat( client: reqwest::Client, provider: ProviderProfile, system_prompt: Option<String>, messages: Vec<AiMessage>, tx: mpsc::UnboundedSender<StreamEvent>, )
```

- **What it does**: Executes `stream chat`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-978), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-4304), [`[test] openai_models_discovery_and_sse_streaming_end_to_end`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-54), [`[test] gemini_and_anthropic_sse_streaming_end_to_end`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-gemini_and_anthropic_sse_streaming_end_to_end-125)

<a id="fn-src-ai-mod-rs-build_common_headers-120"></a>

#### `build_common_headers` — `pub` ([L120–L147](../../../../src/hyprpilot/ai/mod.rs.html#120))

```rust,ignore
pub fn build_common_headers(provider: &ProviderProfile) -> Result<HeaderMap>
```

- **What it does**: Constructs and wires `build common headers`.
- **Calls**: *none (leaf)*
- **Called by**: [`stream`](#fn-src-ai-gemini-rs-stream-9), [`fetch_available_models`](#fn-src-ai-models-rs-fetch_available_models-14)

<a id="fn-src-ai-mod-rs-consume_sse_stream_with_stats-149"></a>

#### `consume_sse_stream_with_stats` — `pub` ([L149–L198](../../../../src/hyprpilot/ai/mod.rs.html#149))

```rust,ignore
pub async fn consume_sse_stream_with_stats<F>( resp: reqwest::Response, tx: &mpsc::UnboundedSender<StreamEvent>, mut parse_data: F, ) -> Result<ResponseStats> where F: FnMut(&str) -> Result<(Option<String>, Option<ResponseStats>)>,
```

- **What it does**: Executes `consume sse stream with stats`; calls `ResponseStats::merge`.
- **Calls**: [`ResponseStats::merge`](#fn-src-ai-mod-rs-responsestats-merge-38)
- **Called by**: [`consume_sse_stream`](#fn-src-ai-mod-rs-consume_sse_stream-200), [`stream`](#fn-src-ai-gemini-rs-stream-9)

<a id="fn-src-ai-mod-rs-consume_sse_stream-200"></a>

#### `consume_sse_stream` — `pub` ([L200–L211](../../../../src/hyprpilot/ai/mod.rs.html#200))

```rust,ignore
pub async fn consume_sse_stream<F>( resp: reqwest::Response, tx: &mpsc::UnboundedSender<StreamEvent>, mut parse_data: F, ) -> Result<()> where F: FnMut(&str) -> Result<Option<String>>,
```

- **What it does**: Executes `consume sse stream`; calls `consume_sse_stream_with_stats`.
- **Calls**: [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-149)
- **Called by**: *entry point / closure / external*

<a id="file-src-ai-openai_compat-rs"></a>

## File: `src/ai/openai_compat.rs` (94 lines) — [View Full Source](../../../../src/hyprpilot/ai/openai_compat.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-openai_compat-rs-stream-8"></a>

#### `stream` — `pub` ([L8–L54](../../../../src/hyprpilot/ai/openai_compat.rs.html#8))

```rust,ignore
pub async fn stream( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream`; calls `build_common_headers`, `consume_sse_stream_with_stats`.
- **Calls**: [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-120), [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-149)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-openai_compat-rs-extract_openai_chunk-56"></a>

#### `extract_openai_chunk` — `pub` ([L56–L79](../../../../src/hyprpilot/ai/openai_compat.rs.html#56))

```rust,ignore
pub fn extract_openai_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)>
```

- **What it does**: Extracts structured items from `extract openai chunk`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_openai_delta`](#fn-src-ai-openai_compat-rs-extract_openai_delta-81)

<a id="fn-src-ai-openai_compat-rs-extract_openai_delta-81"></a>

#### `extract_openai_delta` — `pub` ([L81–L83](../../../../src/hyprpilot/ai/openai_compat.rs.html#81))

```rust,ignore
pub fn extract_openai_delta(payload: &str) -> Result<Option<String>>
```

- **What it does**: Extracts structured items from `extract openai delta`; calls `extract_openai_chunk`.
- **Calls**: [`extract_openai_chunk`](#fn-src-ai-openai_compat-rs-extract_openai_chunk-56)
- **Called by**: [`[test] parses_openai_sse_chunk`](#fn-src-ai-openai_compat-rs-parses_openai_sse_chunk-90)

### Unit / Integration Tests

<a id="fn-src-ai-openai_compat-rs-parses_openai_sse_chunk-90"></a>
- **`parses_openai_sse_chunk`** ([L90–L93](../../../../src/hyprpilot/ai/openai_compat.rs.html#90)) — Automated test verifying: parses openai sse chunk. Exercises: [`extract_openai_delta`](#fn-src-ai-openai_compat-rs-extract_openai_delta-81)

<a id="file-src-ai-anthropic-rs"></a>

## File: `src/ai/anthropic.rs` (132 lines) — [View Full Source](../../../../src/hyprpilot/ai/anthropic.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-anthropic-rs-stream-9"></a>

#### `stream` — `pub` ([L9–L75](../../../../src/hyprpilot/ai/anthropic.rs.html#9))

```rust,ignore
pub async fn stream( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream`; calls `build_common_headers`, `consume_sse_stream_with_stats`.
- **Calls**: [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-120), [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-149)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-anthropic-rs-extract_anthropic_chunk-77"></a>

#### `extract_anthropic_chunk` — `pub` ([L77–L114](../../../../src/hyprpilot/ai/anthropic.rs.html#77))

```rust,ignore
pub fn extract_anthropic_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)>
```

- **What it does**: Extracts structured items from `extract anthropic chunk`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_anthropic_delta`](#fn-src-ai-anthropic-rs-extract_anthropic_delta-116)

<a id="fn-src-ai-anthropic-rs-extract_anthropic_delta-116"></a>

#### `extract_anthropic_delta` — `pub` ([L116–L118](../../../../src/hyprpilot/ai/anthropic.rs.html#116))

```rust,ignore
pub fn extract_anthropic_delta(payload: &str) -> Result<Option<String>>
```

- **What it does**: Extracts structured items from `extract anthropic delta`; calls `extract_anthropic_chunk`.
- **Calls**: [`extract_anthropic_chunk`](#fn-src-ai-anthropic-rs-extract_anthropic_chunk-77)
- **Called by**: [`[test] parses_anthropic_delta`](#fn-src-ai-anthropic-rs-parses_anthropic_delta-125)

### Unit / Integration Tests

<a id="fn-src-ai-anthropic-rs-parses_anthropic_delta-125"></a>
- **`parses_anthropic_delta`** ([L125–L131](../../../../src/hyprpilot/ai/anthropic.rs.html#125)) — Automated test verifying: parses anthropic delta. Exercises: [`extract_anthropic_delta`](#fn-src-ai-anthropic-rs-extract_anthropic_delta-116)

<a id="file-src-ai-gemini-rs"></a>

## File: `src/ai/gemini.rs` (115 lines) — [View Full Source](../../../../src/hyprpilot/ai/gemini.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-gemini-rs-stream-9"></a>

#### `stream` — `pub` ([L9–L72](../../../../src/hyprpilot/ai/gemini.rs.html#9))

```rust,ignore
pub async fn stream( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream`; calls `build_common_headers`, `consume_sse_stream_with_stats`.
- **Calls**: [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-120), [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-149)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-gemini-rs-extract_gemini_chunk-74"></a>

#### `extract_gemini_chunk` — `pub` ([L74–L97](../../../../src/hyprpilot/ai/gemini.rs.html#74))

```rust,ignore
pub fn extract_gemini_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)>
```

- **What it does**: Extracts structured items from `extract gemini chunk`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_gemini_delta`](#fn-src-ai-gemini-rs-extract_gemini_delta-99)

<a id="fn-src-ai-gemini-rs-extract_gemini_delta-99"></a>

#### `extract_gemini_delta` — `pub` ([L99–L101](../../../../src/hyprpilot/ai/gemini.rs.html#99))

```rust,ignore
pub fn extract_gemini_delta(payload: &str) -> Result<Option<String>>
```

- **What it does**: Extracts structured items from `extract gemini delta`; calls `extract_gemini_chunk`.
- **Calls**: [`extract_gemini_chunk`](#fn-src-ai-gemini-rs-extract_gemini_chunk-74)
- **Called by**: [`[test] parses_gemini_delta`](#fn-src-ai-gemini-rs-parses_gemini_delta-108)

### Unit / Integration Tests

<a id="fn-src-ai-gemini-rs-parses_gemini_delta-108"></a>
- **`parses_gemini_delta`** ([L108–L114](../../../../src/hyprpilot/ai/gemini.rs.html#108)) — Automated test verifying: parses gemini delta. Exercises: [`extract_gemini_delta`](#fn-src-ai-gemini-rs-extract_gemini_delta-99)

<a id="file-src-ai-models-rs"></a>

## File: `src/ai/models.rs` (326 lines) — [View Full Source](../../../../src/hyprpilot/ai/models.rs.html)

### Data Structures, Enums & Constants

- **`struct FetchedModels`** (`pub`, [L9–L12](../../../../src/hyprpilot/ai/models.rs.html#9))
  - *Fields*: `models: Vec<String>`, `recommended: Option<String>`
- **`struct ModelCandidate`** (`private`, [L104–L107](../../../../src/hyprpilot/ai/models.rs.html#104))
  - *Fields*: `id: String`, `is_free_pricing: bool`

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-models-rs-fetch_available_models-14"></a>

#### `fetch_available_models` — `pub` ([L14–L101](../../../../src/hyprpilot/ai/models.rs.html#14))

```rust,ignore
pub async fn fetch_available_models( client: &reqwest::Client, provider: &ProviderProfile, ) -> Result<FetchedModels>
```

- **What it does**: Asynchronously fetches `fetch available models`; calls `build_common_headers`, `parse_model_entries`, `score_model`.
- **Calls**: [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-120), [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-109), [`score_model`](#fn-src-ai-models-rs-score_model-207)
- **Called by**: [`spawn_daemon_fetch`](../daemon/index.html#fn-src-daemon-rs-spawn_daemon_fetch-506), [`build_providers_page`](../gui/index.html#fn-src-ui-settings-rs-build_providers_page-454), [`[test] openai_models_discovery_and_sse_streaming_end_to_end`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-54)

<a id="fn-src-ai-models-rs-parse_model_entries-109"></a>

#### `parse_model_entries` — `private` ([L109–L174](../../../../src/hyprpilot/ai/models.rs.html#109))

```rust,ignore
fn parse_model_entries(json: &Value, kind: &ProviderKind, provider_id: &str) -> Vec<ModelCandidate>
```

- **What it does**: Parses input into structured types for `parse model entries`; calls `is_non_chat_gemini`, `is_non_chat_openai`, `is_non_chat_groq`.
- **Calls**: [`is_non_chat_gemini`](#fn-src-ai-models-rs-is_non_chat_gemini-196), [`is_non_chat_openai`](#fn-src-ai-models-rs-is_non_chat_openai-176), [`is_non_chat_groq`](#fn-src-ai-models-rs-is_non_chat_groq-191)
- **Called by**: [`fetch_available_models`](#fn-src-ai-models-rs-fetch_available_models-14), [`[test] picks_lightweight_gemini_model`](#fn-src-ai-models-rs-picks_lightweight_gemini_model-267), [`[test] picks_free_model_on_openrouter`](#fn-src-ai-models-rs-picks_free_model_on_openrouter-287)

<a id="fn-src-ai-models-rs-is_non_chat_openai-176"></a>

#### `is_non_chat_openai` — `private` ([L176–L189](../../../../src/hyprpilot/ai/models.rs.html#176))

```rust,ignore
fn is_non_chat_openai(id: &str) -> bool
```

- **What it does**: Executes `is non chat openai`.
- **Calls**: *none (leaf)*
- **Called by**: [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-109)

<a id="fn-src-ai-models-rs-is_non_chat_groq-191"></a>

#### `is_non_chat_groq` — `private` ([L191–L194](../../../../src/hyprpilot/ai/models.rs.html#191))

```rust,ignore
fn is_non_chat_groq(id: &str) -> bool
```

- **What it does**: Executes `is non chat groq`.
- **Calls**: *none (leaf)*
- **Called by**: [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-109)

<a id="fn-src-ai-models-rs-is_non_chat_gemini-196"></a>

#### `is_non_chat_gemini` — `private` ([L196–L204](../../../../src/hyprpilot/ai/models.rs.html#196))

```rust,ignore
fn is_non_chat_gemini(id: &str) -> bool
```

- **What it does**: Executes `is non chat gemini`.
- **Calls**: *none (leaf)*
- **Called by**: [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-109)

<a id="fn-src-ai-models-rs-score_model-207"></a>

#### `score_model` — `private` ([L207–L249](../../../../src/hyprpilot/ai/models.rs.html#207))

```rust,ignore
fn score_model(candidate: &ModelCandidate, provider_id: &str) -> i32
```

- **What it does**: Lower score = faster / cheaper / lower token footprint for simple Q&A tasks.
- **Calls**: *none (leaf)*
- **Called by**: [`fetch_available_models`](#fn-src-ai-models-rs-fetch_available_models-14), [`pick_lightweight_model`](#fn-src-ai-models-rs-pick_lightweight_model-251), [`[test] picks_free_model_on_openrouter`](#fn-src-ai-models-rs-picks_free_model_on_openrouter-287)

<a id="fn-src-ai-models-rs-pick_lightweight_model-251"></a>

#### `pick_lightweight_model` — `pub` ([L251–L260](../../../../src/hyprpilot/ai/models.rs.html#251))

```rust,ignore
pub fn pick_lightweight_model(models: &[String], provider_id: &str) -> Option<String>
```

- **What it does**: Executes `pick lightweight model`; calls `score_model`.
- **Calls**: [`score_model`](#fn-src-ai-models-rs-score_model-207)
- **Called by**: [`[test] picks_lightweight_gemini_model`](#fn-src-ai-models-rs-picks_lightweight_gemini_model-267), [`[test] picks_lightweight_openai_and_anthropic_models`](#fn-src-ai-models-rs-picks_lightweight_openai_and_anthropic_models-304)

### Unit / Integration Tests

<a id="fn-src-ai-models-rs-picks_lightweight_gemini_model-267"></a>
- **`picks_lightweight_gemini_model`** ([L267–L284](../../../../src/hyprpilot/ai/models.rs.html#267)) — Automated test verifying: picks lightweight gemini model. Exercises: [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-109), [`pick_lightweight_model`](#fn-src-ai-models-rs-pick_lightweight_model-251)
<a id="fn-src-ai-models-rs-picks_free_model_on_openrouter-287"></a>
- **`picks_free_model_on_openrouter`** ([L287–L301](../../../../src/hyprpilot/ai/models.rs.html#287)) — Automated test verifying: picks free model on openrouter. Exercises: [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-109), [`score_model`](#fn-src-ai-models-rs-score_model-207)
<a id="fn-src-ai-models-rs-picks_lightweight_openai_and_anthropic_models-304"></a>
- **`picks_lightweight_openai_and_anthropic_models`** ([L304–L325](../../../../src/hyprpilot/ai/models.rs.html#304)) — Automated test verifying: picks lightweight openai and anthropic models. Exercises: [`pick_lightweight_model`](#fn-src-ai-models-rs-pick_lightweight_model-251)

<a id="file-src-preview-rs"></a>

## File: `src/preview.rs` (230 lines) — [View Full Source](../../../../src/hyprpilot/preview.rs.html)

> Multi-format file preview classification, Poppler PDF helpers, and HTML/SVG transforms.

### Data Structures, Enums & Constants

- **`enum PreviewKind`** (`pub`, [L9–L16](../../../../src/hyprpilot/preview.rs.html#9))
  - *Variants*: `Html`, `Svg`, `Markdown`, `Pdf`, `Image`, `CodeOrText`
- **`struct PdfInfo`** (`pub`, [L19–L22](../../../../src/hyprpilot/preview.rs.html#19))
  - *Fields*: `pages: u32`, `title: Option<String>`

### Functions & Methods (with Call Graph)

<a id="fn-src-preview-rs-detect_preview_kind-24"></a>

#### `detect_preview_kind` — `pub` ([L24–L38](../../../../src/hyprpilot/preview.rs.html#24))

```rust,ignore
pub fn detect_preview_kind(path: &Path) -> PreviewKind
```

- **What it does**: Executes `detect preview kind`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](../gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-343), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-4379), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-4402), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-4439), [`[test] detects_all_supported_preview_extensions`](#fn-src-preview-rs-detects_all_supported_preview_extensions-204), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250)

<a id="fn-src-preview-rs-expand_user_path-40"></a>

#### `expand_user_path` — `pub` ([L40–L48](../../../../src/hyprpilot/preview.rs.html#40))

```rust,ignore
pub fn expand_user_path(raw: &str) -> PathBuf
```

- **What it does**: Executes `expand user path`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](../gui/index.html#fn-src-ui-window-rs-start_ipc_server-477), [`PreviewPane::wire_signals`](../gui/index.html#fn-src-ui-preview-rs-previewpane-wire_signals-253), [`TuiClient::open_markdown_viewer`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-1976), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-4402), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-4439), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-4524)

<a id="fn-src-preview-rs-inspect_pdf-50"></a>

#### `inspect_pdf` — `pub` ([L50–L61](../../../../src/hyprpilot/preview.rs.html#50))

```rust,ignore
pub fn inspect_pdf(path: &Path) -> Result<PdfInfo>
```

- **What it does**: Executes `inspect pdf`; calls `parse_pdfinfo_output`.
- **Calls**: [`parse_pdfinfo_output`](#fn-src-preview-rs-parse_pdfinfo_output-63)
- **Called by**: [`PreviewPane::open_file`](../gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-343), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-4379), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-4402), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-4439)

<a id="fn-src-preview-rs-parse_pdfinfo_output-63"></a>

#### `parse_pdfinfo_output` — `pub` ([L63–L79](../../../../src/hyprpilot/preview.rs.html#63))

```rust,ignore
pub fn parse_pdfinfo_output(text: &str) -> PdfInfo
```

- **What it does**: Parses input into structured types for `parse pdfinfo output`.
- **Calls**: *none (leaf)*
- **Called by**: [`inspect_pdf`](#fn-src-preview-rs-inspect_pdf-50), [`[test] parses_pdfinfo_metadata`](#fn-src-preview-rs-parses_pdfinfo_metadata-214), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250)

<a id="fn-src-preview-rs-render_pdf_page_png-81"></a>

#### `render_pdf_page_png` — `pub` ([L81–L116](../../../../src/hyprpilot/preview.rs.html#81))

```rust,ignore
pub fn render_pdf_page_png( pdf_path: &Path, page: u32, dpi: u32, out_dir: &Path, ) -> Result<PathBuf>
```

- **What it does**: Renders `render pdf page png`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::refresh_current_pdf`](../gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-438), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-4439)

<a id="fn-src-preview-rs-extract_pdf_text-118"></a>

#### `extract_pdf_text` — `pub` ([L118–L133](../../../../src/hyprpilot/preview.rs.html#118))

```rust,ignore
pub fn extract_pdf_text(pdf_path: &Path, page: Option<u32>) -> Result<String>
```

- **What it does**: Extracts structured items from `extract pdf text`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::refresh_current_pdf`](../gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-438), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-4379), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-4402)

<a id="fn-src-preview-rs-wrap_svg_as_html-136"></a>

#### `wrap_svg_as_html` — `pub` ([L136–L144](../../../../src/hyprpilot/preview.rs.html#136))

```rust,ignore
pub fn wrap_svg_as_html(svg: &str) -> String
```

- **What it does**: Wraps raw SVG markup inside a clean centered HTML document for crisp WebKit rendering.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::open_file`](../gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-343), [`PreviewPane::preview_inline`](../gui/index.html#fn-src-ui-preview-rs-previewpane-preview_inline-402), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250)

<a id="fn-src-preview-rs-html_to_readable_markdown-147"></a>

#### `html_to_readable_markdown` — `pub` ([L147–L197](../../../../src/hyprpilot/preview.rs.html#147))

```rust,ignore
pub fn html_to_readable_markdown(html: &str) -> String
```

- **What it does**: Lightweight HTML-to-text/Markdown helper for terminal preview fallback.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::render_preview_panel`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-2567), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-4379), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-4402), [`[test] strips_scripts_and_converts_html_headings_for_terminal`](#fn-src-preview-rs-strips_scripts_and_converts_html_headings_for_terminal-222), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250)

### Unit / Integration Tests

<a id="fn-src-preview-rs-detects_all_supported_preview_extensions-204"></a>
- **`detects_all_supported_preview_extensions`** ([L204–L211](../../../../src/hyprpilot/preview.rs.html#204)) — Automated test verifying: detects all supported preview extensions. Exercises: [`detect_preview_kind`](#fn-src-preview-rs-detect_preview_kind-24)
<a id="fn-src-preview-rs-parses_pdfinfo_metadata-214"></a>
- **`parses_pdfinfo_metadata`** ([L214–L219](../../../../src/hyprpilot/preview.rs.html#214)) — Automated test verifying: parses pdfinfo metadata. Exercises: [`parse_pdfinfo_output`](#fn-src-preview-rs-parse_pdfinfo_output-63)
<a id="fn-src-preview-rs-strips_scripts_and_converts_html_headings_for_terminal-222"></a>
- **`strips_scripts_and_converts_html_headings_for_terminal`** ([L222–L229](../../../../src/hyprpilot/preview.rs.html#222)) — Automated test verifying: strips scripts and converts html headings for terminal. Exercises: [`html_to_readable_markdown`](#fn-src-preview-rs-html_to_readable_markdown-147)

<a id="file-src-markdown-rs"></a>

## File: `src/markdown.rs` (655 lines) — [View Full Source](../../../../src/hyprpilot/markdown.rs.html)

> CommonMark / GFM Markdown renderer for Ratatui `Line`s and 24-bit ANSI terminal output.

### Data Structures, Enums & Constants

- **`enum ListKind`** (`private`, [L143–L146](../../../../src/hyprpilot/markdown.rs.html#143))
  - *Variants*: `Unordered`, `Ordered`
- **`struct Renderer`** (`private`, [L148–L169](../../../../src/hyprpilot/markdown.rs.html#148))
  - *Fields*: `out: Vec<Line<'static>>`, `prefix: Option<Span<'static>>`, `max_width: usize`, `cur_spans: Vec<Span<'static>>`, `bold: bool`, `italic: bool`, `strike: bool`, `heading: Option<HeadingLevel>`, `blockquote_depth: usize`, `list_stack: Vec<ListKind>`, `pending_list_marker: Option<Vec<Span<'static>>>`, `in_code_block: bool`, `code_buf: String`, `in_table: bool`, `table_header: Vec<String>`, `table_rows: Vec<Vec<String>>`, `cur_row: Vec<String>`, `cur_cell: String`, `in_table_head: bool`, `link_url: Option<String>`

### Functions & Methods (with Call Graph)

<a id="fn-src-markdown-rs-render_markdown_lines-10"></a>

#### `render_markdown_lines` — `pub` ([L10–L53](../../../../src/hyprpilot/markdown.rs.html#10))

```rust,ignore
pub fn render_markdown_lines( input: &str, line_prefix: Option<Span<'static>>, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Renders CommonMark / GFM Markdown into colorful Ratatui `Line`s. `line_prefix` (if provided) is prepended to every output line (e.g. a colored quote bar).
- **Calls**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-172), [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-489)
- **Called by**: [`TuiClient::open_preview_full_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-1996), [`TuiClient::render_preview_panel`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-2567), [`TuiClient::render`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render-2846), [`render_styled_message`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-render_styled_message-4176), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-4379), [`run_file_viewer`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-4469), [`render_markdown_ansi`](#fn-src-markdown-rs-render_markdown_ansi-56), [`[test] renders_gfm_tables_code_lists_and_quotes`](#fn-src-markdown-rs-renders_gfm_tables_code_lists_and_quotes-632)

<a id="fn-src-markdown-rs-render_markdown_ansi-56"></a>

#### `render_markdown_ansi` — `pub` ([L56–L59](../../../../src/hyprpilot/markdown.rs.html#56))

```rust,ignore
pub fn render_markdown_ansi(input: &str, max_width: usize) -> String
```

- **What it does**: Renders Markdown to a 24-bit/ANSI colored string suitable for printing to stdout.
- **Calls**: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-10), [`lines_to_ansi`](#fn-src-markdown-rs-lines_to_ansi-61)
- **Called by**: [`render_file_stdout`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-4429), [`[test] ansi_renderer_emits_escape_codes`](#fn-src-markdown-rs-ansi_renderer_emits_escape_codes-649), [`[test] chat_history_regenerate_and_markdown_pipeline`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-221), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250)

<a id="fn-src-markdown-rs-lines_to_ansi-61"></a>

#### `lines_to_ansi` — `pub` ([L61–L79](../../../../src/hyprpilot/markdown.rs.html#61))

```rust,ignore
pub fn lines_to_ansi(lines: &[Line<'_>]) -> String
```

- **What it does**: Executes `lines to ansi`; calls `write_ansi_prefix`.
- **Calls**: [`write_ansi_prefix`](#fn-src-markdown-rs-write_ansi_prefix-81)
- **Called by**: [`render_markdown_ansi`](#fn-src-markdown-rs-render_markdown_ansi-56)

<a id="fn-src-markdown-rs-write_ansi_prefix-81"></a>

#### `write_ansi_prefix` — `private` ([L81–L113](../../../../src/hyprpilot/markdown.rs.html#81))

```rust,ignore
fn write_ansi_prefix(out: &mut String, style: Style)
```

- **What it does**: Executes `write ansi prefix`; calls `color_to_ansi`.
- **Calls**: [`color_to_ansi`](#fn-src-markdown-rs-color_to_ansi-115)
- **Called by**: [`lines_to_ansi`](#fn-src-markdown-rs-lines_to_ansi-61)

<a id="fn-src-markdown-rs-color_to_ansi-115"></a>

#### `color_to_ansi` — `private` ([L115–L141](../../../../src/hyprpilot/markdown.rs.html#115))

```rust,ignore
fn color_to_ansi(c: Color, is_bg: bool) -> String
```

- **What it does**: Executes `color to ansi`.
- **Calls**: *none (leaf)*
- **Called by**: [`write_ansi_prefix`](#fn-src-markdown-rs-write_ansi_prefix-81)

<a id="fn-src-markdown-rs-renderer-handle_event-172"></a>

#### `Renderer::handle_event` — `private` ([L172–L231](../../../../src/hyprpilot/markdown.rs.html#172))

```rust,ignore
fn handle_event(&mut self, ev: Event<'_>)
```

- **What it does**: Dispatches and processes `handle event` on `Renderer`; calls `Renderer::start_tag`, `Renderer::end_tag`, `Renderer::push_text`, `Renderer::push_inline_code`.
- **Calls**: [`Renderer::start_tag`](#fn-src-markdown-rs-renderer-start_tag-233), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-324), [`Renderer::push_text`](#fn-src-markdown-rs-renderer-push_text-461), [`Renderer::push_inline_code`](#fn-src-markdown-rs-renderer-push_inline_code-475), [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-489), [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-496), [`Renderer::emit_blank`](#fn-src-markdown-rs-renderer-emit_blank-506), [`Renderer::ensure_line_prefix`](#fn-src-markdown-rs-renderer-ensure_line_prefix-446)
- **Called by**: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-10)

<a id="fn-src-markdown-rs-renderer-start_tag-233"></a>

#### `Renderer::start_tag` — `private` ([L233–L322](../../../../src/hyprpilot/markdown.rs.html#233))

```rust,ignore
fn start_tag(&mut self, tag: Tag<'_>)
```

- **What it does**: Executes `start tag` on `Renderer`; calls `Renderer::flush_line`, `Renderer::emit_line`.
- **Calls**: [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-489), [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-496)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-172)

<a id="fn-src-markdown-rs-renderer-end_tag-324"></a>

#### `Renderer::end_tag` — `private` ([L324–L409](../../../../src/hyprpilot/markdown.rs.html#324))

```rust,ignore
fn end_tag(&mut self, tag: TagEnd)
```

- **What it does**: Executes `end tag` on `Renderer`; calls `Renderer::flush_line`, `Renderer::emit_line`, `Renderer::emit_blank`, `Renderer::emit_code_line`.
- **Calls**: [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-489), [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-496), [`Renderer::emit_blank`](#fn-src-markdown-rs-renderer-emit_blank-506), [`Renderer::emit_code_line`](#fn-src-markdown-rs-renderer-emit_code_line-516), [`Renderer::render_table`](#fn-src-markdown-rs-renderer-render_table-543)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-172)

<a id="fn-src-markdown-rs-renderer-current_style-411"></a>

#### `Renderer::current_style` — `private` ([L411–L444](../../../../src/hyprpilot/markdown.rs.html#411))

```rust,ignore
fn current_style(&self) -> Style
```

- **What it does**: Executes `current style` on `Renderer`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::push_text`](#fn-src-markdown-rs-renderer-push_text-461)

<a id="fn-src-markdown-rs-renderer-ensure_line_prefix-446"></a>

#### `Renderer::ensure_line_prefix` — `private` ([L446–L459](../../../../src/hyprpilot/markdown.rs.html#446))

```rust,ignore
fn ensure_line_prefix(&mut self)
```

- **What it does**: Executes `ensure line prefix` on `Renderer`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-172), [`Renderer::push_text`](#fn-src-markdown-rs-renderer-push_text-461), [`Renderer::push_inline_code`](#fn-src-markdown-rs-renderer-push_inline_code-475)

<a id="fn-src-markdown-rs-renderer-push_text-461"></a>

#### `Renderer::push_text` — `private` ([L461–L473](../../../../src/hyprpilot/markdown.rs.html#461))

```rust,ignore
fn push_text(&mut self, text: &str)
```

- **What it does**: Executes `push text` on `Renderer`; calls `Renderer::ensure_line_prefix`, `Renderer::current_style`.
- **Calls**: [`Renderer::ensure_line_prefix`](#fn-src-markdown-rs-renderer-ensure_line_prefix-446), [`Renderer::current_style`](#fn-src-markdown-rs-renderer-current_style-411)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-172)

<a id="fn-src-markdown-rs-renderer-push_inline_code-475"></a>

#### `Renderer::push_inline_code` — `private` ([L475–L487](../../../../src/hyprpilot/markdown.rs.html#475))

```rust,ignore
fn push_inline_code(&mut self, code: &str)
```

- **What it does**: Executes `push inline code` on `Renderer`; calls `Renderer::ensure_line_prefix`.
- **Calls**: [`Renderer::ensure_line_prefix`](#fn-src-markdown-rs-renderer-ensure_line_prefix-446)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-172)

<a id="fn-src-markdown-rs-renderer-flush_line-489"></a>

#### `Renderer::flush_line` — `private` ([L489–L494](../../../../src/hyprpilot/markdown.rs.html#489))

```rust,ignore
fn flush_line(&mut self)
```

- **What it does**: Executes `flush line` on `Renderer`; calls `Renderer::emit_line`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-496)
- **Called by**: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-10), [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-172), [`Renderer::start_tag`](#fn-src-markdown-rs-renderer-start_tag-233), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-324)

<a id="fn-src-markdown-rs-renderer-emit_line-496"></a>

#### `Renderer::emit_line` — `private` ([L496–L504](../../../../src/hyprpilot/markdown.rs.html#496))

```rust,ignore
fn emit_line(&mut self, mut spans: Vec<Span<'static>>)
```

- **What it does**: Executes `emit line` on `Renderer`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-172), [`Renderer::start_tag`](#fn-src-markdown-rs-renderer-start_tag-233), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-324), [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-489), [`Renderer::emit_blank`](#fn-src-markdown-rs-renderer-emit_blank-506), [`Renderer::emit_code_line`](#fn-src-markdown-rs-renderer-emit_code_line-516), [`Renderer::render_table`](#fn-src-markdown-rs-renderer-render_table-543), [`Renderer::emit_table_row`](#fn-src-markdown-rs-renderer-emit_table_row-593)

<a id="fn-src-markdown-rs-renderer-emit_blank-506"></a>

#### `Renderer::emit_blank` — `private` ([L506–L514](../../../../src/hyprpilot/markdown.rs.html#506))

```rust,ignore
fn emit_blank(&mut self)
```

- **What it does**: Executes `emit blank` on `Renderer`; calls `Renderer::emit_line`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-496)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-172), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-324)

<a id="fn-src-markdown-rs-renderer-emit_code_line-516"></a>

#### `Renderer::emit_code_line` — `private` ([L516–L541](../../../../src/hyprpilot/markdown.rs.html#516))

```rust,ignore
fn emit_code_line(&mut self, line: &str)
```

- **What it does**: Executes `emit code line` on `Renderer`; calls `Renderer::emit_line`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-496)
- **Called by**: [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-324)

<a id="fn-src-markdown-rs-renderer-render_table-543"></a>

#### `Renderer::render_table` — `private` ([L543–L591](../../../../src/hyprpilot/markdown.rs.html#543))

```rust,ignore
fn render_table(&mut self)
```

- **What it does**: Renders `render table` on `Renderer`; calls `Renderer::emit_line`, `Renderer::emit_table_row`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-496), [`Renderer::emit_table_row`](#fn-src-markdown-rs-renderer-emit_table_row-593)
- **Called by**: [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-324)

<a id="fn-src-markdown-rs-renderer-emit_table_row-593"></a>

#### `Renderer::emit_table_row` — `private` ([L593–L610](../../../../src/hyprpilot/markdown.rs.html#593))

```rust,ignore
fn emit_table_row(&mut self, row: &[String], widths: &[usize], is_header: bool)
```

- **What it does**: Executes `emit table row` on `Renderer`; calls `Renderer::emit_line`, `pad_or_truncate`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-496), [`pad_or_truncate`](#fn-src-markdown-rs-pad_or_truncate-613)
- **Called by**: [`Renderer::render_table`](#fn-src-markdown-rs-renderer-render_table-543)

<a id="fn-src-markdown-rs-pad_or_truncate-613"></a>

#### `pad_or_truncate` — `private` ([L613–L625](../../../../src/hyprpilot/markdown.rs.html#613))

```rust,ignore
fn pad_or_truncate(s: &str, width: usize) -> String
```

- **What it does**: Executes `pad or truncate`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::emit_table_row`](#fn-src-markdown-rs-renderer-emit_table_row-593)

### Unit / Integration Tests

<a id="fn-src-markdown-rs-renders_gfm_tables_code_lists_and_quotes-632"></a>
- **`renders_gfm_tables_code_lists_and_quotes`** ([L632–L646](../../../../src/hyprpilot/markdown.rs.html#632)) — Automated test verifying: renders gfm tables code lists and quotes. Exercises: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-10)
<a id="fn-src-markdown-rs-ansi_renderer_emits_escape_codes-649"></a>
- **`ansi_renderer_emits_escape_codes`** ([L649–L654](../../../../src/hyprpilot/markdown.rs.html#649)) — Automated test verifying: ansi renderer emits escape codes. Exercises: [`render_markdown_ansi`](#fn-src-markdown-rs-render_markdown_ansi-56)

# Code Reference: AI Streaming, Telemetry, Markdown & Preview Engines

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/ai/mod.rs`](#file-src-ai-mod-rs) ([src](../../../../src/hyprpilot/ai/mod.rs.html)) | 282 | 3 | 8 | 1 |
| [`src/ai/openai_compat.rs`](#file-src-ai-openai_compat-rs) ([src](../../../../src/hyprpilot/ai/openai_compat.rs.html)) | 111 | 0 | 3 | 1 |
| [`src/ai/anthropic.rs`](#file-src-ai-anthropic-rs) ([src](../../../../src/hyprpilot/ai/anthropic.rs.html)) | 135 | 0 | 3 | 1 |
| [`src/ai/gemini.rs`](#file-src-ai-gemini-rs) ([src](../../../../src/hyprpilot/ai/gemini.rs.html)) | 125 | 0 | 3 | 1 |
| [`src/ai/models.rs`](#file-src-ai-models-rs) ([src](../../../../src/hyprpilot/ai/models.rs.html)) | 326 | 2 | 7 | 3 |
| [`src/preview.rs`](#file-src-preview-rs) ([src](../../../../src/hyprpilot/preview.rs.html)) | 288 | 2 | 8 | 3 |
| [`src/markdown.rs`](#file-src-markdown-rs) ([src](../../../../src/hyprpilot/markdown.rs.html)) | 709 | 2 | 19 | 3 |

<a id="file-src-ai-mod-rs"></a>

## File: `src/ai/mod.rs` (282 lines) — [View Full Source](../../../../src/hyprpilot/ai/mod.rs.html)

> Streaming AI provider clients, model discovery, and SSE token/latency telemetry.

### Data Structures, Enums & Constants

- **`struct AiMessage`** (`pub`, [L46–L49](../../../../src/hyprpilot/ai/mod.rs.html#46))
  - *Fields*: `role: String`, `content: String`
- **`struct ResponseStats`** (`pub`, [L52–L63](../../../../src/hyprpilot/ai/mod.rs.html#52))
  - *Fields*: `input_tokens: Option<u64>`, `output_tokens: Option<u64>`, `total_tokens: Option<u64>`, `duration_ms: u64`, `finish_reason: Option<String>`
- **`enum StreamEvent`** (`pub`, [L108–L113](../../../../src/hyprpilot/ai/mod.rs.html#108))
  - *Variants*: `Delta`, `Stats`, `Done`, `Error`

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-mod-rs-build_http_client-18"></a>

#### `build_http_client` — `pub` ([L18–L24](../../../../src/hyprpilot/ai/mod.rs.html#18))

```rust,ignore
pub fn build_http_client() -> reqwest::Client
```

- **What it does**: Build a shared HTTP client with bounded connect and idle read timeouts.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-514)

<a id="fn-src-ai-mod-rs-coalesce_same_role_messages-27"></a>

#### `coalesce_same_role_messages` — `pub` ([L27–L43](../../../../src/hyprpilot/ai/mod.rs.html#27))

```rust,ignore
pub fn coalesce_same_role_messages(messages: &[AiMessage]) -> Vec<AiMessage>
```

- **What it does**: Coalesce consecutive turns sharing the same role (required by Anthropic/Gemini after failed prompts).
- **Calls**: *none (leaf)*
- **Called by**: [`[test] coalesces_consecutive_same_role_turns`](#fn-src-ai-mod-rs-coalesces_consecutive_same_role_turns-261), [`stream`](#fn-src-ai-gemini-rs-stream-12)

<a id="fn-src-ai-mod-rs-responsestats-merge-66"></a>

#### `ResponseStats::merge` — `pub` ([L66–L84](../../../../src/hyprpilot/ai/mod.rs.html#66))

```rust,ignore
pub fn merge(&mut self, other: ResponseStats)
```

- **What it does**: Executes `merge` on `ResponseStats`.
- **Calls**: *none (leaf)*
- **Called by**: [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-177)

<a id="fn-src-ai-mod-rs-responsestats-format_compact-86"></a>

#### `ResponseStats::format_compact` — `pub` ([L86–L104](../../../../src/hyprpilot/ai/mod.rs.html#86))

```rust,ignore
pub fn format_compact(&self) -> String
```

- **What it does**: Executes `format compact` on `ResponseStats`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-1210), [`NativeChatPane::append_rendered_message`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-1694), [`render_styled_message`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-render_styled_message-6118)

<a id="fn-src-ai-mod-rs-stream_chat-115"></a>

#### `stream_chat` — `pub` ([L115–L146](../../../../src/hyprpilot/ai/mod.rs.html#115))

```rust,ignore
pub async fn stream_chat( client: reqwest::Client, provider: ProviderProfile, system_prompt: Option<String>, messages: Vec<AiMessage>, tx: mpsc::UnboundedSender<StreamEvent>, )
```

- **What it does**: Executes `stream chat`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-1210), [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-6344), [`[test] openai_models_discovery_and_sse_streaming_end_to_end`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-54), [`[test] gemini_and_anthropic_sse_streaming_end_to_end`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-gemini_and_anthropic_sse_streaming_end_to_end-125)

<a id="fn-src-ai-mod-rs-build_common_headers-148"></a>

#### `build_common_headers` — `pub` ([L148–L175](../../../../src/hyprpilot/ai/mod.rs.html#148))

```rust,ignore
pub fn build_common_headers(provider: &ProviderProfile) -> Result<HeaderMap>
```

- **What it does**: Constructs and wires `build common headers`.
- **Calls**: *none (leaf)*
- **Called by**: [`stream`](#fn-src-ai-gemini-rs-stream-12), [`fetch_available_models`](#fn-src-ai-models-rs-fetch_available_models-14)

<a id="fn-src-ai-mod-rs-consume_sse_stream_with_stats-177"></a>

#### `consume_sse_stream_with_stats` — `pub` ([L177–L241](../../../../src/hyprpilot/ai/mod.rs.html#177))

```rust,ignore
pub async fn consume_sse_stream_with_stats<F>( resp: reqwest::Response, tx: &mpsc::UnboundedSender<StreamEvent>, mut parse_data: F, ) -> Result<ResponseStats> where F: FnMut(&str) -> Result<(Option<String>, Option<ResponseStats>)>,
```

- **What it does**: Executes `consume sse stream with stats`; calls `ResponseStats::merge`.
- **Calls**: [`ResponseStats::merge`](#fn-src-ai-mod-rs-responsestats-merge-66)
- **Called by**: [`consume_sse_stream`](#fn-src-ai-mod-rs-consume_sse_stream-243), [`stream`](#fn-src-ai-gemini-rs-stream-12)

<a id="fn-src-ai-mod-rs-consume_sse_stream-243"></a>

#### `consume_sse_stream` — `pub` ([L243–L254](../../../../src/hyprpilot/ai/mod.rs.html#243))

```rust,ignore
pub async fn consume_sse_stream<F>( resp: reqwest::Response, tx: &mpsc::UnboundedSender<StreamEvent>, mut parse_data: F, ) -> Result<()> where F: FnMut(&str) -> Result<Option<String>>,
```

- **What it does**: Executes `consume sse stream`; calls `consume_sse_stream_with_stats`.
- **Calls**: [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-177)
- **Called by**: *entry point / closure / external*

### Unit / Integration Tests

<a id="fn-src-ai-mod-rs-coalesces_consecutive_same_role_turns-261"></a>
- **`coalesces_consecutive_same_role_turns`** ([L261–L281](../../../../src/hyprpilot/ai/mod.rs.html#261)) — Automated test verifying: coalesces consecutive same role turns. Exercises: [`coalesce_same_role_messages`](#fn-src-ai-mod-rs-coalesce_same_role_messages-27)

<a id="file-src-ai-openai_compat-rs"></a>

## File: `src/ai/openai_compat.rs` (111 lines) — [View Full Source](../../../../src/hyprpilot/ai/openai_compat.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-openai_compat-rs-stream-8"></a>

#### `stream` — `pub` ([L8–L71](../../../../src/hyprpilot/ai/openai_compat.rs.html#8))

```rust,ignore
pub async fn stream( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream`; calls `build_common_headers`, `consume_sse_stream_with_stats`.
- **Calls**: [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-148), [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-177)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-openai_compat-rs-extract_openai_chunk-73"></a>

#### `extract_openai_chunk` — `pub` ([L73–L96](../../../../src/hyprpilot/ai/openai_compat.rs.html#73))

```rust,ignore
pub fn extract_openai_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)>
```

- **What it does**: Extracts structured items from `extract openai chunk`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_openai_delta`](#fn-src-ai-openai_compat-rs-extract_openai_delta-98)

<a id="fn-src-ai-openai_compat-rs-extract_openai_delta-98"></a>

#### `extract_openai_delta` — `pub` ([L98–L100](../../../../src/hyprpilot/ai/openai_compat.rs.html#98))

```rust,ignore
pub fn extract_openai_delta(payload: &str) -> Result<Option<String>>
```

- **What it does**: Extracts structured items from `extract openai delta`; calls `extract_openai_chunk`.
- **Calls**: [`extract_openai_chunk`](#fn-src-ai-openai_compat-rs-extract_openai_chunk-73)
- **Called by**: [`[test] parses_openai_sse_chunk`](#fn-src-ai-openai_compat-rs-parses_openai_sse_chunk-107)

### Unit / Integration Tests

<a id="fn-src-ai-openai_compat-rs-parses_openai_sse_chunk-107"></a>
- **`parses_openai_sse_chunk`** ([L107–L110](../../../../src/hyprpilot/ai/openai_compat.rs.html#107)) — Automated test verifying: parses openai sse chunk. Exercises: [`extract_openai_delta`](#fn-src-ai-openai_compat-rs-extract_openai_delta-98)

<a id="file-src-ai-anthropic-rs"></a>

## File: `src/ai/anthropic.rs` (135 lines) — [View Full Source](../../../../src/hyprpilot/ai/anthropic.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-anthropic-rs-stream-12"></a>

#### `stream` — `pub` ([L12–L78](../../../../src/hyprpilot/ai/anthropic.rs.html#12))

```rust,ignore
pub async fn stream( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream`; calls `coalesce_same_role_messages`, `build_common_headers`, `consume_sse_stream_with_stats`.
- **Calls**: [`coalesce_same_role_messages`](#fn-src-ai-mod-rs-coalesce_same_role_messages-27), [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-148), [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-177)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-anthropic-rs-extract_anthropic_chunk-80"></a>

#### `extract_anthropic_chunk` — `pub` ([L80–L117](../../../../src/hyprpilot/ai/anthropic.rs.html#80))

```rust,ignore
pub fn extract_anthropic_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)>
```

- **What it does**: Extracts structured items from `extract anthropic chunk`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_anthropic_delta`](#fn-src-ai-anthropic-rs-extract_anthropic_delta-119)

<a id="fn-src-ai-anthropic-rs-extract_anthropic_delta-119"></a>

#### `extract_anthropic_delta` — `pub` ([L119–L121](../../../../src/hyprpilot/ai/anthropic.rs.html#119))

```rust,ignore
pub fn extract_anthropic_delta(payload: &str) -> Result<Option<String>>
```

- **What it does**: Extracts structured items from `extract anthropic delta`; calls `extract_anthropic_chunk`.
- **Calls**: [`extract_anthropic_chunk`](#fn-src-ai-anthropic-rs-extract_anthropic_chunk-80)
- **Called by**: [`[test] parses_anthropic_delta`](#fn-src-ai-anthropic-rs-parses_anthropic_delta-128)

### Unit / Integration Tests

<a id="fn-src-ai-anthropic-rs-parses_anthropic_delta-128"></a>
- **`parses_anthropic_delta`** ([L128–L134](../../../../src/hyprpilot/ai/anthropic.rs.html#128)) — Automated test verifying: parses anthropic delta. Exercises: [`extract_anthropic_delta`](#fn-src-ai-anthropic-rs-extract_anthropic_delta-119)

<a id="file-src-ai-gemini-rs"></a>

## File: `src/ai/gemini.rs` (125 lines) — [View Full Source](../../../../src/hyprpilot/ai/gemini.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-gemini-rs-stream-12"></a>

#### `stream` — `pub` ([L12–L76](../../../../src/hyprpilot/ai/gemini.rs.html#12))

```rust,ignore
pub async fn stream( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream`; calls `coalesce_same_role_messages`, `build_common_headers`, `consume_sse_stream_with_stats`.
- **Calls**: [`coalesce_same_role_messages`](#fn-src-ai-mod-rs-coalesce_same_role_messages-27), [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-148), [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-177)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-gemini-rs-extract_gemini_chunk-78"></a>

#### `extract_gemini_chunk` — `pub` ([L78–L107](../../../../src/hyprpilot/ai/gemini.rs.html#78))

```rust,ignore
pub fn extract_gemini_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)>
```

- **What it does**: Extracts structured items from `extract gemini chunk`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_gemini_delta`](#fn-src-ai-gemini-rs-extract_gemini_delta-109)

<a id="fn-src-ai-gemini-rs-extract_gemini_delta-109"></a>

#### `extract_gemini_delta` — `pub` ([L109–L111](../../../../src/hyprpilot/ai/gemini.rs.html#109))

```rust,ignore
pub fn extract_gemini_delta(payload: &str) -> Result<Option<String>>
```

- **What it does**: Extracts structured items from `extract gemini delta`; calls `extract_gemini_chunk`.
- **Calls**: [`extract_gemini_chunk`](#fn-src-ai-gemini-rs-extract_gemini_chunk-78)
- **Called by**: [`[test] parses_gemini_delta`](#fn-src-ai-gemini-rs-parses_gemini_delta-118)

### Unit / Integration Tests

<a id="fn-src-ai-gemini-rs-parses_gemini_delta-118"></a>
- **`parses_gemini_delta`** ([L118–L124](../../../../src/hyprpilot/ai/gemini.rs.html#118)) — Automated test verifying: parses gemini delta. Exercises: [`extract_gemini_delta`](#fn-src-ai-gemini-rs-extract_gemini_delta-109)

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
- **Calls**: [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-148), [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-109), [`score_model`](#fn-src-ai-models-rs-score_model-207)
- **Called by**: [`spawn_daemon_fetch`](../daemon/index.html#fn-src-daemon-rs-spawn_daemon_fetch-688), [`build_providers_page`](../gui/index.html#fn-src-ui-settings-rs-build_providers_page-483), [`[test] openai_models_discovery_and_sse_streaming_end_to_end`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-54)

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

## File: `src/preview.rs` (288 lines) — [View Full Source](../../../../src/hyprpilot/preview.rs.html)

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
- **Called by**: [`PreviewPane::open_file`](../gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-401), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-6419), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-6442), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-6479), [`[test] detects_all_supported_preview_extensions`](#fn-src-preview-rs-detects_all_supported_preview_extensions-262), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250)

<a id="fn-src-preview-rs-expand_user_path-40"></a>

#### `expand_user_path` — `pub` ([L40–L48](../../../../src/hyprpilot/preview.rs.html#40))

```rust,ignore
pub fn expand_user_path(raw: &str) -> PathBuf
```

- **What it does**: Executes `expand user path`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-32), [`start_ipc_server`](../gui/index.html#fn-src-ui-window-rs-start_ipc_server-535), [`PreviewPane::wire_signals`](../gui/index.html#fn-src-ui-preview-rs-previewpane-wire_signals-299), [`TuiClient::open_markdown_viewer`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-2597), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-6442), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-6479), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-6600)

<a id="fn-src-preview-rs-inspect_pdf-50"></a>

#### `inspect_pdf` — `pub` ([L50–L61](../../../../src/hyprpilot/preview.rs.html#50))

```rust,ignore
pub fn inspect_pdf(path: &Path) -> Result<PdfInfo>
```

- **What it does**: Executes `inspect pdf`; calls `parse_pdfinfo_output`.
- **Calls**: [`parse_pdfinfo_output`](#fn-src-preview-rs-parse_pdfinfo_output-63)
- **Called by**: [`PreviewPane::open_file`](../gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-401), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-6419), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-6442), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-6479)

<a id="fn-src-preview-rs-parse_pdfinfo_output-63"></a>

#### `parse_pdfinfo_output` — `pub` ([L63–L79](../../../../src/hyprpilot/preview.rs.html#63))

```rust,ignore
pub fn parse_pdfinfo_output(text: &str) -> PdfInfo
```

- **What it does**: Parses input into structured types for `parse pdfinfo output`.
- **Calls**: *none (leaf)*
- **Called by**: [`inspect_pdf`](#fn-src-preview-rs-inspect_pdf-50), [`[test] parses_pdfinfo_metadata`](#fn-src-preview-rs-parses_pdfinfo_metadata-272), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250)

<a id="fn-src-preview-rs-render_pdf_page_png-81"></a>

#### `render_pdf_page_png` — `pub` ([L81–L153](../../../../src/hyprpilot/preview.rs.html#81))

```rust,ignore
pub fn render_pdf_page_png( pdf_path: &Path, page: u32, dpi: u32, out_dir: &Path, ) -> Result<PathBuf>
```

- **What it does**: Renders `render pdf page png`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::refresh_current_pdf`](../gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-6479)

<a id="fn-src-preview-rs-extract_pdf_text-155"></a>

#### `extract_pdf_text` — `pub` ([L155–L170](../../../../src/hyprpilot/preview.rs.html#155))

```rust,ignore
pub fn extract_pdf_text(pdf_path: &Path, page: Option<u32>) -> Result<String>
```

- **What it does**: Extracts structured items from `extract pdf text`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::refresh_current_pdf`](../gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-560), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-6419), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-6442)

<a id="fn-src-preview-rs-wrap_svg_as_html-173"></a>

#### `wrap_svg_as_html` — `pub` ([L173–L181](../../../../src/hyprpilot/preview.rs.html#173))

```rust,ignore
pub fn wrap_svg_as_html(svg: &str) -> String
```

- **What it does**: Wraps raw SVG markup inside a clean centered HTML document for crisp WebKit rendering.
- **Calls**: *none (leaf)*
- **Called by**: [`build_inline_preview`](../gui/index.html#fn-src-ui-markdown_gtk-rs-build_inline_preview-674), [`PreviewPane::open_file`](../gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-401), [`PreviewPane::preview_inline`](../gui/index.html#fn-src-ui-preview-rs-previewpane-preview_inline-514), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250)

<a id="fn-src-preview-rs-html_to_readable_markdown-184"></a>

#### `html_to_readable_markdown` — `pub` ([L184–L255](../../../../src/hyprpilot/preview.rs.html#184))

```rust,ignore
pub fn html_to_readable_markdown(html: &str) -> String
```

- **What it does**: Lightweight HTML-to-text/Markdown helper for terminal preview fallback.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_preview_full_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-2617), [`TuiClient::render_preview_panel`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-3482), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-6419), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-6442), [`[test] strips_scripts_and_converts_html_headings_for_terminal`](#fn-src-preview-rs-strips_scripts_and_converts_html_headings_for_terminal-280), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250)

### Unit / Integration Tests

<a id="fn-src-preview-rs-detects_all_supported_preview_extensions-262"></a>
- **`detects_all_supported_preview_extensions`** ([L262–L269](../../../../src/hyprpilot/preview.rs.html#262)) — Automated test verifying: detects all supported preview extensions. Exercises: [`detect_preview_kind`](#fn-src-preview-rs-detect_preview_kind-24)
<a id="fn-src-preview-rs-parses_pdfinfo_metadata-272"></a>
- **`parses_pdfinfo_metadata`** ([L272–L277](../../../../src/hyprpilot/preview.rs.html#272)) — Automated test verifying: parses pdfinfo metadata. Exercises: [`parse_pdfinfo_output`](#fn-src-preview-rs-parse_pdfinfo_output-63)
<a id="fn-src-preview-rs-strips_scripts_and_converts_html_headings_for_terminal-280"></a>
- **`strips_scripts_and_converts_html_headings_for_terminal`** ([L280–L287](../../../../src/hyprpilot/preview.rs.html#280)) — Automated test verifying: strips scripts and converts html headings for terminal. Exercises: [`html_to_readable_markdown`](#fn-src-preview-rs-html_to_readable_markdown-184)

<a id="file-src-markdown-rs"></a>

## File: `src/markdown.rs` (709 lines) — [View Full Source](../../../../src/hyprpilot/markdown.rs.html)

> CommonMark / GFM Markdown renderer for Ratatui `Line`s and 24-bit ANSI terminal output.

### Data Structures, Enums & Constants

- **`enum ListKind`** (`private`, [L155–L158](../../../../src/hyprpilot/markdown.rs.html#155))
  - *Variants*: `Unordered`, `Ordered`
- **`struct Renderer`** (`private`, [L160–L182](../../../../src/hyprpilot/markdown.rs.html#160))
  - *Fields*: `out: Vec<Line<'static>>`, `prefix: Option<Span<'static>>`, `max_width: usize`, `cur_spans: Vec<Span<'static>>`, `bold: bool`, `italic: bool`, `strike: bool`, `heading: Option<HeadingLevel>`, `blockquote_depth: usize`, `list_stack: Vec<ListKind>`, `pending_list_marker: Option<Vec<Span<'static>>>`, `in_code_block: bool`, `code_lang: String`, `code_buf: String`, `in_table: bool`, `table_header: Vec<String>`, `table_rows: Vec<Vec<String>>`, `cur_row: Vec<String>`, `cur_cell: String`, `in_table_head: bool`, `link_url: Option<String>`

### Functions & Methods (with Call Graph)

<a id="fn-src-markdown-rs-render_markdown_lines-10"></a>

#### `render_markdown_lines` — `pub` ([L10–L65](../../../../src/hyprpilot/markdown.rs.html#10))

```rust,ignore
pub fn render_markdown_lines( input: &str, line_prefix: Option<Span<'static>>, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Renders CommonMark / GFM Markdown into colorful Ratatui `Line`s. `line_prefix` (if provided) is prepended to every output line (e.g. a colored quote bar).
- **Calls**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-185), [`Renderer::emit_code_line`](#fn-src-markdown-rs-renderer-emit_code_line-521), [`Renderer::render_table`](#fn-src-markdown-rs-renderer-render_table-584), [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-494)
- **Called by**: [`TuiClient::open_preview_full_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-2617), [`TuiClient::render_preview_panel`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-3482), [`TuiClient::render_active_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-4758), [`render_styled_message`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-render_styled_message-6118), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-6419), [`run_file_viewer`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-6509), [`render_markdown_ansi`](#fn-src-markdown-rs-render_markdown_ansi-68), [`[test] renders_gfm_tables_code_lists_and_quotes`](#fn-src-markdown-rs-renders_gfm_tables_code_lists_and_quotes-673), [`[test] renders_unclosed_streaming_code_block`](#fn-src-markdown-rs-renders_unclosed_streaming_code_block-698)

<a id="fn-src-markdown-rs-render_markdown_ansi-68"></a>

#### `render_markdown_ansi` — `pub` ([L68–L71](../../../../src/hyprpilot/markdown.rs.html#68))

```rust,ignore
pub fn render_markdown_ansi(input: &str, max_width: usize) -> String
```

- **What it does**: Renders Markdown to a 24-bit/ANSI colored string suitable for printing to stdout.
- **Calls**: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-10), [`lines_to_ansi`](#fn-src-markdown-rs-lines_to_ansi-73)
- **Called by**: [`render_file_stdout`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-6469), [`[test] ansi_renderer_emits_escape_codes`](#fn-src-markdown-rs-ansi_renderer_emits_escape_codes-690), [`[test] chat_history_regenerate_and_markdown_pipeline`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-221), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-250)

<a id="fn-src-markdown-rs-lines_to_ansi-73"></a>

#### `lines_to_ansi` — `pub` ([L73–L91](../../../../src/hyprpilot/markdown.rs.html#73))

```rust,ignore
pub fn lines_to_ansi(lines: &[Line<'_>]) -> String
```

- **What it does**: Executes `lines to ansi`; calls `write_ansi_prefix`.
- **Calls**: [`write_ansi_prefix`](#fn-src-markdown-rs-write_ansi_prefix-93)
- **Called by**: [`render_markdown_ansi`](#fn-src-markdown-rs-render_markdown_ansi-68)

<a id="fn-src-markdown-rs-write_ansi_prefix-93"></a>

#### `write_ansi_prefix` — `private` ([L93–L125](../../../../src/hyprpilot/markdown.rs.html#93))

```rust,ignore
fn write_ansi_prefix(out: &mut String, style: Style)
```

- **What it does**: Executes `write ansi prefix`; calls `color_to_ansi`.
- **Calls**: [`color_to_ansi`](#fn-src-markdown-rs-color_to_ansi-127)
- **Called by**: [`lines_to_ansi`](#fn-src-markdown-rs-lines_to_ansi-73)

<a id="fn-src-markdown-rs-color_to_ansi-127"></a>

#### `color_to_ansi` — `private` ([L127–L153](../../../../src/hyprpilot/markdown.rs.html#127))

```rust,ignore
fn color_to_ansi(c: Color, is_bg: bool) -> String
```

- **What it does**: Executes `color to ansi`.
- **Calls**: *none (leaf)*
- **Called by**: [`write_ansi_prefix`](#fn-src-markdown-rs-write_ansi_prefix-93)

<a id="fn-src-markdown-rs-renderer-handle_event-185"></a>

#### `Renderer::handle_event` — `private` ([L185–L244](../../../../src/hyprpilot/markdown.rs.html#185))

```rust,ignore
fn handle_event(&mut self, ev: Event<'_>)
```

- **What it does**: Dispatches and processes `handle event` on `Renderer`; calls `Renderer::start_tag`, `Renderer::end_tag`, `Renderer::push_text`, `Renderer::push_inline_code`.
- **Calls**: [`Renderer::start_tag`](#fn-src-markdown-rs-renderer-start_tag-246), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-339), [`Renderer::push_text`](#fn-src-markdown-rs-renderer-push_text-466), [`Renderer::push_inline_code`](#fn-src-markdown-rs-renderer-push_inline_code-480), [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-494), [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-501), [`Renderer::emit_blank`](#fn-src-markdown-rs-renderer-emit_blank-511), [`Renderer::ensure_line_prefix`](#fn-src-markdown-rs-renderer-ensure_line_prefix-451)
- **Called by**: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-10)

<a id="fn-src-markdown-rs-renderer-start_tag-246"></a>

#### `Renderer::start_tag` — `private` ([L246–L337](../../../../src/hyprpilot/markdown.rs.html#246))

```rust,ignore
fn start_tag(&mut self, tag: Tag<'_>)
```

- **What it does**: Executes `start tag` on `Renderer`; calls `Renderer::flush_line`, `Renderer::emit_line`.
- **Calls**: [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-494), [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-501)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-185)

<a id="fn-src-markdown-rs-renderer-end_tag-339"></a>

#### `Renderer::end_tag` — `private` ([L339–L412](../../../../src/hyprpilot/markdown.rs.html#339))

```rust,ignore
fn end_tag(&mut self, tag: TagEnd)
```

- **What it does**: Executes `end tag` on `Renderer`; calls `Renderer::flush_line`, `Renderer::emit_blank`, `Renderer::emit_code_line`, `Renderer::render_table`.
- **Calls**: [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-494), [`Renderer::emit_blank`](#fn-src-markdown-rs-renderer-emit_blank-511), [`Renderer::emit_code_line`](#fn-src-markdown-rs-renderer-emit_code_line-521), [`Renderer::render_table`](#fn-src-markdown-rs-renderer-render_table-584)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-185)

<a id="fn-src-markdown-rs-renderer-current_style-414"></a>

#### `Renderer::current_style` — `private` ([L414–L449](../../../../src/hyprpilot/markdown.rs.html#414))

```rust,ignore
fn current_style(&self) -> Style
```

- **What it does**: Executes `current style` on `Renderer`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::push_text`](#fn-src-markdown-rs-renderer-push_text-466)

<a id="fn-src-markdown-rs-renderer-ensure_line_prefix-451"></a>

#### `Renderer::ensure_line_prefix` — `private` ([L451–L464](../../../../src/hyprpilot/markdown.rs.html#451))

```rust,ignore
fn ensure_line_prefix(&mut self)
```

- **What it does**: Executes `ensure line prefix` on `Renderer`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-185), [`Renderer::push_text`](#fn-src-markdown-rs-renderer-push_text-466), [`Renderer::push_inline_code`](#fn-src-markdown-rs-renderer-push_inline_code-480)

<a id="fn-src-markdown-rs-renderer-push_text-466"></a>

#### `Renderer::push_text` — `private` ([L466–L478](../../../../src/hyprpilot/markdown.rs.html#466))

```rust,ignore
fn push_text(&mut self, text: &str)
```

- **What it does**: Executes `push text` on `Renderer`; calls `Renderer::ensure_line_prefix`, `Renderer::current_style`.
- **Calls**: [`Renderer::ensure_line_prefix`](#fn-src-markdown-rs-renderer-ensure_line_prefix-451), [`Renderer::current_style`](#fn-src-markdown-rs-renderer-current_style-414)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-185)

<a id="fn-src-markdown-rs-renderer-push_inline_code-480"></a>

#### `Renderer::push_inline_code` — `private` ([L480–L492](../../../../src/hyprpilot/markdown.rs.html#480))

```rust,ignore
fn push_inline_code(&mut self, code: &str)
```

- **What it does**: Executes `push inline code` on `Renderer`; calls `Renderer::ensure_line_prefix`.
- **Calls**: [`Renderer::ensure_line_prefix`](#fn-src-markdown-rs-renderer-ensure_line_prefix-451)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-185)

<a id="fn-src-markdown-rs-renderer-flush_line-494"></a>

#### `Renderer::flush_line` — `private` ([L494–L499](../../../../src/hyprpilot/markdown.rs.html#494))

```rust,ignore
fn flush_line(&mut self)
```

- **What it does**: Executes `flush line` on `Renderer`; calls `Renderer::emit_line`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-501)
- **Called by**: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-10), [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-185), [`Renderer::start_tag`](#fn-src-markdown-rs-renderer-start_tag-246), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-339)

<a id="fn-src-markdown-rs-renderer-emit_line-501"></a>

#### `Renderer::emit_line` — `private` ([L501–L509](../../../../src/hyprpilot/markdown.rs.html#501))

```rust,ignore
fn emit_line(&mut self, mut spans: Vec<Span<'static>>)
```

- **What it does**: Executes `emit line` on `Renderer`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-185), [`Renderer::start_tag`](#fn-src-markdown-rs-renderer-start_tag-246), [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-494), [`Renderer::emit_blank`](#fn-src-markdown-rs-renderer-emit_blank-511), [`Renderer::emit_code_line`](#fn-src-markdown-rs-renderer-emit_code_line-521), [`Renderer::render_table`](#fn-src-markdown-rs-renderer-render_table-584), [`Renderer::emit_table_row`](#fn-src-markdown-rs-renderer-emit_table_row-634)

<a id="fn-src-markdown-rs-renderer-emit_blank-511"></a>

#### `Renderer::emit_blank` — `private` ([L511–L519](../../../../src/hyprpilot/markdown.rs.html#511))

```rust,ignore
fn emit_blank(&mut self)
```

- **What it does**: Executes `emit blank` on `Renderer`; calls `Renderer::emit_line`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-501)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-185), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-339)

<a id="fn-src-markdown-rs-renderer-emit_code_line-521"></a>

#### `Renderer::emit_code_line` — `private` ([L521–L582](../../../../src/hyprpilot/markdown.rs.html#521))

```rust,ignore
fn emit_code_line(&mut self, line: &str)
```

- **What it does**: Executes `emit code line` on `Renderer`; calls `Renderer::emit_line`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-501)
- **Called by**: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-10), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-339)

<a id="fn-src-markdown-rs-renderer-render_table-584"></a>

#### `Renderer::render_table` — `private` ([L584–L632](../../../../src/hyprpilot/markdown.rs.html#584))

```rust,ignore
fn render_table(&mut self)
```

- **What it does**: Renders `render table` on `Renderer`; calls `Renderer::emit_line`, `Renderer::emit_table_row`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-501), [`Renderer::emit_table_row`](#fn-src-markdown-rs-renderer-emit_table_row-634)
- **Called by**: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-10), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-339)

<a id="fn-src-markdown-rs-renderer-emit_table_row-634"></a>

#### `Renderer::emit_table_row` — `private` ([L634–L651](../../../../src/hyprpilot/markdown.rs.html#634))

```rust,ignore
fn emit_table_row(&mut self, row: &[String], widths: &[usize], is_header: bool)
```

- **What it does**: Executes `emit table row` on `Renderer`; calls `Renderer::emit_line`, `pad_or_truncate`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-501), [`pad_or_truncate`](#fn-src-markdown-rs-pad_or_truncate-654)
- **Called by**: [`Renderer::render_table`](#fn-src-markdown-rs-renderer-render_table-584)

<a id="fn-src-markdown-rs-pad_or_truncate-654"></a>

#### `pad_or_truncate` — `private` ([L654–L666](../../../../src/hyprpilot/markdown.rs.html#654))

```rust,ignore
fn pad_or_truncate(s: &str, width: usize) -> String
```

- **What it does**: Executes `pad or truncate`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::emit_table_row`](#fn-src-markdown-rs-renderer-emit_table_row-634)

### Unit / Integration Tests

<a id="fn-src-markdown-rs-renders_gfm_tables_code_lists_and_quotes-673"></a>
- **`renders_gfm_tables_code_lists_and_quotes`** ([L673–L687](../../../../src/hyprpilot/markdown.rs.html#673)) — Automated test verifying: renders gfm tables code lists and quotes. Exercises: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-10)
<a id="fn-src-markdown-rs-ansi_renderer_emits_escape_codes-690"></a>
- **`ansi_renderer_emits_escape_codes`** ([L690–L695](../../../../src/hyprpilot/markdown.rs.html#690)) — Automated test verifying: ansi renderer emits escape codes. Exercises: [`render_markdown_ansi`](#fn-src-markdown-rs-render_markdown_ansi-68)
<a id="fn-src-markdown-rs-renders_unclosed_streaming_code_block-698"></a>
- **`renders_unclosed_streaming_code_block`** ([L698–L708](../../../../src/hyprpilot/markdown.rs.html#698)) — Automated test verifying: renders unclosed streaming code block. Exercises: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-10)

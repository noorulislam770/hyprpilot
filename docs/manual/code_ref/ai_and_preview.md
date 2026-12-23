# Code Reference: AI Streaming, Telemetry, Markdown & Preview Engines

Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.

## Files in This Subsystem

| File | Lines | Types / Consts | Functions & Methods | Tests |
| --- | ---: | ---: | ---: | ---: |
| [`src/ai/mod.rs`](#file-src-ai-mod-rs) ([src](../../../../src/hyprpilot/ai/mod.rs.html)) | 824 | 7 | 17 | 5 |
| [`src/ai/openai_compat.rs`](#file-src-ai-openai_compat-rs) ([src](../../../../src/hyprpilot/ai/openai_compat.rs.html)) | 396 | 0 | 6 | 2 |
| [`src/ai/anthropic.rs`](#file-src-ai-anthropic-rs) ([src](../../../../src/hyprpilot/ai/anthropic.rs.html)) | 589 | 0 | 6 | 5 |
| [`src/ai/gemini.rs`](#file-src-ai-gemini-rs) ([src](../../../../src/hyprpilot/ai/gemini.rs.html)) | 554 | 0 | 5 | 6 |
| [`src/ai/models.rs`](#file-src-ai-models-rs) ([src](../../../../src/hyprpilot/ai/models.rs.html)) | 467 | 4 | 10 | 5 |
| [`src/preview.rs`](#file-src-preview-rs) ([src](../../../../src/hyprpilot/preview.rs.html)) | 337 | 2 | 10 | 3 |
| [`src/markdown.rs`](#file-src-markdown-rs) ([src](../../../../src/hyprpilot/markdown.rs.html)) | 1342 | 4 | 28 | 6 |

<a id="file-src-ai-mod-rs"></a>

## File: `src/ai/mod.rs` (824 lines) — [View Full Source](../../../../src/hyprpilot/ai/mod.rs.html)

> Streaming AI provider clients, model discovery, and SSE token/latency telemetry.

### Data Structures, Enums & Constants

- **`struct AiMessage`** (`pub`, [L48–L51](../../../../src/hyprpilot/ai/mod.rs.html#48))
  - *Fields*: `role: String`, `content: String`
- **`struct ResponseStats`** (`pub`, [L54–L65](../../../../src/hyprpilot/ai/mod.rs.html#54))
  - *Fields*: `input_tokens: Option<u64>`, `output_tokens: Option<u64>`, `total_tokens: Option<u64>`, `duration_ms: u64`, `finish_reason: Option<String>`
- **`struct ToolStreamPolicy`** (`pub`, [L111–L115](../../../../src/hyprpilot/ai/mod.rs.html#111))
  - *Purpose*: Controls which built-in and MCP tool schemas are declared on providers supporting native tool calling.
  - *Fields*: `allow_system: bool`, `allow_web: bool`, `mcp_tools: Vec<crate::mcp::McpToolInfo>`
- **`enum StreamEvent`** (`pub`, [L124–L132](../../../../src/hyprpilot/ai/mod.rs.html#124))
  - *Variants*: `Delta`, `Activity`, `Stats`, `Done`, `Error`
- **`enum TokenFailureKind`** (`pub`, [L240–L244](../../../../src/hyprpilot/ai/mod.rs.html#240))
  - *Purpose*: Categories of token, quota, or context exhaustion eligible for Auto-Failover recovery.
  - *Variants*: `QuotaOrRateLimit`, `ContextLimit`, `OutputTokenLimit`
- **`enum ErrorRecoveryHint`** (`pub`, [L426–L431](../../../../src/hyprpilot/ai/mod.rs.html#426))
  - *Variants*: `OpenSettings`, `SwitchModel`, `Retry`, `CheckNetwork`
- **`struct FriendlyApiError`** (`pub`, [L434–L438](../../../../src/hyprpilot/ai/mod.rs.html#434))
  - *Fields*: `headline: String`, `guidance: String`, `hint: ErrorRecoveryHint`

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-mod-rs-build_http_client-18"></a>

#### `build_http_client` — `pub` ([L18–L26](../../../../src/hyprpilot/ai/mod.rs.html#18))

```rust,ignore
pub fn build_http_client() -> reqwest::Client
```

- **What it does**: Build a shared HTTP client with bounded connect and idle read timeouts.
- **Calls**: *none (leaf)*
- **Called by**: [`run_daemon`](../daemon/index.html#fn-src-daemon-rs-run_daemon-908)

<a id="fn-src-ai-mod-rs-coalesce_same_role_messages-29"></a>

#### `coalesce_same_role_messages` — `pub` ([L29–L45](../../../../src/hyprpilot/ai/mod.rs.html#29))

```rust,ignore
pub fn coalesce_same_role_messages(messages: &[AiMessage]) -> Vec<AiMessage>
```

- **What it does**: Coalesce consecutive turns sharing the same role (required by Anthropic/Gemini after failed prompts).
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-2712), [`history_for_model`](../daemon/index.html#fn-src-daemon-rs-history_for_model-3981), [`compact_history_for_context_limit`](#fn-src-ai-mod-rs-compact_history_for_context_limit-371), [`[test] coalesces_consecutive_same_role_turns`](#fn-src-ai-mod-rs-coalesces_consecutive_same_role_turns-662), [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31)

<a id="fn-src-ai-mod-rs-responsestats-merge-68"></a>

#### `ResponseStats::merge` — `pub` ([L68–L86](../../../../src/hyprpilot/ai/mod.rs.html#68))

```rust,ignore
pub fn merge(&mut self, other: ResponseStats)
```

- **What it does**: Executes `merge` on `ResponseStats`.
- **Calls**: *none (leaf)*
- **Called by**: [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-567), [`consume_openai_sse_stream`](#fn-src-ai-openai_compat-rs-consume_openai_sse_stream-196), [`consume_anthropic_sse_stream`](#fn-src-ai-anthropic-rs-consume_anthropic_sse_stream-196), [`consume_gemini_sse_stream`](#fn-src-ai-gemini-rs-consume_gemini_sse_stream-167)

<a id="fn-src-ai-mod-rs-responsestats-format_compact-88"></a>

#### `ResponseStats::format_compact` — `pub` ([L88–L106](../../../../src/hyprpilot/ai/mod.rs.html#88))

```rust,ignore
pub fn format_compact(&self) -> String
```

- **What it does**: Executes `format compact` on `ResponseStats`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-2712), [`NativeChatPane::append_rendered_message`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-append_rendered_message-3717), [`render_styled_message_with_anim`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9607)

<a id="fn-src-ai-mod-rs-toolstreampolicy-any-118"></a>

#### `ToolStreamPolicy::any` — `pub` ([L118–L120](../../../../src/hyprpilot/ai/mod.rs.html#118))

```rust,ignore
pub fn any(&self) -> bool
```

- **What it does**: Executes `any` on `ToolStreamPolicy`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-mod-rs-stream_chat-134"></a>

#### `stream_chat` — `pub` ([L134–L150](../../../../src/hyprpilot/ai/mod.rs.html#134))

```rust,ignore
pub async fn stream_chat( client: reqwest::Client, provider: ProviderProfile, system_prompt: Option<String>, messages: Vec<AiMessage>, tx: mpsc::UnboundedSender<StreamEvent>, )
```

- **What it does**: Executes `stream chat`; calls `stream_chat_with_tools`.
- **Calls**: [`stream_chat_with_tools`](#fn-src-ai-mod-rs-stream_chat_with_tools-152)
- **Called by**: [`run_oneshot`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_oneshot-9936), [`[test] openai_models_discovery_and_sse_streaming_end_to_end`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-56), [`[test] gemini_and_anthropic_sse_streaming_end_to_end`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-gemini_and_anthropic_sse_streaming_end_to_end-128)

<a id="fn-src-ai-mod-rs-stream_chat_with_tools-152"></a>

#### `stream_chat_with_tools` — `pub` ([L152–L207](../../../../src/hyprpilot/ai/mod.rs.html#152))

```rust,ignore
pub async fn stream_chat_with_tools( client: reqwest::Client, provider: ProviderProfile, system_prompt: Option<String>, messages: Vec<AiMessage>, tool_policy: ToolStreamPolicy, tx: mpsc::UnboundedSender<StreamEvent>, )
```

- **What it does**: Executes `stream chat with tools`.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-2712), [`stream_chat`](#fn-src-ai-mod-rs-stream_chat-134), [`[test] openai_native_tools_reasoning_fallback_and_groq_recovery`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-openai_native_tools_reasoning_fallback_and_groq_recovery-318)

<a id="fn-src-ai-mod-rs-build_common_headers-209"></a>

#### `build_common_headers` — `pub` ([L209–L236](../../../../src/hyprpilot/ai/mod.rs.html#209))

```rust,ignore
pub fn build_common_headers(provider: &ProviderProfile) -> Result<HeaderMap>
```

- **What it does**: Constructs and wires `build common headers`.
- **Calls**: *none (leaf)*
- **Called by**: [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31), [`fetch_available_models`](#fn-src-ai-models-rs-fetch_available_models-14)

<a id="fn-src-ai-mod-rs-classify_token_failure_error-249"></a>

#### `classify_token_failure_error` — `pub` ([L249–L332](../../../../src/hyprpilot/ai/mod.rs.html#249))

```rust,ignore
pub fn classify_token_failure_error(raw: &str) -> Option<TokenFailureKind>
```

- **What it does**: Returns `Some(TokenFailureKind)` when an error indicates token, quota, rate-limit, credit, or context-window exhaustion. Pure authentication or model-not-found errors return `None` unless they explicitly mention quota/credits/tokens.
- **Calls**: *none (leaf)*
- **Called by**: [`[test] classifies_token_failure_errors_and_excludes_auth_or_missing_models`](#fn-src-ai-mod-rs-classifies_token_failure_errors_and_excludes_auth_or_missing_models-707)

<a id="fn-src-ai-mod-rs-is_output_token_cutoff-335"></a>

#### `is_output_token_cutoff` — `pub` ([L335–L340](../../../../src/hyprpilot/ai/mod.rs.html#335))

```rust,ignore
pub fn is_output_token_cutoff(stats: Option<&ResponseStats>) -> bool
```

- **What it does**: Returns `true` when the provider stopped generation because the output token cap was reached.
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-2712), [`[test] detects_output_token_cutoff_and_extracts_retry_after`](#fn-src-ai-mod-rs-detects_output_token_cutoff_and_extracts_retry_after-747)

<a id="fn-src-ai-mod-rs-extract_retry_after_secs-343"></a>

#### `extract_retry_after_secs` — `pub` ([L343–L359](../../../../src/hyprpilot/ai/mod.rs.html#343))

```rust,ignore
pub fn extract_retry_after_secs(raw: &str) -> Option<u64>
```

- **What it does**: Extracts a positive `Retry-After` delay in seconds (rounding fractional seconds up).
- **Calls**: *none (leaf)*
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-2712), [`[test] detects_output_token_cutoff_and_extracts_retry_after`](#fn-src-ai-mod-rs-detects_output_token_cutoff_and_extracts_retry_after-747)

<a id="fn-src-ai-mod-rs-truncate_chars_with_note-361"></a>

#### `truncate_chars_with_note` — `private` ([L361–L367](../../../../src/hyprpilot/ai/mod.rs.html#361))

```rust,ignore
fn truncate_chars_with_note(s: &str, max_chars: usize, note: &str) -> String
```

- **What it does**: Executes `truncate chars with note`.
- **Calls**: *none (leaf)*
- **Called by**: [`compact_history_for_context_limit`](#fn-src-ai-mod-rs-compact_history_for_context_limit-371)

<a id="fn-src-ai-mod-rs-compact_history_for_context_limit-371"></a>

#### `compact_history_for_context_limit` — `pub` ([L371–L423](../../../../src/hyprpilot/ai/mod.rs.html#371))

```rust,ignore
pub fn compact_history_for_context_limit(messages: &[AiMessage]) -> Vec<AiMessage>
```

- **What it does**: Shrinks oversized conversation history (especially older `<tool_result>` blocks) so a context-window retry or provider switch can succeed without losing the user's goal or latest turns.
- **Calls**: [`truncate_chars_with_note`](#fn-src-ai-mod-rs-truncate_chars_with_note-361), [`coalesce_same_role_messages`](#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
- **Called by**: [`spawn_stream_task`](../daemon/index.html#fn-src-daemon-rs-spawn_stream_task-2712), [`[test] compacts_oversized_middle_tool_results_preserving_goal_and_tail`](#fn-src-ai-mod-rs-compacts_oversized_middle_tool_results_preserving_goal_and_tail-783)

<a id="fn-src-ai-mod-rs-classify_friendly_error-441"></a>

#### `classify_friendly_error` — `pub` ([L441–L549](../../../../src/hyprpilot/ai/mod.rs.html#441))

```rust,ignore
pub fn classify_friendly_error(raw: &str) -> FriendlyApiError
```

- **What it does**: Maps raw provider/HTTP/network error strings into clear user-facing guidance and recovery actions.
- **Calls**: [`extract_retry_after_note`](#fn-src-ai-mod-rs-extract_retry_after_note-551)
- **Called by**: [`NativeChatPane::append_error_bubble`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-append_error_bubble-3638), [`render_styled_message_with_anim`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9607), [`[test] classifies_common_provider_errors`](#fn-src-ai-mod-rs-classifies_common_provider_errors-685)

<a id="fn-src-ai-mod-rs-extract_retry_after_note-551"></a>

#### `extract_retry_after_note` — `private` ([L551–L565](../../../../src/hyprpilot/ai/mod.rs.html#551))

```rust,ignore
fn extract_retry_after_note(lower: &str) -> Option<String>
```

- **What it does**: Extracts structured items from `extract retry after note`.
- **Calls**: *none (leaf)*
- **Called by**: [`classify_friendly_error`](#fn-src-ai-mod-rs-classify_friendly_error-441)

<a id="fn-src-ai-mod-rs-consume_sse_stream_with_stats-567"></a>

#### `consume_sse_stream_with_stats` — `pub` ([L567–L642](../../../../src/hyprpilot/ai/mod.rs.html#567))

```rust,ignore
pub async fn consume_sse_stream_with_stats<F>( resp: reqwest::Response, tx: &mpsc::UnboundedSender<StreamEvent>, mut parse_data: F, ) -> Result<ResponseStats> where F: FnMut(&str) -> Result<(Option<String>, Option<ResponseStats>)>,
```

- **What it does**: Executes `consume sse stream with stats`; calls `ResponseStats::merge`.
- **Calls**: [`ResponseStats::merge`](#fn-src-ai-mod-rs-responsestats-merge-68)
- **Called by**: [`consume_sse_stream`](#fn-src-ai-mod-rs-consume_sse_stream-644)

<a id="fn-src-ai-mod-rs-consume_sse_stream-644"></a>

#### `consume_sse_stream` — `pub` ([L644–L655](../../../../src/hyprpilot/ai/mod.rs.html#644))

```rust,ignore
pub async fn consume_sse_stream<F>( resp: reqwest::Response, tx: &mpsc::UnboundedSender<StreamEvent>, mut parse_data: F, ) -> Result<()> where F: FnMut(&str) -> Result<Option<String>>,
```

- **What it does**: Executes `consume sse stream`; calls `consume_sse_stream_with_stats`.
- **Calls**: [`consume_sse_stream_with_stats`](#fn-src-ai-mod-rs-consume_sse_stream_with_stats-567)
- **Called by**: *entry point / closure / external*

### Unit / Integration Tests

<a id="fn-src-ai-mod-rs-coalesces_consecutive_same_role_turns-662"></a>
- **`coalesces_consecutive_same_role_turns`** ([L662–L682](../../../../src/hyprpilot/ai/mod.rs.html#662)) — Automated test verifying: coalesces consecutive same role turns. Exercises: [`coalesce_same_role_messages`](#fn-src-ai-mod-rs-coalesce_same_role_messages-29)
<a id="fn-src-ai-mod-rs-classifies_common_provider_errors-685"></a>
- **`classifies_common_provider_errors`** ([L685–L704](../../../../src/hyprpilot/ai/mod.rs.html#685)) — Automated test verifying: classifies common provider errors. Exercises: [`classify_friendly_error`](#fn-src-ai-mod-rs-classify_friendly_error-441)
<a id="fn-src-ai-mod-rs-classifies_token_failure_errors_and_excludes_auth_or_missing_models-707"></a>
- **`classifies_token_failure_errors_and_excludes_auth_or_missing_models`** ([L707–L744](../../../../src/hyprpilot/ai/mod.rs.html#707)) — Automated test verifying: classifies token failure errors and excludes auth or missing models. Exercises: [`classify_token_failure_error`](#fn-src-ai-mod-rs-classify_token_failure_error-249)
<a id="fn-src-ai-mod-rs-detects_output_token_cutoff_and_extracts_retry_after-747"></a>
- **`detects_output_token_cutoff_and_extracts_retry_after`** ([L747–L780](../../../../src/hyprpilot/ai/mod.rs.html#747)) — Automated test verifying: detects output token cutoff and extracts retry after. Exercises: [`is_output_token_cutoff`](#fn-src-ai-mod-rs-is_output_token_cutoff-335), [`extract_retry_after_secs`](#fn-src-ai-mod-rs-extract_retry_after_secs-343)
<a id="fn-src-ai-mod-rs-compacts_oversized_middle_tool_results_preserving_goal_and_tail-783"></a>
- **`compacts_oversized_middle_tool_results_preserving_goal_and_tail`** ([L783–L823](../../../../src/hyprpilot/ai/mod.rs.html#783)) — Automated test verifying: compacts oversized middle tool results preserving goal and tail. Exercises: [`compact_history_for_context_limit`](#fn-src-ai-mod-rs-compact_history_for_context_limit-371)

<a id="file-src-ai-openai_compat-rs"></a>

## File: `src/ai/openai_compat.rs` (396 lines) — [View Full Source](../../../../src/hyprpilot/ai/openai_compat.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-openai_compat-rs-stream-10"></a>

#### `stream` — `pub` ([L10–L26](../../../../src/hyprpilot/ai/openai_compat.rs.html#10))

```rust,ignore
pub async fn stream( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream`; calls `stream_with_tools`.
- **Calls**: [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-openai_compat-rs-stream_with_tools-28"></a>

#### `stream_with_tools` — `pub` ([L28–L184](../../../../src/hyprpilot/ai/openai_compat.rs.html#28))

```rust,ignore
pub async fn stream_with_tools( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tool_policy: ToolStreamPolicy, tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream with tools`; calls `build_common_headers`, `consume_openai_sse_stream`.
- **Calls**: [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-209), [`consume_openai_sse_stream`](#fn-src-ai-openai_compat-rs-consume_openai_sse_stream-196)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-openai_compat-rs-extract_openai_usage-186"></a>

#### `extract_openai_usage` — `private` ([L186–L194](../../../../src/hyprpilot/ai/openai_compat.rs.html#186))

```rust,ignore
fn extract_openai_usage<'a>(val: &'a Value) -> Option<&'a Value>
```

- **What it does**: Extracts structured items from `extract openai usage`.
- **Calls**: *none (leaf)*
- **Called by**: [`consume_openai_sse_stream`](#fn-src-ai-openai_compat-rs-consume_openai_sse_stream-196), [`extract_openai_chunk`](#fn-src-ai-openai_compat-rs-extract_openai_chunk-346)

<a id="fn-src-ai-openai_compat-rs-consume_openai_sse_stream-196"></a>

#### `consume_openai_sse_stream` — `private` ([L196–L344](../../../../src/hyprpilot/ai/openai_compat.rs.html#196))

```rust,ignore
async fn consume_openai_sse_stream( resp: reqwest::Response, tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `consume openai sse stream`; calls `ResponseStats::merge`, `extract_openai_usage`.
- **Calls**: [`ResponseStats::merge`](#fn-src-ai-mod-rs-responsestats-merge-68), [`extract_openai_usage`](#fn-src-ai-openai_compat-rs-extract_openai_usage-186)
- **Called by**: [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31)

<a id="fn-src-ai-openai_compat-rs-extract_openai_chunk-346"></a>

#### `extract_openai_chunk` — `pub` ([L346–L369](../../../../src/hyprpilot/ai/openai_compat.rs.html#346))

```rust,ignore
pub fn extract_openai_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)>
```

- **What it does**: Extracts structured items from `extract openai chunk`; calls `extract_openai_usage`.
- **Calls**: [`extract_openai_usage`](#fn-src-ai-openai_compat-rs-extract_openai_usage-186)
- **Called by**: [`extract_openai_delta`](#fn-src-ai-openai_compat-rs-extract_openai_delta-371), [`[test] parses_groq_x_groq_usage_chunk`](#fn-src-ai-openai_compat-rs-parses_groq_x_groq_usage_chunk-386)

<a id="fn-src-ai-openai_compat-rs-extract_openai_delta-371"></a>

#### `extract_openai_delta` — `pub` ([L371–L373](../../../../src/hyprpilot/ai/openai_compat.rs.html#371))

```rust,ignore
pub fn extract_openai_delta(payload: &str) -> Result<Option<String>>
```

- **What it does**: Extracts structured items from `extract openai delta`; calls `extract_openai_chunk`.
- **Calls**: [`extract_openai_chunk`](#fn-src-ai-openai_compat-rs-extract_openai_chunk-346)
- **Called by**: [`[test] parses_openai_sse_chunk`](#fn-src-ai-openai_compat-rs-parses_openai_sse_chunk-380)

### Unit / Integration Tests

<a id="fn-src-ai-openai_compat-rs-parses_openai_sse_chunk-380"></a>
- **`parses_openai_sse_chunk`** ([L380–L383](../../../../src/hyprpilot/ai/openai_compat.rs.html#380)) — Automated test verifying: parses openai sse chunk. Exercises: [`extract_openai_delta`](#fn-src-ai-openai_compat-rs-extract_openai_delta-371)
<a id="fn-src-ai-openai_compat-rs-parses_groq_x_groq_usage_chunk-386"></a>
- **`parses_groq_x_groq_usage_chunk`** ([L386–L395](../../../../src/hyprpilot/ai/openai_compat.rs.html#386)) — Automated test verifying: parses groq x groq usage chunk. Exercises: [`extract_openai_chunk`](#fn-src-ai-openai_compat-rs-extract_openai_chunk-346)

<a id="file-src-ai-anthropic-rs"></a>

## File: `src/ai/anthropic.rs` (589 lines) — [View Full Source](../../../../src/hyprpilot/ai/anthropic.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-anthropic-rs-stream-14"></a>

#### `stream` — `pub` ([L14–L30](../../../../src/hyprpilot/ai/anthropic.rs.html#14))

```rust,ignore
pub async fn stream( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream`; calls `stream_with_tools`.
- **Calls**: [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-anthropic-rs-stream_with_tools-32"></a>

#### `stream_with_tools` — `pub` ([L32–L172](../../../../src/hyprpilot/ai/anthropic.rs.html#32))

```rust,ignore
pub async fn stream_with_tools( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tool_policy: ToolStreamPolicy, tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream with tools`; calls `AuthMode::requires_token`, `coalesce_same_role_messages`, `build_common_headers`, `consume_anthropic_sse_stream`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`coalesce_same_role_messages`](#fn-src-ai-mod-rs-coalesce_same_role_messages-29), [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-209), [`consume_anthropic_sse_stream`](#fn-src-ai-anthropic-rs-consume_anthropic_sse_stream-196)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-anthropic-rs-emit_anthropic_tool_use-174"></a>

#### `emit_anthropic_tool_use` — `private` ([L174–L194](../../../../src/hyprpilot/ai/anthropic.rs.html#174))

```rust,ignore
fn emit_anthropic_tool_use( name: &str, partial_json: &str, initial_input: Option<Value>, tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<()>
```

- **What it does**: Executes `emit anthropic tool use`.
- **Calls**: *none (leaf)*
- **Called by**: [`consume_anthropic_sse_stream`](#fn-src-ai-anthropic-rs-consume_anthropic_sse_stream-196)

<a id="fn-src-ai-anthropic-rs-consume_anthropic_sse_stream-196"></a>

#### `consume_anthropic_sse_stream` — `private` ([L196–L342](../../../../src/hyprpilot/ai/anthropic.rs.html#196))

```rust,ignore
async fn consume_anthropic_sse_stream( resp: reqwest::Response, tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `consume anthropic sse stream`; calls `ResponseStats::merge`, `emit_anthropic_tool_use`.
- **Calls**: [`ResponseStats::merge`](#fn-src-ai-mod-rs-responsestats-merge-68), [`emit_anthropic_tool_use`](#fn-src-ai-anthropic-rs-emit_anthropic_tool_use-174)
- **Called by**: [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31)

<a id="fn-src-ai-anthropic-rs-extract_anthropic_chunk-344"></a>

#### `extract_anthropic_chunk` — `pub` ([L344–L381](../../../../src/hyprpilot/ai/anthropic.rs.html#344))

```rust,ignore
pub fn extract_anthropic_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)>
```

- **What it does**: Extracts structured items from `extract anthropic chunk`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_anthropic_delta`](#fn-src-ai-anthropic-rs-extract_anthropic_delta-383)

<a id="fn-src-ai-anthropic-rs-extract_anthropic_delta-383"></a>

#### `extract_anthropic_delta` — `pub` ([L383–L385](../../../../src/hyprpilot/ai/anthropic.rs.html#383))

```rust,ignore
pub fn extract_anthropic_delta(payload: &str) -> Result<Option<String>>
```

- **What it does**: Extracts structured items from `extract anthropic delta`; calls `extract_anthropic_chunk`.
- **Calls**: [`extract_anthropic_chunk`](#fn-src-ai-anthropic-rs-extract_anthropic_chunk-344)
- **Called by**: [`[test] parses_anthropic_delta`](#fn-src-ai-anthropic-rs-parses_anthropic_delta-440)

### Unit / Integration Tests

<a id="fn-src-ai-anthropic-rs-read_http_request-393"></a>
- **`read_http_request`** ([L393–L422](../../../../src/hyprpilot/ai/anthropic.rs.html#393)) — Automated test verifying: read http request. Exercises: *self-contained*
<a id="fn-src-ai-anthropic-rs-test_provider-424"></a>
- **`test_provider`** ([L424–L437](../../../../src/hyprpilot/ai/anthropic.rs.html#424)) — Automated test verifying: test provider. Exercises: *self-contained*
<a id="fn-src-ai-anthropic-rs-parses_anthropic_delta-440"></a>
- **`parses_anthropic_delta`** ([L440–L446](../../../../src/hyprpilot/ai/anthropic.rs.html#440)) — Automated test verifying: parses anthropic delta. Exercises: [`extract_anthropic_delta`](#fn-src-ai-anthropic-rs-extract_anthropic_delta-383)
<a id="fn-src-ai-anthropic-rs-streams_native_tool_use_and_emits_canonical_xml-449"></a>
- **`streams_native_tool_use_and_emits_canonical_xml`** ([L449–L522](../../../../src/hyprpilot/ai/anthropic.rs.html#449)) — Automated test verifying: streams native tool use and emits canonical xml. Exercises: [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31)
<a id="fn-src-ai-anthropic-rs-retries_without_tools_on_http_400_rejection-525"></a>
- **`retries_without_tools_on_http_400_rejection`** ([L525–L588](../../../../src/hyprpilot/ai/anthropic.rs.html#525)) — Automated test verifying: retries without tools on http 400 rejection. Exercises: [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31)

<a id="file-src-ai-gemini-rs"></a>

## File: `src/ai/gemini.rs` (554 lines) — [View Full Source](../../../../src/hyprpilot/ai/gemini.rs.html)

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-gemini-rs-stream-13"></a>

#### `stream` — `pub` ([L13–L29](../../../../src/hyprpilot/ai/gemini.rs.html#13))

```rust,ignore
pub async fn stream( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream`; calls `stream_with_tools`.
- **Calls**: [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31)
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-gemini-rs-stream_with_tools-31"></a>

#### `stream_with_tools` — `pub` ([L31–L165](../../../../src/hyprpilot/ai/gemini.rs.html#31))

```rust,ignore
pub async fn stream_with_tools( client: &reqwest::Client, provider: &ProviderProfile, system_prompt: Option<&str>, messages: &[AiMessage], tool_policy: ToolStreamPolicy, tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `stream with tools`; calls `AuthMode::requires_token`, `coalesce_same_role_messages`, `build_common_headers`, `consume_gemini_sse_stream`.
- **Calls**: [`AuthMode::requires_token`](../storage_and_hyprland/index.html#fn-src-storage-config-rs-authmode-requires_token-35), [`coalesce_same_role_messages`](#fn-src-ai-mod-rs-coalesce_same_role_messages-29), [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-209), [`consume_gemini_sse_stream`](#fn-src-ai-gemini-rs-consume_gemini_sse_stream-167)
- **Called by**: [`stream`](#fn-src-ai-gemini-rs-stream-13), [`[test] streams_native_tool_use_and_emits_canonical_xml`](#fn-src-ai-anthropic-rs-streams_native_tool_use_and_emits_canonical_xml-449), [`[test] retries_without_tools_on_http_400_rejection`](#fn-src-ai-anthropic-rs-retries_without_tools_on_http_400_rejection-525), [`[test] streams_thought_text_and_function_call_as_canonical_xml`](#fn-src-ai-gemini-rs-streams_thought_text_and_function_call_as_canonical_xml-419)

<a id="fn-src-ai-gemini-rs-consume_gemini_sse_stream-167"></a>

#### `consume_gemini_sse_stream` — `private` ([L167–L302](../../../../src/hyprpilot/ai/gemini.rs.html#167))

```rust,ignore
async fn consume_gemini_sse_stream( resp: reqwest::Response, tx: &mpsc::UnboundedSender<StreamEvent>, ) -> Result<ResponseStats>
```

- **What it does**: Executes `consume gemini sse stream`; calls `ResponseStats::merge`.
- **Calls**: [`ResponseStats::merge`](#fn-src-ai-mod-rs-responsestats-merge-68)
- **Called by**: [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31)

<a id="fn-src-ai-gemini-rs-extract_gemini_chunk-304"></a>

#### `extract_gemini_chunk` — `pub` ([L304–L343](../../../../src/hyprpilot/ai/gemini.rs.html#304))

```rust,ignore
pub fn extract_gemini_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)>
```

- **What it does**: Extracts structured items from `extract gemini chunk`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_gemini_delta`](#fn-src-ai-gemini-rs-extract_gemini_delta-345), [`[test] reports_gemini_prompt_feedback_block_reason`](#fn-src-ai-gemini-rs-reports_gemini_prompt_feedback_block_reason-412)

<a id="fn-src-ai-gemini-rs-extract_gemini_delta-345"></a>

#### `extract_gemini_delta` — `pub` ([L345–L347](../../../../src/hyprpilot/ai/gemini.rs.html#345))

```rust,ignore
pub fn extract_gemini_delta(payload: &str) -> Result<Option<String>>
```

- **What it does**: Extracts structured items from `extract gemini delta`; calls `extract_gemini_chunk`.
- **Calls**: [`extract_gemini_chunk`](#fn-src-ai-gemini-rs-extract_gemini_chunk-304)
- **Called by**: [`[test] parses_gemini_delta`](#fn-src-ai-gemini-rs-parses_gemini_delta-403)

### Unit / Integration Tests

<a id="fn-src-ai-gemini-rs-read_http_request-356"></a>
- **`read_http_request`** ([L356–L385](../../../../src/hyprpilot/ai/gemini.rs.html#356)) — Automated test verifying: read http request. Exercises: *self-contained*
<a id="fn-src-ai-gemini-rs-test_provider-387"></a>
- **`test_provider`** ([L387–L400](../../../../src/hyprpilot/ai/gemini.rs.html#387)) — Automated test verifying: test provider. Exercises: *self-contained*
<a id="fn-src-ai-gemini-rs-parses_gemini_delta-403"></a>
- **`parses_gemini_delta`** ([L403–L409](../../../../src/hyprpilot/ai/gemini.rs.html#403)) — Automated test verifying: parses gemini delta. Exercises: [`extract_gemini_delta`](#fn-src-ai-gemini-rs-extract_gemini_delta-345)
<a id="fn-src-ai-gemini-rs-reports_gemini_prompt_feedback_block_reason-412"></a>
- **`reports_gemini_prompt_feedback_block_reason`** ([L412–L416](../../../../src/hyprpilot/ai/gemini.rs.html#412)) — Automated test verifying: reports gemini prompt feedback block reason. Exercises: [`extract_gemini_chunk`](#fn-src-ai-gemini-rs-extract_gemini_chunk-304)
<a id="fn-src-ai-gemini-rs-streams_thought_text_and_function_call_as_canonical_xml-419"></a>
- **`streams_thought_text_and_function_call_as_canonical_xml`** ([L419–L486](../../../../src/hyprpilot/ai/gemini.rs.html#419)) — Automated test verifying: streams thought text and function call as canonical xml. Exercises: [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31)
<a id="fn-src-ai-gemini-rs-retries_without_tools_on_http_400_rejection-489"></a>
- **`retries_without_tools_on_http_400_rejection`** ([L489–L553](../../../../src/hyprpilot/ai/gemini.rs.html#489)) — Automated test verifying: retries without tools on http 400 rejection. Exercises: [`stream_with_tools`](#fn-src-ai-gemini-rs-stream_with_tools-31)

<a id="file-src-ai-models-rs"></a>

## File: `src/ai/models.rs` (467 lines) — [View Full Source](../../../../src/hyprpilot/ai/models.rs.html)

### Data Structures, Enums & Constants

- **`struct FetchedModels`** (`pub`, [L9–L12](../../../../src/hyprpilot/ai/models.rs.html#9))
  - *Fields*: `models: Vec<String>`, `recommended: Option<String>`
- **`const MAX_MODEL_PAGES`** (`private`, [L127–L127](../../../../src/hyprpilot/ai/models.rs.html#127))
- **`struct ModelCandidate`** (`private`, [L148–L151](../../../../src/hyprpilot/ai/models.rs.html#148))
  - *Fields*: `id: String`, `is_free_pricing: bool`
- **`enum ModelTier`** (`pub`, [L404–L413](../../../../src/hyprpilot/ai/models.rs.html#404))
  - *Purpose*: Relative token / cost footprint tier for a model, used to color-code model pickers consistently across both the GTK4 GUI and the Ratatui TUI.
  - *Variants*: `Free`, `Fast`, `Standard`, `Flagship`

### Functions & Methods (with Call Graph)

<a id="fn-src-ai-models-rs-fetch_available_models-14"></a>

#### `fetch_available_models` — `pub` ([L14–L125](../../../../src/hyprpilot/ai/models.rs.html#14))

```rust,ignore
pub async fn fetch_available_models( client: &reqwest::Client, provider: &ProviderProfile, ) -> Result<FetchedModels>
```

- **What it does**: Asynchronously fetches `fetch available models`; calls `build_common_headers`, `parse_model_entries`, `next_page_cursor`, `score_model`.
- **Calls**: [`build_common_headers`](#fn-src-ai-mod-rs-build_common_headers-209), [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-153), [`next_page_cursor`](#fn-src-ai-models-rs-next_page_cursor-130), [`score_model`](#fn-src-ai-models-rs-score_model-251)
- **Called by**: [`spawn_daemon_fetch`](../daemon/index.html#fn-src-daemon-rs-spawn_daemon_fetch-1253), [`build_providers_page`](../gui/index.html#fn-src-ui-settings-rs-build_providers_page-1435), [`TuiClient::handle_modal_key`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-handle_modal_key-4266), [`[test] openai_models_discovery_and_sse_streaming_end_to_end`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-openai_models_discovery_and_sse_streaming_end_to_end-56)

<a id="fn-src-ai-models-rs-next_page_cursor-130"></a>

#### `next_page_cursor` — `private` ([L130–L145](../../../../src/hyprpilot/ai/models.rs.html#130))

```rust,ignore
fn next_page_cursor(json: &Value, kind: &ProviderKind) -> Option<String>
```

- **What it does**: The cursor for the next page of a model listing, if the provider reports one.
- **Calls**: *none (leaf)*
- **Called by**: [`fetch_available_models`](#fn-src-ai-models-rs-fetch_available_models-14), [`[test] next_page_cursor_follows_anthropic_and_gemini_pagination`](#fn-src-ai-models-rs-next_page_cursor_follows_anthropic_and_gemini_pagination-311)

<a id="fn-src-ai-models-rs-parse_model_entries-153"></a>

#### `parse_model_entries` — `private` ([L153–L218](../../../../src/hyprpilot/ai/models.rs.html#153))

```rust,ignore
fn parse_model_entries(json: &Value, kind: &ProviderKind, provider_id: &str) -> Vec<ModelCandidate>
```

- **What it does**: Parses input into structured types for `parse model entries`; calls `is_non_chat_gemini`, `is_non_chat_openai`, `is_non_chat_groq`.
- **Calls**: [`is_non_chat_gemini`](#fn-src-ai-models-rs-is_non_chat_gemini-240), [`is_non_chat_openai`](#fn-src-ai-models-rs-is_non_chat_openai-220), [`is_non_chat_groq`](#fn-src-ai-models-rs-is_non_chat_groq-235)
- **Called by**: [`fetch_available_models`](#fn-src-ai-models-rs-fetch_available_models-14), [`[test] picks_lightweight_gemini_model`](#fn-src-ai-models-rs-picks_lightweight_gemini_model-324), [`[test] picks_free_model_on_openrouter`](#fn-src-ai-models-rs-picks_free_model_on_openrouter-344)

<a id="fn-src-ai-models-rs-is_non_chat_openai-220"></a>

#### `is_non_chat_openai` — `private` ([L220–L233](../../../../src/hyprpilot/ai/models.rs.html#220))

```rust,ignore
fn is_non_chat_openai(id: &str) -> bool
```

- **What it does**: Executes `is non chat openai`.
- **Calls**: *none (leaf)*
- **Called by**: [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-153)

<a id="fn-src-ai-models-rs-is_non_chat_groq-235"></a>

#### `is_non_chat_groq` — `private` ([L235–L238](../../../../src/hyprpilot/ai/models.rs.html#235))

```rust,ignore
fn is_non_chat_groq(id: &str) -> bool
```

- **What it does**: Executes `is non chat groq`.
- **Calls**: *none (leaf)*
- **Called by**: [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-153)

<a id="fn-src-ai-models-rs-is_non_chat_gemini-240"></a>

#### `is_non_chat_gemini` — `private` ([L240–L248](../../../../src/hyprpilot/ai/models.rs.html#240))

```rust,ignore
fn is_non_chat_gemini(id: &str) -> bool
```

- **What it does**: Executes `is non chat gemini`.
- **Calls**: *none (leaf)*
- **Called by**: [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-153)

<a id="fn-src-ai-models-rs-score_model-251"></a>

#### `score_model` — `private` ([L251–L293](../../../../src/hyprpilot/ai/models.rs.html#251))

```rust,ignore
fn score_model(candidate: &ModelCandidate, provider_id: &str) -> i32
```

- **What it does**: Lower score = faster / cheaper / lower token footprint for simple Q&A tasks.
- **Calls**: *none (leaf)*
- **Called by**: [`fetch_available_models`](#fn-src-ai-models-rs-fetch_available_models-14), [`pick_lightweight_model`](#fn-src-ai-models-rs-pick_lightweight_model-295), [`[test] picks_free_model_on_openrouter`](#fn-src-ai-models-rs-picks_free_model_on_openrouter-344)

<a id="fn-src-ai-models-rs-pick_lightweight_model-295"></a>

#### `pick_lightweight_model` — `pub` ([L295–L304](../../../../src/hyprpilot/ai/models.rs.html#295))

```rust,ignore
pub fn pick_lightweight_model(models: &[String], provider_id: &str) -> Option<String>
```

- **What it does**: Executes `pick lightweight model`; calls `score_model`.
- **Calls**: [`score_model`](#fn-src-ai-models-rs-score_model-251)
- **Called by**: [`[test] picks_lightweight_gemini_model`](#fn-src-ai-models-rs-picks_lightweight_gemini_model-324), [`[test] picks_lightweight_openai_and_anthropic_models`](#fn-src-ai-models-rs-picks_lightweight_openai_and_anthropic_models-361)

<a id="fn-src-ai-models-rs-modeltier-label-416"></a>

#### `ModelTier::label` — `pub` ([L416–L423](../../../../src/hyprpilot/ai/models.rs.html#416))

```rust,ignore
pub fn label(self) -> &'static str
```

- **What it does**: Executes `label` on `ModelTier`.
- **Calls**: *none (leaf)*
- **Called by**: *entry point / closure / external*

<a id="fn-src-ai-models-rs-classify_model_tier-427"></a>

#### `classify_model_tier` — `pub` ([L427–L467](../../../../src/hyprpilot/ai/models.rs.html#427))

```rust,ignore
pub fn classify_model_tier(model_id: &str) -> ModelTier
```

- **What it does**: Classifies a model identifier into a `ModelTier` based on its token/cost profile.
- **Calls**: *none (leaf)*
- **Called by**: [`NativeChatPane::new_with_sync`](../gui/index.html#fn-src-ui-native_chat-rs-nativechatpane-new_with_sync-192), [`TuiClient::render_inspector_panel`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_inspector_panel-5850), [`TuiClient::render_active_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`[test] classifies_model_tiers_accurately`](#fn-src-ai-models-rs-classifies_model_tiers_accurately-385)

### Unit / Integration Tests

<a id="fn-src-ai-models-rs-next_page_cursor_follows_anthropic_and_gemini_pagination-311"></a>
- **`next_page_cursor_follows_anthropic_and_gemini_pagination`** ([L311–L321](../../../../src/hyprpilot/ai/models.rs.html#311)) — Automated test verifying: next page cursor follows anthropic and gemini pagination. Exercises: [`next_page_cursor`](#fn-src-ai-models-rs-next_page_cursor-130)
<a id="fn-src-ai-models-rs-picks_lightweight_gemini_model-324"></a>
- **`picks_lightweight_gemini_model`** ([L324–L341](../../../../src/hyprpilot/ai/models.rs.html#324)) — Automated test verifying: picks lightweight gemini model. Exercises: [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-153), [`pick_lightweight_model`](#fn-src-ai-models-rs-pick_lightweight_model-295)
<a id="fn-src-ai-models-rs-picks_free_model_on_openrouter-344"></a>
- **`picks_free_model_on_openrouter`** ([L344–L358](../../../../src/hyprpilot/ai/models.rs.html#344)) — Automated test verifying: picks free model on openrouter. Exercises: [`parse_model_entries`](#fn-src-ai-models-rs-parse_model_entries-153), [`score_model`](#fn-src-ai-models-rs-score_model-251)
<a id="fn-src-ai-models-rs-picks_lightweight_openai_and_anthropic_models-361"></a>
- **`picks_lightweight_openai_and_anthropic_models`** ([L361–L382](../../../../src/hyprpilot/ai/models.rs.html#361)) — Automated test verifying: picks lightweight openai and anthropic models. Exercises: [`pick_lightweight_model`](#fn-src-ai-models-rs-pick_lightweight_model-295)
<a id="fn-src-ai-models-rs-classifies_model_tiers_accurately-385"></a>
- **`classifies_model_tiers_accurately`** ([L385–L398](../../../../src/hyprpilot/ai/models.rs.html#385)) — Automated test verifying: classifies model tiers accurately. Exercises: [`classify_model_tier`](#fn-src-ai-models-rs-classify_model_tier-427)

<a id="file-src-preview-rs"></a>

## File: `src/preview.rs` (337 lines) — [View Full Source](../../../../src/hyprpilot/preview.rs.html)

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
- **Called by**: [`PreviewPane::open_file`](../gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-522), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-10019), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-10050), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-10093), [`[test] detects_all_supported_preview_extensions`](#fn-src-preview-rs-detects_all_supported_preview_extensions-311), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-258)

<a id="fn-src-preview-rs-expand_user_path-40"></a>

#### `expand_user_path` — `pub` ([L40–L54](../../../../src/hyprpilot/preview.rs.html#40))

```rust,ignore
pub fn expand_user_path(raw: &str) -> PathBuf
```

- **What it does**: Executes `expand user path`.
- **Calls**: *none (leaf)*
- **Called by**: [`build_main_window_inner`](../gui/index.html#fn-src-ui-window-rs-build_main_window_inner-143), [`start_ipc_server`](../gui/index.html#fn-src-ui-window-rs-start_ipc_server-1590), [`PreviewPane::wire_signals`](../gui/index.html#fn-src-ui-preview-rs-previewpane-wire_signals-420), [`TuiClient::execute_vim_command`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::open_markdown_viewer`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_markdown_viewer-4180), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-10050), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-10093), [`src/bin/hyprpilot-tui.rs::main`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-main-10215)

<a id="fn-src-preview-rs-inspect_pdf-56"></a>

#### `inspect_pdf` — `pub` ([L56–L72](../../../../src/hyprpilot/preview.rs.html#56))

```rust,ignore
pub fn inspect_pdf(path: &Path) -> Result<PdfInfo>
```

- **What it does**: Executes `inspect pdf`; calls `parse_pdfinfo_output`.
- **Calls**: [`parse_pdfinfo_output`](#fn-src-preview-rs-parse_pdfinfo_output-74)
- **Called by**: [`PreviewPane::open_file`](../gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-522), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-10019), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-10050), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-10093)

<a id="fn-src-preview-rs-parse_pdfinfo_output-74"></a>

#### `parse_pdfinfo_output` — `pub` ([L74–L90](../../../../src/hyprpilot/preview.rs.html#74))

```rust,ignore
pub fn parse_pdfinfo_output(text: &str) -> PdfInfo
```

- **What it does**: Parses input into structured types for `parse pdfinfo output`.
- **Calls**: *none (leaf)*
- **Called by**: [`inspect_pdf`](#fn-src-preview-rs-inspect_pdf-56), [`[test] parses_pdfinfo_metadata`](#fn-src-preview-rs-parses_pdfinfo_metadata-321), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-258)

<a id="fn-src-preview-rs-render_pdf_page_png-92"></a>

#### `render_pdf_page_png` — `pub` ([L92–L169](../../../../src/hyprpilot/preview.rs.html#92))

```rust,ignore
pub fn render_pdf_page_png( pdf_path: &Path, page: u32, dpi: u32, out_dir: &Path, ) -> Result<PathBuf>
```

- **What it does**: Renders `render pdf page png`.
- **Calls**: *none (leaf)*
- **Called by**: [`PreviewPane::refresh_current_pdf`](../gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750), [`preview_file_terminal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-preview_file_terminal-10093)

<a id="fn-src-preview-rs-extract_pdf_text-171"></a>

#### `extract_pdf_text` — `pub` ([L171–L173](../../../../src/hyprpilot/preview.rs.html#171))

```rust,ignore
pub fn extract_pdf_text(pdf_path: &Path, page: Option<u32>) -> Result<String>
```

- **What it does**: Extracts structured items from `extract pdf text`; calls `extract_pdf_text_inner`.
- **Calls**: [`extract_pdf_text_inner`](#fn-src-preview-rs-extract_pdf_text_inner-184)
- **Called by**: [`PreviewPane::refresh_current_pdf`](../gui/index.html#fn-src-ui-preview-rs-previewpane-refresh_current_pdf-750), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-10019), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-10050)

<a id="fn-src-preview-rs-extract_pdf_text_range-176"></a>

#### `extract_pdf_text_range` — `pub` ([L176–L182](../../../../src/hyprpilot/preview.rs.html#176))

```rust,ignore
pub fn extract_pdf_text_range( pdf_path: &Path, first_page: u32, last_page: u32, ) -> Result<String>
```

- **What it does**: Extracts plain text from an inclusive 1-based page range `[first_page..=last_page]` of a PDF.
- **Calls**: [`extract_pdf_text_inner`](#fn-src-preview-rs-extract_pdf_text_inner-184)
- **Called by**: *entry point / closure / external*

<a id="fn-src-preview-rs-extract_pdf_text_inner-184"></a>

#### `extract_pdf_text_inner` — `private` ([L184–L205](../../../../src/hyprpilot/preview.rs.html#184))

```rust,ignore
fn extract_pdf_text_inner(pdf_path: &Path, range: Option<(u32, u32)>) -> Result<String>
```

- **What it does**: Extracts structured items from `extract pdf text inner`.
- **Calls**: *none (leaf)*
- **Called by**: [`extract_pdf_text`](#fn-src-preview-rs-extract_pdf_text-171), [`extract_pdf_text_range`](#fn-src-preview-rs-extract_pdf_text_range-176)

<a id="fn-src-preview-rs-wrap_svg_as_html-208"></a>

#### `wrap_svg_as_html` — `pub` ([L208–L216](../../../../src/hyprpilot/preview.rs.html#208))

```rust,ignore
pub fn wrap_svg_as_html(svg: &str) -> String
```

- **What it does**: Wraps raw SVG markup inside a clean centered HTML document for crisp WebKit rendering.
- **Calls**: *none (leaf)*
- **Called by**: [`build_inline_preview`](../gui/index.html#fn-src-ui-markdown_gtk-rs-build_inline_preview-1087), [`PreviewPane::open_file`](../gui/index.html#fn-src-ui-preview-rs-previewpane-open_file-522), [`PreviewPane::preview_inline`](../gui/index.html#fn-src-ui-preview-rs-previewpane-preview_inline-669), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-258)

<a id="fn-src-preview-rs-html_to_readable_markdown-219"></a>

#### `html_to_readable_markdown` — `pub` ([L219–L304](../../../../src/hyprpilot/preview.rs.html#219))

```rust,ignore
pub fn html_to_readable_markdown(html: &str) -> String
```

- **What it does**: Lightweight HTML-to-text/Markdown helper for terminal preview fallback.
- **Calls**: *none (leaf)*
- **Called by**: [`TuiClient::open_preview_full_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-4201), [`TuiClient::render_preview_panel`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5665), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-10019), [`read_stdin_or_path_markdown`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-read_stdin_or_path_markdown-10050), [`[test] strips_scripts_and_converts_html_headings_for_terminal`](#fn-src-preview-rs-strips_scripts_and_converts_html_headings_for_terminal-329), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-258)

### Unit / Integration Tests

<a id="fn-src-preview-rs-detects_all_supported_preview_extensions-311"></a>
- **`detects_all_supported_preview_extensions`** ([L311–L318](../../../../src/hyprpilot/preview.rs.html#311)) — Automated test verifying: detects all supported preview extensions. Exercises: [`detect_preview_kind`](#fn-src-preview-rs-detect_preview_kind-24)
<a id="fn-src-preview-rs-parses_pdfinfo_metadata-321"></a>
- **`parses_pdfinfo_metadata`** ([L321–L326](../../../../src/hyprpilot/preview.rs.html#321)) — Automated test verifying: parses pdfinfo metadata. Exercises: [`parse_pdfinfo_output`](#fn-src-preview-rs-parse_pdfinfo_output-74)
<a id="fn-src-preview-rs-strips_scripts_and_converts_html_headings_for_terminal-329"></a>
- **`strips_scripts_and_converts_html_headings_for_terminal`** ([L329–L336](../../../../src/hyprpilot/preview.rs.html#329)) — Automated test verifying: strips scripts and converts html headings for terminal. Exercises: [`html_to_readable_markdown`](#fn-src-preview-rs-html_to_readable_markdown-219)

<a id="file-src-markdown-rs"></a>

## File: `src/markdown.rs` (1342 lines) — [View Full Source](../../../../src/hyprpilot/markdown.rs.html)

> CommonMark / GFM Markdown renderer for Ratatui `Line`s and 24-bit ANSI terminal output.

### Data Structures, Enums & Constants

- **`enum ToolStatusKind`** (`private`, [L233–L238](../../../../src/hyprpilot/markdown.rs.html#233))
  - *Variants*: `Ok`, `Blocked`, `Rejected`, `Failed`
- **`struct ParsedToolCard`** (`private`, [L240–L247](../../../../src/hyprpilot/markdown.rs.html#240))
  - *Fields*: `status: ToolStatusKind`, `verb: &'static str`, `summary: String`, `lang: String`, `output: Option<String>`, `no_output: bool`
- **`enum ListKind`** (`private`, [L364–L367](../../../../src/hyprpilot/markdown.rs.html#364))
  - *Variants*: `Unordered`, `Ordered`
- **`struct Renderer`** (`private`, [L369–L393](../../../../src/hyprpilot/markdown.rs.html#369))
  - *Fields*: `out: Vec<Line<'static>>`, `prefix: Option<Span<'static>>`, `max_width: usize`, `cur_spans: Vec<Span<'static>>`, `bold: bool`, `italic: bool`, `strike: bool`, `heading: Option<HeadingLevel>`, `blockquote_depth: usize`, `list_stack: Vec<ListKind>`, `pending_list_marker: Option<Vec<Span<'static>>>`, `in_code_block: bool`, `code_lang: String`, `code_buf: String`, `in_table: bool`, `table_header: Vec<String>`, `table_rows: Vec<Vec<String>>`, `cur_row: Vec<String>`, `cur_cell: String`, `in_table_head: bool`, `link_url: Option<String>`, `compact_tool_cards: bool`, `anim_tick: Option<usize>`

### Functions & Methods (with Call Graph)

<a id="fn-src-markdown-rs-render_markdown_lines_cached-16"></a>

#### `render_markdown_lines_cached` — `pub` ([L16–L22](../../../../src/hyprpilot/markdown.rs.html#16))

```rust,ignore
pub fn render_markdown_lines_cached( input: &str, line_prefix: Option<Span<'static>>, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Renders CommonMark / GFM Markdown into colorful Ratatui `Line`s. `line_prefix` (if provided) is prepended to every output line (e.g. a colored quote bar). `render_markdown_lines` with a small per-thread memo keyed by (content, prefix, width). The TUI redraws every ~45 ms; re-parsing every stored message each frame made long transcripts sluggish. Finished messages never change, so their lines are reused until the width changes. The memo is bounded and simply cleared when full.
- **Calls**: [`render_markdown_lines_cached_with_options`](#fn-src-markdown-rs-render_markdown_lines_cached_with_options-24)
- **Called by**: [`[test] pad_and_truncate_use_display_width`](#fn-src-markdown-rs-pad_and_truncate_use_display_width-1229)

<a id="fn-src-markdown-rs-render_markdown_lines_cached_with_options-24"></a>

#### `render_markdown_lines_cached_with_options` — `pub` ([L24–L55](../../../../src/hyprpilot/markdown.rs.html#24))

```rust,ignore
pub fn render_markdown_lines_cached_with_options( input: &str, line_prefix: Option<Span<'static>>, max_width: usize, compact_tool_cards: bool, ) -> Vec<Line<'static>>
```

- **What it does**: Renders `render markdown lines cached with options`; calls `ToolTagStreamFilter::finish`, `render_markdown_lines_with_options`.
- **Calls**: [`ToolTagStreamFilter::finish`](../daemon/index.html#fn-src-daemon-rs-tooltagstreamfilter-finish-2622), [`render_markdown_lines_with_options`](#fn-src-markdown-rs-render_markdown_lines_with_options-65)
- **Called by**: [`render_styled_message_with_anim`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9607), [`render_markdown_lines_cached`](#fn-src-markdown-rs-render_markdown_lines_cached-16)

<a id="fn-src-markdown-rs-render_markdown_lines-57"></a>

#### `render_markdown_lines` — `pub` ([L57–L63](../../../../src/hyprpilot/markdown.rs.html#57))

```rust,ignore
pub fn render_markdown_lines( input: &str, line_prefix: Option<Span<'static>>, max_width: usize, ) -> Vec<Line<'static>>
```

- **What it does**: Renders `render markdown lines`; calls `render_markdown_lines_with_options`.
- **Calls**: [`render_markdown_lines_with_options`](#fn-src-markdown-rs-render_markdown_lines_with_options-65)
- **Called by**: [`TuiClient::execute_vim_command`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-execute_vim_command-3291), [`TuiClient::open_preview_full_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-open_preview_full_modal-4201), [`TuiClient::render_preview_panel`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_preview_panel-5665), [`TuiClient::render_active_modal`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-tuiclient-render_active_modal-7099), [`load_preview_lines_for_tui`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-load_preview_lines_for_tui-10019), [`run_file_viewer`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-run_file_viewer-10123), [`render_markdown_ansi`](#fn-src-markdown-rs-render_markdown_ansi-146), [`[test] renders_gfm_tables_code_lists_and_quotes`](#fn-src-markdown-rs-renders_gfm_tables_code_lists_and_quotes-1240), [`[test] renders_unclosed_streaming_code_block`](#fn-src-markdown-rs-renders_unclosed_streaming_code_block-1265), [`[test] renders_claude_style_tool_cards_and_diff_and_bold_headings`](#fn-src-markdown-rs-renders_claude_style_tool_cards_and_diff_and_bold_headings-1278)

<a id="fn-src-markdown-rs-render_markdown_lines_with_options-65"></a>

#### `render_markdown_lines_with_options` — `pub` ([L65–L72](../../../../src/hyprpilot/markdown.rs.html#65))

```rust,ignore
pub fn render_markdown_lines_with_options( input: &str, line_prefix: Option<Span<'static>>, max_width: usize, compact_tool_cards: bool, ) -> Vec<Line<'static>>
```

- **What it does**: Renders `render markdown lines with options`; calls `render_markdown_lines_with_trace_anim`.
- **Calls**: [`render_markdown_lines_with_trace_anim`](#fn-src-markdown-rs-render_markdown_lines_with_trace_anim-74)
- **Called by**: [`render_markdown_lines_cached_with_options`](#fn-src-markdown-rs-render_markdown_lines_cached_with_options-24), [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-57), [`[test] renders_execution_graph_and_compacts_tool_output_on_demand`](#fn-src-markdown-rs-renders_execution_graph_and_compacts_tool_output_on_demand-1301)

<a id="fn-src-markdown-rs-render_markdown_lines_with_trace_anim-74"></a>

#### `render_markdown_lines_with_trace_anim` — `pub` ([L74–L143](../../../../src/hyprpilot/markdown.rs.html#74))

```rust,ignore
pub fn render_markdown_lines_with_trace_anim( input: &str, line_prefix: Option<Span<'static>>, max_width: usize, compact_tool_cards: bool, anim_tick: Option<usize>, ) -> Vec<Line<'static>>
```

- **What it does**: Renders `render markdown lines with trace anim`; calls `Renderer::emit_tool_card`, `Renderer::handle_event`, `Renderer::emit_code_line`, `Renderer::render_table`.
- **Calls**: [`Renderer::emit_tool_card`](#fn-src-markdown-rs-renderer-emit_tool_card-754), [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-396), [`Renderer::emit_code_line`](#fn-src-markdown-rs-renderer-emit_code_line-1040), [`Renderer::render_table`](#fn-src-markdown-rs-renderer-render_table-1124), [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-727), [`try_consume_tool_card`](#fn-src-markdown-rs-try_consume_tool_card-249)
- **Called by**: [`render_styled_message_with_anim`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-render_styled_message_with_anim-9607), [`render_markdown_lines_with_options`](#fn-src-markdown-rs-render_markdown_lines_with_options-65), [`[test] renders_execution_graph_and_compacts_tool_output_on_demand`](#fn-src-markdown-rs-renders_execution_graph_and_compacts_tool_output_on_demand-1301)

<a id="fn-src-markdown-rs-render_markdown_ansi-146"></a>

#### `render_markdown_ansi` — `pub` ([L146–L149](../../../../src/hyprpilot/markdown.rs.html#146))

```rust,ignore
pub fn render_markdown_ansi(input: &str, max_width: usize) -> String
```

- **What it does**: Renders Markdown to a 24-bit/ANSI colored string suitable for printing to stdout.
- **Calls**: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-57), [`lines_to_ansi`](#fn-src-markdown-rs-lines_to_ansi-151)
- **Called by**: [`render_file_stdout`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-render_file_stdout-10083), [`[test] ansi_renderer_emits_escape_codes`](#fn-src-markdown-rs-ansi_renderer_emits_escape_codes-1257), [`[test] chat_history_regenerate_and_markdown_pipeline`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-chat_history_regenerate_and_markdown_pipeline-226), [`[test] preview_engine_detects_formats_and_renders_html_and_svg`](../storage_and_hyprland/index.html#fn-tests-behavior_integration-rs-preview_engine_detects_formats_and_renders_html_and_svg-258)

<a id="fn-src-markdown-rs-lines_to_ansi-151"></a>

#### `lines_to_ansi` — `pub` ([L151–L169](../../../../src/hyprpilot/markdown.rs.html#151))

```rust,ignore
pub fn lines_to_ansi(lines: &[Line<'_>]) -> String
```

- **What it does**: Executes `lines to ansi`; calls `write_ansi_prefix`.
- **Calls**: [`write_ansi_prefix`](#fn-src-markdown-rs-write_ansi_prefix-171)
- **Called by**: [`render_markdown_ansi`](#fn-src-markdown-rs-render_markdown_ansi-146)

<a id="fn-src-markdown-rs-write_ansi_prefix-171"></a>

#### `write_ansi_prefix` — `private` ([L171–L203](../../../../src/hyprpilot/markdown.rs.html#171))

```rust,ignore
fn write_ansi_prefix(out: &mut String, style: Style)
```

- **What it does**: Executes `write ansi prefix`; calls `color_to_ansi`.
- **Calls**: [`color_to_ansi`](#fn-src-markdown-rs-color_to_ansi-205)
- **Called by**: [`lines_to_ansi`](#fn-src-markdown-rs-lines_to_ansi-151)

<a id="fn-src-markdown-rs-color_to_ansi-205"></a>

#### `color_to_ansi` — `private` ([L205–L231](../../../../src/hyprpilot/markdown.rs.html#205))

```rust,ignore
fn color_to_ansi(c: Color, is_bg: bool) -> String
```

- **What it does**: Executes `color to ansi`.
- **Calls**: *none (leaf)*
- **Called by**: [`write_ansi_prefix`](#fn-src-markdown-rs-write_ansi_prefix-171)

<a id="fn-src-markdown-rs-try_consume_tool_card-249"></a>

#### `try_consume_tool_card` — `private` ([L249–L344](../../../../src/hyprpilot/markdown.rs.html#249))

```rust,ignore
fn try_consume_tool_card(events: &[Event<'_>], start: usize) -> Option<(ParsedToolCard, usize)>
```

- **What it does**: Executes `try consume tool card`.
- **Calls**: *none (leaf)*
- **Called by**: [`render_markdown_lines_with_trace_anim`](#fn-src-markdown-rs-render_markdown_lines_with_trace_anim-74)

<a id="fn-src-markdown-rs-diff_line_style-346"></a>

#### `diff_line_style` — `private` ([L346–L362](../../../../src/hyprpilot/markdown.rs.html#346))

```rust,ignore
fn diff_line_style(line: &str) -> Style
```

- **What it does**: Executes `diff line style`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::emit_tool_card`](#fn-src-markdown-rs-renderer-emit_tool_card-754), [`Renderer::emit_code_line`](#fn-src-markdown-rs-renderer-emit_code_line-1040)

<a id="fn-src-markdown-rs-renderer-handle_event-396"></a>

#### `Renderer::handle_event` — `private` ([L396–L455](../../../../src/hyprpilot/markdown.rs.html#396))

```rust,ignore
fn handle_event(&mut self, ev: Event<'_>)
```

- **What it does**: Dispatches and processes `handle event` on `Renderer`; calls `Renderer::start_tag`, `Renderer::end_tag`, `Renderer::push_text`, `Renderer::push_inline_code`.
- **Calls**: [`Renderer::start_tag`](#fn-src-markdown-rs-renderer-start_tag-457), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-552), [`Renderer::push_text`](#fn-src-markdown-rs-renderer-push_text-699), [`Renderer::push_inline_code`](#fn-src-markdown-rs-renderer-push_inline_code-713), [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-727), [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-734), [`Renderer::emit_blank`](#fn-src-markdown-rs-renderer-emit_blank-744), [`Renderer::ensure_line_prefix`](#fn-src-markdown-rs-renderer-ensure_line_prefix-684)
- **Called by**: [`render_markdown_lines_with_trace_anim`](#fn-src-markdown-rs-render_markdown_lines_with_trace_anim-74)

<a id="fn-src-markdown-rs-renderer-start_tag-457"></a>

#### `Renderer::start_tag` — `private` ([L457–L550](../../../../src/hyprpilot/markdown.rs.html#457))

```rust,ignore
fn start_tag(&mut self, tag: Tag<'_>)
```

- **What it does**: Executes `start tag` on `Renderer`; calls `Renderer::flush_line`, `Renderer::emit_line`.
- **Calls**: [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-727), [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-734)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-396)

<a id="fn-src-markdown-rs-renderer-end_tag-552"></a>

#### `Renderer::end_tag` — `private` ([L552–L644](../../../../src/hyprpilot/markdown.rs.html#552))

```rust,ignore
fn end_tag(&mut self, tag: TagEnd)
```

- **What it does**: Executes `end tag` on `Renderer`; calls `Renderer::flush_line`, `Renderer::emit_blank`, `Renderer::emit_tool_trace`, `Renderer::emit_code_line`.
- **Calls**: [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-727), [`Renderer::emit_blank`](#fn-src-markdown-rs-renderer-emit_blank-744), [`Renderer::emit_tool_trace`](#fn-src-markdown-rs-renderer-emit_tool_trace-841), [`Renderer::emit_code_line`](#fn-src-markdown-rs-renderer-emit_code_line-1040), [`Renderer::render_table`](#fn-src-markdown-rs-renderer-render_table-1124)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-396)

<a id="fn-src-markdown-rs-renderer-current_style-646"></a>

#### `Renderer::current_style` — `private` ([L646–L682](../../../../src/hyprpilot/markdown.rs.html#646))

```rust,ignore
fn current_style(&self) -> Style
```

- **What it does**: Executes `current style` on `Renderer`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::push_text`](#fn-src-markdown-rs-renderer-push_text-699)

<a id="fn-src-markdown-rs-renderer-ensure_line_prefix-684"></a>

#### `Renderer::ensure_line_prefix` — `private` ([L684–L697](../../../../src/hyprpilot/markdown.rs.html#684))

```rust,ignore
fn ensure_line_prefix(&mut self)
```

- **What it does**: Executes `ensure line prefix` on `Renderer`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-396), [`Renderer::push_text`](#fn-src-markdown-rs-renderer-push_text-699), [`Renderer::push_inline_code`](#fn-src-markdown-rs-renderer-push_inline_code-713)

<a id="fn-src-markdown-rs-renderer-push_text-699"></a>

#### `Renderer::push_text` — `private` ([L699–L711](../../../../src/hyprpilot/markdown.rs.html#699))

```rust,ignore
fn push_text(&mut self, text: &str)
```

- **What it does**: Executes `push text` on `Renderer`; calls `Renderer::ensure_line_prefix`, `Renderer::current_style`.
- **Calls**: [`Renderer::ensure_line_prefix`](#fn-src-markdown-rs-renderer-ensure_line_prefix-684), [`Renderer::current_style`](#fn-src-markdown-rs-renderer-current_style-646)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-396)

<a id="fn-src-markdown-rs-renderer-push_inline_code-713"></a>

#### `Renderer::push_inline_code` — `private` ([L713–L725](../../../../src/hyprpilot/markdown.rs.html#713))

```rust,ignore
fn push_inline_code(&mut self, code: &str)
```

- **What it does**: Executes `push inline code` on `Renderer`; calls `Renderer::ensure_line_prefix`.
- **Calls**: [`Renderer::ensure_line_prefix`](#fn-src-markdown-rs-renderer-ensure_line_prefix-684)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-396)

<a id="fn-src-markdown-rs-renderer-flush_line-727"></a>

#### `Renderer::flush_line` — `private` ([L727–L732](../../../../src/hyprpilot/markdown.rs.html#727))

```rust,ignore
fn flush_line(&mut self)
```

- **What it does**: Executes `flush line` on `Renderer`; calls `Renderer::emit_line`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-734)
- **Called by**: [`render_markdown_lines_with_trace_anim`](#fn-src-markdown-rs-render_markdown_lines_with_trace_anim-74), [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-396), [`Renderer::start_tag`](#fn-src-markdown-rs-renderer-start_tag-457), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-552), [`Renderer::emit_tool_card`](#fn-src-markdown-rs-renderer-emit_tool_card-754), [`Renderer::emit_tool_trace`](#fn-src-markdown-rs-renderer-emit_tool_trace-841)

<a id="fn-src-markdown-rs-renderer-emit_line-734"></a>

#### `Renderer::emit_line` — `private` ([L734–L742](../../../../src/hyprpilot/markdown.rs.html#734))

```rust,ignore
fn emit_line(&mut self, mut spans: Vec<Span<'static>>)
```

- **What it does**: Executes `emit line` on `Renderer`.
- **Calls**: *none (leaf)*
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-396), [`Renderer::start_tag`](#fn-src-markdown-rs-renderer-start_tag-457), [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-727), [`Renderer::emit_blank`](#fn-src-markdown-rs-renderer-emit_blank-744), [`Renderer::emit_tool_card`](#fn-src-markdown-rs-renderer-emit_tool_card-754), [`Renderer::emit_tool_trace`](#fn-src-markdown-rs-renderer-emit_tool_trace-841), [`Renderer::emit_code_line`](#fn-src-markdown-rs-renderer-emit_code_line-1040), [`Renderer::render_table`](#fn-src-markdown-rs-renderer-render_table-1124), [`Renderer::emit_table_row`](#fn-src-markdown-rs-renderer-emit_table_row-1174)

<a id="fn-src-markdown-rs-renderer-emit_blank-744"></a>

#### `Renderer::emit_blank` — `private` ([L744–L752](../../../../src/hyprpilot/markdown.rs.html#744))

```rust,ignore
fn emit_blank(&mut self)
```

- **What it does**: Executes `emit blank` on `Renderer`; calls `Renderer::emit_line`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-734)
- **Called by**: [`Renderer::handle_event`](#fn-src-markdown-rs-renderer-handle_event-396), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-552), [`Renderer::emit_tool_card`](#fn-src-markdown-rs-renderer-emit_tool_card-754), [`Renderer::emit_tool_trace`](#fn-src-markdown-rs-renderer-emit_tool_trace-841)

<a id="fn-src-markdown-rs-renderer-emit_tool_card-754"></a>

#### `Renderer::emit_tool_card` — `private` ([L754–L839](../../../../src/hyprpilot/markdown.rs.html#754))

```rust,ignore
fn emit_tool_card(&mut self, card: &ParsedToolCard, compact: bool)
```

- **What it does**: Executes `emit tool card` on `Renderer`; calls `Renderer::flush_line`, `Renderer::emit_line`, `Renderer::emit_blank`, `diff_line_style`.
- **Calls**: [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-727), [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-734), [`Renderer::emit_blank`](#fn-src-markdown-rs-renderer-emit_blank-744), [`diff_line_style`](#fn-src-markdown-rs-diff_line_style-346)
- **Called by**: [`render_markdown_lines_with_trace_anim`](#fn-src-markdown-rs-render_markdown_lines_with_trace_anim-74)

<a id="fn-src-markdown-rs-renderer-emit_tool_trace-841"></a>

#### `Renderer::emit_tool_trace` — `private` ([L841–L1038](../../../../src/hyprpilot/markdown.rs.html#841))

```rust,ignore
fn emit_tool_trace(&mut self, nodes: &[crate::agent::ToolTraceNode], compact: bool)
```

- **What it does**: Executes `emit tool trace` on `Renderer`; calls `Renderer::flush_line`, `Renderer::emit_line`, `Renderer::emit_blank`.
- **Calls**: [`Renderer::flush_line`](#fn-src-markdown-rs-renderer-flush_line-727), [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-734), [`Renderer::emit_blank`](#fn-src-markdown-rs-renderer-emit_blank-744)
- **Called by**: [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-552)

<a id="fn-src-markdown-rs-renderer-emit_code_line-1040"></a>

#### `Renderer::emit_code_line` — `private` ([L1040–L1122](../../../../src/hyprpilot/markdown.rs.html#1040))

```rust,ignore
fn emit_code_line(&mut self, line: &str)
```

- **What it does**: Executes `emit code line` on `Renderer`; calls `Renderer::emit_line`, `diff_line_style`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-734), [`diff_line_style`](#fn-src-markdown-rs-diff_line_style-346)
- **Called by**: [`render_markdown_lines_with_trace_anim`](#fn-src-markdown-rs-render_markdown_lines_with_trace_anim-74), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-552)

<a id="fn-src-markdown-rs-renderer-render_table-1124"></a>

#### `Renderer::render_table` — `private` ([L1124–L1172](../../../../src/hyprpilot/markdown.rs.html#1124))

```rust,ignore
fn render_table(&mut self)
```

- **What it does**: Renders `render table` on `Renderer`; calls `Renderer::emit_line`, `Renderer::emit_table_row`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-734), [`Renderer::emit_table_row`](#fn-src-markdown-rs-renderer-emit_table_row-1174)
- **Called by**: [`render_markdown_lines_with_trace_anim`](#fn-src-markdown-rs-render_markdown_lines_with_trace_anim-74), [`Renderer::end_tag`](#fn-src-markdown-rs-renderer-end_tag-552)

<a id="fn-src-markdown-rs-renderer-emit_table_row-1174"></a>

#### `Renderer::emit_table_row` — `private` ([L1174–L1191](../../../../src/hyprpilot/markdown.rs.html#1174))

```rust,ignore
fn emit_table_row(&mut self, row: &[String], widths: &[usize], is_header: bool)
```

- **What it does**: Executes `emit table row` on `Renderer`; calls `Renderer::emit_line`, `pad_or_truncate`.
- **Calls**: [`Renderer::emit_line`](#fn-src-markdown-rs-renderer-emit_line-734), [`pad_or_truncate`](#fn-src-markdown-rs-pad_or_truncate-1195)
- **Called by**: [`Renderer::render_table`](#fn-src-markdown-rs-renderer-render_table-1124)

<a id="fn-src-markdown-rs-pad_or_truncate-1195"></a>

#### `pad_or_truncate` — `pub` ([L1195–L1207](../../../../src/hyprpilot/markdown.rs.html#1195))

```rust,ignore
pub fn pad_or_truncate(s: &str, width: usize) -> String
```

- **What it does**: Pads or truncates `s` to exactly `width` terminal columns (CJK and emoji count as two).
- **Calls**: [`truncate_to_width`](#fn-src-markdown-rs-truncate_to_width-1210)
- **Called by**: [`Renderer::emit_table_row`](#fn-src-markdown-rs-renderer-emit_table_row-1174), [`[test] pad_and_truncate_use_display_width`](#fn-src-markdown-rs-pad_and_truncate_use_display_width-1229)

<a id="fn-src-markdown-rs-truncate_to_width-1210"></a>

#### `truncate_to_width` — `pub` ([L1210–L1222](../../../../src/hyprpilot/markdown.rs.html#1210))

```rust,ignore
pub fn truncate_to_width(s: &str, max: usize) -> String
```

- **What it does**: The longest prefix of `s` that fits in `max` terminal columns.
- **Calls**: *none (leaf)*
- **Called by**: [`truncate_ellipsis`](../tui/index.html#fn-src-bin-hyprpilot-tui-rs-truncate_ellipsis-70), [`pad_or_truncate`](#fn-src-markdown-rs-pad_or_truncate-1195), [`[test] pad_and_truncate_use_display_width`](#fn-src-markdown-rs-pad_and_truncate_use_display_width-1229)

### Unit / Integration Tests

<a id="fn-src-markdown-rs-pad_and_truncate_use_display_width-1229"></a>
- **`pad_and_truncate_use_display_width`** ([L1229–L1237](../../../../src/hyprpilot/markdown.rs.html#1229)) — Automated test verifying: pad and truncate use display width. Exercises: [`pad_or_truncate`](#fn-src-markdown-rs-pad_or_truncate-1195), [`truncate_to_width`](#fn-src-markdown-rs-truncate_to_width-1210), [`render_markdown_lines_cached`](#fn-src-markdown-rs-render_markdown_lines_cached-16)
<a id="fn-src-markdown-rs-renders_gfm_tables_code_lists_and_quotes-1240"></a>
- **`renders_gfm_tables_code_lists_and_quotes`** ([L1240–L1254](../../../../src/hyprpilot/markdown.rs.html#1240)) — Automated test verifying: renders gfm tables code lists and quotes. Exercises: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-57)
<a id="fn-src-markdown-rs-ansi_renderer_emits_escape_codes-1257"></a>
- **`ansi_renderer_emits_escape_codes`** ([L1257–L1262](../../../../src/hyprpilot/markdown.rs.html#1257)) — Automated test verifying: ansi renderer emits escape codes. Exercises: [`render_markdown_ansi`](#fn-src-markdown-rs-render_markdown_ansi-146)
<a id="fn-src-markdown-rs-renders_unclosed_streaming_code_block-1265"></a>
- **`renders_unclosed_streaming_code_block`** ([L1265–L1275](../../../../src/hyprpilot/markdown.rs.html#1265)) — Automated test verifying: renders unclosed streaming code block. Exercises: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-57)
<a id="fn-src-markdown-rs-renders_claude_style_tool_cards_and_diff_and_bold_headings-1278"></a>
- **`renders_claude_style_tool_cards_and_diff_and_bold_headings`** ([L1278–L1298](../../../../src/hyprpilot/markdown.rs.html#1278)) — Automated test verifying: renders claude style tool cards and diff and bold headings. Exercises: [`render_markdown_lines`](#fn-src-markdown-rs-render_markdown_lines-57)
<a id="fn-src-markdown-rs-renders_execution_graph_and_compacts_tool_output_on_demand-1301"></a>
- **`renders_execution_graph_and_compacts_tool_output_on_demand`** ([L1301–L1341](../../../../src/hyprpilot/markdown.rs.html#1301)) — Automated test verifying: renders execution graph and compacts tool output on demand. Exercises: [`render_markdown_lines_with_options`](#fn-src-markdown-rs-render_markdown_lines_with_options-65), [`render_markdown_lines_with_trace_anim`](#fn-src-markdown-rs-render_markdown_lines_with_trace_anim-74)

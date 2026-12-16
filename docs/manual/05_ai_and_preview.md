# AI Providers, SSE Telemetry & Preview Pipelines

HyprPilot implements pure-Rust streaming adapters for all major LLM wire protocols alongside dual GUI/TUI Markdown and document preview pipelines.

![AI Streaming & Preview Pipeline](../assets/ai-pipeline.svg)

## Provider Routing & SSE Streaming ([`crate::ai`])

[`stream_chat`](crate::ai::stream_chat) dispatches by [`ProviderKind`](crate::storage::config::ProviderKind):

| Variant | Adapter | Endpoint Path | Auth Headers | Usage Telemetry |
| --- | --- | --- | --- | --- |
| `OpenAiCompatible` | [`openai_compat::stream`](crate::ai::openai_compat::stream) | `{base_url}/chat/completions` | `Authorization: Bearer <token>` (skipped if `AuthMode::None`) | `stream_options: { include_usage: true }` -> `prompt_tokens`, `completion_tokens`, `total_tokens`, `finish_reason` |
| `Anthropic` | [`anthropic::stream`](crate::ai::anthropic::stream) | `{base_url}/messages` | `x-api-key` (or `Authorization: Bearer` for `BearerToken`) + `anthropic-version: 2023-06-01` | `message_start.message.usage.input_tokens` + `message_delta.usage.output_tokens` + `stop_reason` |
| `Gemini` | [`gemini::stream`](crate::ai::gemini::stream) | `{base_url}/models/{model}:streamGenerateContent?alt=sse` | `x-goog-api-key` (or `Authorization: Bearer` for `BearerToken`) | `usageMetadata` (`promptTokenCount`, `candidatesTokenCount`, `totalTokenCount`) + `finishReason` |

All adapters feed into [`consume_sse_stream_with_stats`](crate::ai::consume_sse_stream_with_stats), which:
1. Fails fast with an HTTP status + 400-char body snippet on non-2xx responses.
2. Parses UTF-8 line-buffered `data:` SSE payloads until `[DONE]` or EOF.
3. Emits [`StreamEvent::Delta`](crate::ai::StreamEvent::Delta) incrementally and merges [`ResponseStats`](crate::ai::ResponseStats) across chunks, attaching `duration_ms` on completion.
4. Stops reading as soon as the receiver is gone (Stop pressed or chat deleted): the response is dropped, which closes the connection. The daemon also aborts the provider task on Stop.

The shared HTTP client ([`build_http_client`](crate::ai::build_http_client)) uses a 15 s connect timeout and a 300 s idle read timeout, so reasoning models that pause between events are not cut off.

### Model Discovery & Lightweight Auto-Pick ([`crate::ai::models`])

[`fetch_available_models`](crate::ai::models::fetch_available_models) queries provider model-list endpoints (`/models` for OpenAI/Anthropic/OpenRouter/Groq/DeepSeek, `/api/tags` for Ollama, `/models?key=...` for Gemini), filters out non-chat models (embeddings, TTS, whisper, moderation), and selects a fast lightweight default via [`pick_lightweight_model`](crate::ai::models::pick_lightweight_model) (e.g. `:free` models on OpenRouter, `flash-lite` on Gemini, `mini`/`nano`/`haiku` on OpenAI/Anthropic).

### Local Agent Routing & OCRia Attachments

- **Agent routing**: Settings → General → Assistant Behavior can route Agent Mode requests to a selected local OpenAI-compatible profile. Only `http(s)` loopback endpoints (`localhost`, `127.0.0.0/8`, or `[::1]`) are accepted. Ordinary chat remains on the active provider; when local routing is enabled but the endpoint is invalid or unavailable, HyprPilot reports the error and does not fall back to a cloud provider. The feature is opt-in and defaults off.
- **Document parsing**: The optional OCRia setting parses PDF and supported image attachments on the user's machine through LiteParse. Install `lit` (`cargo install liteparse`) and download the model once with `lit models pull ocria-nano`. HyprPilot runs `lit parse` with the OCRia backend, Markdown output, and a 10-page limit; the result is attached as text rather than sending the original image payload. Local extraction does not make the subsequent cloud reasoning request local; enable Agent routing separately to use a local chat model.

### Live Tool Execution Graph

Agent Mode and Web Search share a structured tool trace across the daemon, GTK GUI, and TUI. Each tool call reports its user-facing purpose and moves through preparation, approval/password wait, execution, and a terminal outcome. The GUI presents a compact expandable graph next to the existing per-tool output cards; the TUI shows the graph inline and `:trace` expands or compacts output details. Completed traces are stored with assistant replies so users can inspect them when reopening a conversation. Purpose labels describe the requested task and do not expose hidden chain-of-thought.

## Document Preview & Markdown Engines

- **Format Classification ([`detect_preview_kind`](crate::preview::detect_preview_kind))**: Maps extensions to [`PreviewKind`](crate::preview::PreviewKind): `Html` (`html`/`htm`/`xhtml`), `Svg`, `Markdown` (`md`/`markdown`/`mdx`), `Pdf`, `Image` (`png`/`jpg`/`jpeg`/`webp`/`gif`/`bmp`/`ico`/`avif`), and `CodeOrText`.
- **PDF Tooling**: Uses Poppler CLI tools: [`inspect_pdf`](crate::preview::inspect_pdf) (`pdfinfo`), [`render_pdf_page_png`](crate::preview::render_pdf_page_png) (`pdftoppm -png -singlefile` cached under `~/.local/state/hyprpilot/pdf_preview/`), and [`extract_pdf_text`](crate::preview::extract_pdf_text) (`pdftotext -layout`).
- **HTML & SVG Helpers**: [`wrap_svg_as_html`](crate::preview::wrap_svg_as_html) centers inline SVGs inside a dark viewport for WebKitGTK; [`html_to_readable_markdown`](crate::preview::html_to_readable_markdown) strips `<script>`/`<style>` blocks and maps headings/lists/code tags to Markdown for terminal rendering.
- **Terminal Markdown ([`crate::markdown`])**: Uses `pulldown-cmark` (`ENABLE_TABLES`, `ENABLE_STRIKETHROUGH`, `ENABLE_TASKLISTS`) to produce styled Ratatui `Line`s ([`render_markdown_lines`](crate::markdown::render_markdown_lines)) or 24-bit ANSI strings ([`render_markdown_ansi`](crate::markdown::render_markdown_ansi)).

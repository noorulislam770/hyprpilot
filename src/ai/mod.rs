//! Streaming AI provider clients, model discovery, and SSE token/latency telemetry.

pub mod anthropic;
pub mod gemini;
pub mod models;
pub mod openai_compat;

use anyhow::{Context, Result};
use futures_util::StreamExt;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

use crate::storage::config::{AuthMode, ProviderKind, ProviderProfile};

/// Build a shared HTTP client with bounded connect and idle read timeouts.
pub fn build_http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        // Reasoning models can pause for minutes between SSE events; a short idle timeout
        // would abort them mid-answer. Stop still cancels immediately.
        .read_timeout(Duration::from_secs(300))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

/// Coalesce consecutive turns sharing the same role (required by Anthropic/Gemini after failed prompts).
pub fn coalesce_same_role_messages(messages: &[AiMessage]) -> Vec<AiMessage> {
    let mut out: Vec<AiMessage> = Vec::with_capacity(messages.len());
    for m in messages {
        if m.role != "user" && m.role != "assistant" {
            continue;
        }
        if let Some(prev) = out.last_mut().filter(|p| p.role == m.role) {
            if !prev.content.is_empty() && !m.content.is_empty() {
                prev.content.push_str("\n\n");
            }
            prev.content.push_str(&m.content);
        } else {
            out.push(m.clone());
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct AiMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResponseStats {
    #[serde(default)]
    pub input_tokens: Option<u64>,
    #[serde(default)]
    pub output_tokens: Option<u64>,
    #[serde(default)]
    pub total_tokens: Option<u64>,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub finish_reason: Option<String>,
}

impl ResponseStats {
    pub fn merge(&mut self, other: ResponseStats) {
        if other.input_tokens.is_some() {
            self.input_tokens = other.input_tokens;
        }
        if other.output_tokens.is_some() {
            self.output_tokens = other.output_tokens;
        }
        if other.total_tokens.is_some() {
            self.total_tokens = other.total_tokens;
        }
        if other.finish_reason.is_some() {
            self.finish_reason = other.finish_reason;
        }
        if self.total_tokens.is_none() {
            if let (Some(i), Some(o)) = (self.input_tokens, self.output_tokens) {
                self.total_tokens = Some(i + o);
            }
        }
    }

    pub fn format_compact(&self) -> String {
        let mut parts = Vec::new();
        if self.duration_ms > 0 {
            parts.push(format!("{:.1}s", self.duration_ms as f64 / 1000.0));
        }
        match (self.input_tokens, self.output_tokens, self.total_tokens) {
            (Some(i), Some(o), Some(t)) => parts.push(format!("↑{i} ↓{o} ({t} tok)")),
            (Some(i), Some(o), None) => parts.push(format!("↑{i} ↓{o} tok")),
            (_, Some(o), _) => parts.push(format!("↓{o} tok")),
            (_, _, Some(t)) => parts.push(format!("{t} tok")),
            _ => {}
        }
        if let Some(ref r) = self.finish_reason {
            if !r.is_empty() {
                parts.push(r.to_ascii_lowercase());
            }
        }
        parts.join(" • ")
    }
}

/// Controls which built-in and MCP tool schemas are declared on providers supporting native tool calling.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolStreamPolicy {
    pub allow_system: bool,
    pub allow_web: bool,
    pub mcp_tools: Vec<crate::mcp::McpToolInfo>,
}

impl ToolStreamPolicy {
    pub fn any(&self) -> bool {
        self.allow_system || self.allow_web || !self.mcp_tools.is_empty()
    }
}

#[derive(Debug, Clone)]
pub enum StreamEvent {
    Delta(String),
    /// Non-text progress frame (e.g., streamed reasoning tokens or native tool-call chunks)
    /// used to keep the daemon's stall watchdog alive without leaking into visible output.
    Activity,
    Stats(ResponseStats),
    Done,
    Error(String),
}

pub async fn stream_chat(
    client: reqwest::Client,
    provider: ProviderProfile,
    system_prompt: Option<String>,
    messages: Vec<AiMessage>,
    tx: mpsc::UnboundedSender<StreamEvent>,
) {
    stream_chat_with_tools(
        client,
        provider,
        system_prompt,
        messages,
        ToolStreamPolicy::default(),
        tx,
    )
    .await;
}

pub async fn stream_chat_with_tools(
    client: reqwest::Client,
    provider: ProviderProfile,
    system_prompt: Option<String>,
    messages: Vec<AiMessage>,
    tool_policy: ToolStreamPolicy,
    tx: mpsc::UnboundedSender<StreamEvent>,
) {
    let started = Instant::now();
    let res = match provider.kind {
        ProviderKind::OpenAiCompatible => {
            openai_compat::stream_with_tools(
                &client,
                &provider,
                system_prompt.as_deref(),
                &messages,
                tool_policy,
                &tx,
            )
            .await
        }
        ProviderKind::Anthropic => {
            anthropic::stream_with_tools(
                &client,
                &provider,
                system_prompt.as_deref(),
                &messages,
                tool_policy,
                &tx,
            )
            .await
        }
        ProviderKind::Gemini => {
            gemini::stream_with_tools(
                &client,
                &provider,
                system_prompt.as_deref(),
                &messages,
                tool_policy,
                &tx,
            )
            .await
        }
    };

    match res {
        Ok(mut stats) => {
            stats.duration_ms = started.elapsed().as_millis() as u64;
            let _ = tx.send(StreamEvent::Stats(stats));
            let _ = tx.send(StreamEvent::Done);
        }
        Err(err) => {
            let _ = tx.send(StreamEvent::Error(format!("{err:#}")));
        }
    }
}

pub fn build_common_headers(provider: &ProviderProfile) -> Result<HeaderMap> {
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

    let token = provider.token.trim();
    match provider.auth_mode {
        AuthMode::ApiKey | AuthMode::BearerToken => {
            if !token.is_empty() && provider.kind == ProviderKind::OpenAiCompatible {
                let val = format!("Bearer {token}");
                headers.insert(
                    AUTHORIZATION,
                    HeaderValue::from_str(&val).context("invalid bearer token characters")?,
                );
            }
        }
        AuthMode::CustomHeaders | AuthMode::None => {}
    }

    for (k, v) in &provider.extra_headers {
        let name = HeaderName::from_bytes(k.trim().as_bytes())
            .with_context(|| format!("invalid header name '{k}'"))?;
        let val = HeaderValue::from_str(v.trim())
            .with_context(|| format!("invalid header value for '{k}'"))?;
        headers.insert(name, val);
    }

    Ok(headers)
}

/// Categories of token, quota, or context exhaustion eligible for Auto-Failover recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenFailureKind {
    QuotaOrRateLimit,
    ContextLimit,
    OutputTokenLimit,
}

/// Returns `Some(TokenFailureKind)` when an error indicates token, quota, rate-limit, credit,
/// or context-window exhaustion. Pure authentication or model-not-found errors return `None`
/// unless they explicitly mention quota/credits/tokens.
pub fn classify_token_failure_error(raw: &str) -> Option<TokenFailureKind> {
    let lower = raw.to_ascii_lowercase();
    let mentions_quota_or_tokens = [
        "insufficient_quota",
        "insufficient_credits",
        "insufficient credits",
        "insufficient balance",
        "credit balance",
        "out of credits",
        "out of tokens",
        "out of token",
        "quota",
    ]
    .iter()
    .any(|p| lower.contains(p));

    let is_pure_auth_or_missing = [
        "invalid api key",
        "invalid x-api-key",
        "api_key_invalid",
        "unauthorized",
        "authentication",
        "http 401",
        "http 404",
        "model_not_found",
        "unknown model",
    ]
    .iter()
    .any(|p| lower.contains(p));

    if is_pure_auth_or_missing && !mentions_quota_or_tokens {
        return None;
    }

    const CONTEXT_PATTERNS: &[&str] = &[
        "http 413",
        "context_length_exceeded",
        "maximum context length",
        "context window",
        "prompt is too long",
        "input is too long",
        "request too large",
        "payload too large",
        "request_too_large",
        "too many tokens",
        "token limit",
        "tokens_exceeded",
        "exceeds the maximum number of tokens",
        "reduce the length of the messages",
        "exceeds the context",
    ];
    if CONTEXT_PATTERNS.iter().any(|p| lower.contains(p)) {
        return Some(TokenFailureKind::ContextLimit);
    }

    const QUOTA_PATTERNS: &[&str] = &[
        "http 429",
        "http 402",
        "rate limit",
        "rate_limit",
        "tokens per min",
        "tokens per day",
        "tpm",
        "tpd",
        "too many requests",
        "resource_exhausted",
        "insufficient_quota",
        "quota",
        "insufficient balance",
        "insufficient_credits",
        "insufficient credits",
        "credit balance",
        "out of credits",
        "out of tokens",
        "out of token",
        "payment required",
        "billing",
    ];
    if QUOTA_PATTERNS.iter().any(|p| lower.contains(p)) {
        return Some(TokenFailureKind::QuotaOrRateLimit);
    }

    None
}

/// Returns `true` when the provider stopped generation because the output token cap was reached.
pub fn is_output_token_cutoff(stats: Option<&ResponseStats>) -> bool {
    stats
        .and_then(|s| s.finish_reason.as_deref())
        .map(|r| r.trim().to_ascii_lowercase())
        .is_some_and(|r| matches!(r.as_str(), "length" | "max_tokens"))
}

/// Extracts a positive `Retry-After` delay in seconds (rounding fractional seconds up).
pub fn extract_retry_after_secs(raw: &str) -> Option<u64> {
    let lower = raw.to_ascii_lowercase();
    let idx = lower.find("retry-after:")?;
    let rest = lower[idx + "retry-after:".len()..].trim_start();
    let tok: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    if tok.is_empty() {
        return None;
    }
    let val: f64 = tok.parse().ok()?;
    if !val.is_finite() || val <= 0.0 {
        return None;
    }
    Some(val.ceil() as u64)
}

fn truncate_chars_with_note(s: &str, max_chars: usize, note: &str) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let cut: String = s.chars().take(max_chars).collect();
    format!("{cut}{note}")
}

/// Shrinks oversized conversation history (especially older `<tool_result>` blocks) so a
/// context-window retry or provider switch can succeed without losing the user's goal or latest turns.
pub fn compact_history_for_context_limit(messages: &[AiMessage]) -> Vec<AiMessage> {
    if messages.is_empty() {
        return Vec::new();
    }
    if messages.len() == 1 {
        let mut out = vec![AiMessage {
            role: messages[0].role.clone(),
            content: truncate_chars_with_note(
                &messages[0].content,
                16_000,
                "\n... [compacted for context window] ...",
            ),
        }];
        return coalesce_same_role_messages(&std::mem::take(&mut out));
    }

    let tail_keep = 4usize.min(messages.len() - 1);
    let tail_start = messages.len() - tail_keep;
    let mut out = Vec::with_capacity(messages.len());

    for (i, m) in messages.iter().enumerate() {
        let content = if i == 0 {
            truncate_chars_with_note(
                &m.content,
                6_000,
                "\n... [compacted for context window] ...",
            )
        } else if i >= tail_start {
            if m.content.contains("<tool_result") {
                truncate_chars_with_note(
                    &m.content,
                    4_000,
                    "\n... [compacted for context window] ...",
                )
            } else {
                m.content.clone()
            }
        } else {
            let cap = if m.content.contains("<tool_result") {
                600
            } else {
                800
            };
            truncate_chars_with_note(&m.content, cap, "\n... [compacted for context window] ...")
        };
        out.push(AiMessage {
            role: m.role.clone(),
            content,
        });
    }

    coalesce_same_role_messages(&out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorRecoveryHint {
    OpenSettings,
    SwitchModel,
    Retry,
    CheckNetwork,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendlyApiError {
    pub headline: String,
    pub guidance: String,
    pub hint: ErrorRecoveryHint,
}

/// Maps raw provider/HTTP/network error strings into clear user-facing guidance and recovery actions.
pub fn classify_friendly_error(raw: &str) -> FriendlyApiError {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("tool choice is none") || lower.contains("tool_use_failed") {
        return FriendlyApiError {
            headline: "Model attempted an incompatible tool call".into(),
            guidance: "The provider rejected a native tool call from this model. Retry the prompt or switch to another model.".into(),
            hint: ErrorRecoveryHint::SwitchModel,
        };
    }
    if lower.contains("http 401")
        || lower.contains("http 403")
        || lower.contains("unauthorized")
        || lower.contains("invalid api key")
        || lower.contains("invalid x-api-key")
        || lower.contains("api_key_invalid")
        || lower.contains("authentication")
        || lower.contains("permission_denied")
    {
        return FriendlyApiError {
            headline: "Authentication failed".into(),
            guidance: "Your API key was rejected or lacks permission. Verify your credentials and active provider in Settings.".into(),
            hint: ErrorRecoveryHint::OpenSettings,
        };
    }
    if lower.contains("http 404")
        || lower.contains("model_not_found")
        || lower.contains("is not found")
        || lower.contains("not_found")
        || lower.contains("does not exist")
        || lower.contains("unknown model")
    {
        return FriendlyApiError {
            headline: "Model or endpoint not found".into(),
            guidance: "The selected model ID is unavailable on this provider. Pick another model from the selector or refresh the model list.".into(),
            hint: ErrorRecoveryHint::SwitchModel,
        };
    }
    if lower.contains("http 413")
        || lower.contains("context_length_exceeded")
        || lower.contains("maximum context length")
        || lower.contains("prompt is too long")
    {
        return FriendlyApiError {
            headline: "Context or token limit exceeded".into(),
            guidance: "This conversation exceeded the model's context window or request token limit. Enable Auto-Failover (Alt+F), start a new chat, or switch models.".into(),
            hint: ErrorRecoveryHint::SwitchModel,
        };
    }
    if lower.contains("http 402")
        || lower.contains("insufficient_credits")
        || lower.contains("insufficient balance")
    {
        return FriendlyApiError {
            headline: "Account credits or quota exhausted".into(),
            guidance: "Your provider account is out of credits or billing quota. Switch to another provider or enable Auto-Failover (Alt+F).".into(),
            hint: ErrorRecoveryHint::SwitchModel,
        };
    }
    if lower.contains("http 429")
        || lower.contains("rate limit")
        || lower.contains("rate_limit")
        || lower.contains("resource_exhausted")
        || lower.contains("too many requests")
        || lower.contains("quota")
    {
        let retry_note = extract_retry_after_note(&lower)
            .map(|s| format!(" (retry after {s})"))
            .unwrap_or_default();
        return FriendlyApiError {
            headline: format!("Rate limit or quota reached{retry_note}"),
            guidance: "Wait briefly before retrying, or switch to another model or provider.".into(),
            hint: ErrorRecoveryHint::Retry,
        };
    }
    if lower.contains("http 500")
        || lower.contains("http 502")
        || lower.contains("http 503")
        || lower.contains("http 504")
        || lower.contains("overloaded")
        || lower.contains("service unavailable")
        || lower.contains("bad gateway")
    {
        return FriendlyApiError {
            headline: "Upstream provider temporarily unavailable".into(),
            guidance: "The AI provider returned a transient server error. Wait a few seconds and press Retry.".into(),
            hint: ErrorRecoveryHint::Retry,
        };
    }
    if lower.contains("dns")
        || lower.contains("failed to lookup address")
        || lower.contains("connection refused")
        || lower.contains("error sending request")
        || lower.contains("timed out")
        || lower.contains("timeout")
        || lower.contains("stalled for")
        || lower.contains("network")
    {
        return FriendlyApiError {
            headline: "Network connection or stream timeout".into(),
            guidance: "Check your internet connection or local provider endpoint URL, then retry or switch models.".into(),
            hint: ErrorRecoveryHint::CheckNetwork,
        };
    }
    FriendlyApiError {
        headline: "Request failed".into(),
        guidance: "Review the error details below, then retry or switch model/provider.".into(),
        hint: ErrorRecoveryHint::Retry,
    }
}

fn extract_retry_after_note(lower: &str) -> Option<String> {
    let idx = lower.find("retry-after:")?;
    let rest = lower[idx + "retry-after:".len()..].trim_start();
    let tok: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '.')
        .collect();
    if tok.is_empty() {
        None
    } else if tok.chars().all(|c| c.is_ascii_digit()) {
        Some(format!("{tok}s"))
    } else {
        Some(tok)
    }
}

pub async fn consume_sse_stream_with_stats<F>(
    resp: reqwest::Response,
    tx: &mpsc::UnboundedSender<StreamEvent>,
    mut parse_data: F,
) -> Result<ResponseStats>
where
    F: FnMut(&str) -> Result<(Option<String>, Option<ResponseStats>)>,
{
    if !resp.status().is_success() {
        let status = resp.status();
        let retry_after = resp
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let body = resp.text().await.unwrap_or_default();
        let snippet: String = body.chars().take(400).collect();
        if let Some(ra) = retry_after {
            anyhow::bail!("HTTP {status} (retry-after: {ra}): {snippet}");
        }
        anyhow::bail!("HTTP {status}: {snippet}");
    }

    let mut stream = resp.bytes_stream();
    let mut raw_buf: Vec<u8> = Vec::new();
    let mut agg_stats = ResponseStats::default();

    let mut process_line = |line: &str| -> Result<bool> {
        if let Some(data) = line.strip_prefix("data:") {
            let payload = data.trim();
            if payload == "[DONE]" {
                return Ok(true);
            }
            if payload.is_empty() {
                return Ok(false);
            }
            let (delta_opt, stats_opt) = parse_data(payload)?;
            if let Some(st) = stats_opt {
                agg_stats.merge(st);
            }
            if let Some(delta) = delta_opt {
                if !delta.is_empty() && tx.send(StreamEvent::Delta(delta)).is_err() {
                    // The receiver is gone (Stop pressed or the chat was deleted): drop the
                    // HTTP response now so the provider stops generating billed tokens.
                    anyhow::bail!("stream cancelled");
                }
            }
        }
        Ok(false)
    };

    while let Some(chunk) = stream.next().await {
        let bytes = chunk.context("error reading response stream")?;
        raw_buf.extend_from_slice(&bytes);

        while let Some(pos) = raw_buf.iter().position(|&b| b == b'\n') {
            let line_bytes: Vec<u8> = raw_buf.drain(..=pos).collect();
            let line = String::from_utf8_lossy(&line_bytes[..pos])
                .trim_end_matches('\r')
                .to_string();
            if process_line(&line)? {
                return Ok(agg_stats);
            }
        }
    }

    if !raw_buf.is_empty() {
        let line = String::from_utf8_lossy(&raw_buf)
            .trim_end_matches('\r')
            .to_string();
        let _ = process_line(&line)?;
    }

    Ok(agg_stats)
}

pub async fn consume_sse_stream<F>(
    resp: reqwest::Response,
    tx: &mpsc::UnboundedSender<StreamEvent>,
    mut parse_data: F,
) -> Result<()>
where
    F: FnMut(&str) -> Result<Option<String>>,
{
    consume_sse_stream_with_stats(resp, tx, |payload| Ok((parse_data(payload)?, None)))
        .await
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_consecutive_same_role_turns() {
        let msgs = vec![
            AiMessage {
                role: "user".into(),
                content: "first failed".into(),
            },
            AiMessage {
                role: "user".into(),
                content: "retry".into(),
            },
            AiMessage {
                role: "assistant".into(),
                content: "ok".into(),
            },
        ];
        let out = coalesce_same_role_messages(&msgs);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].role, "user");
        assert_eq!(out[0].content, "first failed\n\nretry");
        assert_eq!(out[1].role, "assistant");
    }

    #[test]
    fn classifies_common_provider_errors() {
        let auth = classify_friendly_error("HTTP 401 Unauthorized: invalid api key");
        assert!(matches!(auth.hint, ErrorRecoveryHint::OpenSettings));
        let not_found = classify_friendly_error("HTTP 404 Not Found: model_not_found");
        assert!(matches!(not_found.hint, ErrorRecoveryHint::SwitchModel));
        let rate = classify_friendly_error("HTTP 429 Too Many Requests (retry-after: 15): quota exceeded");
        assert!(matches!(rate.hint, ErrorRecoveryHint::Retry));
        assert!(rate.headline.contains("15s"));
        let net = classify_friendly_error("error sending request: dns error: failed to lookup address");
        assert!(matches!(net.hint, ErrorRecoveryHint::CheckNetwork));
        let tool_err = classify_friendly_error("Tool choice is none, but model called a tool");
        assert!(matches!(tool_err.hint, ErrorRecoveryHint::SwitchModel));
        assert!(tool_err.headline.contains("incompatible tool call"));
        let ctx_err = classify_friendly_error("HTTP 413: context_length_exceeded");
        assert!(matches!(ctx_err.hint, ErrorRecoveryHint::SwitchModel));
        assert!(ctx_err.headline.contains("Context or token limit"));
        let pay_err = classify_friendly_error("HTTP 402 Payment Required: insufficient_credits");
        assert!(matches!(pay_err.hint, ErrorRecoveryHint::SwitchModel));
        assert!(pay_err.headline.contains("credits or quota"));
    }

    #[test]
    fn classifies_token_failure_errors_and_excludes_auth_or_missing_models() {
        assert_eq!(
            classify_token_failure_error("HTTP 429 Too Many Requests: Rate limit reached on TPM"),
            Some(TokenFailureKind::QuotaOrRateLimit)
        );
        assert_eq!(
            classify_token_failure_error("HTTP 429: tokens per day (TPD) limit exceeded"),
            Some(TokenFailureKind::QuotaOrRateLimit)
        );
        assert_eq!(
            classify_token_failure_error("HTTP 402 Payment Required: insufficient credits"),
            Some(TokenFailureKind::QuotaOrRateLimit)
        );
        assert_eq!(
            classify_token_failure_error("RESOURCE_EXHAUSTED: quota exceeded"),
            Some(TokenFailureKind::QuotaOrRateLimit)
        );
        assert_eq!(
            classify_token_failure_error("HTTP 413 Payload Too Large: Request too large"),
            Some(TokenFailureKind::ContextLimit)
        );
        assert_eq!(
            classify_token_failure_error("context_length_exceeded: maximum context length is 8192"),
            Some(TokenFailureKind::ContextLimit)
        );
        assert_eq!(
            classify_token_failure_error("HTTP 401 Unauthorized: invalid api key"),
            None
        );
        assert_eq!(
            classify_token_failure_error("HTTP 404 Not Found: model_not_found"),
            None
        );
        assert_eq!(
            classify_token_failure_error("error sending request: dns error"),
            None
        );
    }

    #[test]
    fn detects_output_token_cutoff_and_extracts_retry_after() {
        let len_stats = ResponseStats {
            finish_reason: Some("length".into()),
            ..Default::default()
        };
        let max_stats = ResponseStats {
            finish_reason: Some("max_tokens".into()),
            ..Default::default()
        };
        let max_upper = ResponseStats {
            finish_reason: Some("MAX_TOKENS".into()),
            ..Default::default()
        };
        let stop_stats = ResponseStats {
            finish_reason: Some("stop".into()),
            ..Default::default()
        };
        assert!(is_output_token_cutoff(Some(&len_stats)));
        assert!(is_output_token_cutoff(Some(&max_stats)));
        assert!(is_output_token_cutoff(Some(&max_upper)));
        assert!(!is_output_token_cutoff(Some(&stop_stats)));
        assert!(!is_output_token_cutoff(None));

        assert_eq!(
            extract_retry_after_secs("HTTP 429 (retry-after: 15): slow down"),
            Some(15)
        );
        assert_eq!(
            extract_retry_after_secs("HTTP 429 (retry-after: 1.2): slow down"),
            Some(2)
        );
        assert_eq!(extract_retry_after_secs("HTTP 429 (retry-after: 0)"), None);
        assert_eq!(extract_retry_after_secs("HTTP 429: no header"), None);
    }

    #[test]
    fn compacts_oversized_middle_tool_results_preserving_goal_and_tail() {
        let msgs = vec![
            AiMessage {
                role: "user".into(),
                content: "GOAL: fix the build failure".into(),
            },
            AiMessage {
                role: "assistant".into(),
                content: "Calling tool 1".into(),
            },
            AiMessage {
                role: "user".into(),
                content: format!("<tool_result tool=\"read_file\">{}</tool_result>", "x".repeat(5000)),
            },
            AiMessage {
                role: "assistant".into(),
                content: "Calling tool 2".into(),
            },
            AiMessage {
                role: "user".into(),
                content: "recent step A".into(),
            },
            AiMessage {
                role: "assistant".into(),
                content: "recent step B".into(),
            },
            AiMessage {
                role: "user".into(),
                content: "recent step C".into(),
            },
        ];
        let compacted = compact_history_for_context_limit(&msgs);
        assert_eq!(compacted.first().unwrap().content, "GOAL: fix the build failure");
        assert_eq!(compacted.last().unwrap().content, "recent step C");
        assert!(
            compacted[2].content.contains("[compacted for context window]"),
            "middle tool result should be compacted: {}",
            compacted[2].content
        );
        assert!(compacted[2].content.chars().count() < 700);
    }
}

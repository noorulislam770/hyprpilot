use anyhow::{Context, Result};
use futures_util::StreamExt;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use tokio::sync::mpsc;

use super::{AiMessage, ResponseStats, StreamEvent, ToolStreamPolicy, build_common_headers};
use crate::storage::config::{AuthMode, ProviderProfile};

pub async fn stream(
    client: &reqwest::Client,
    provider: &ProviderProfile,
    system_prompt: Option<&str>,
    messages: &[AiMessage],
    tx: &mpsc::UnboundedSender<StreamEvent>,
) -> Result<ResponseStats> {
    stream_with_tools(
        client,
        provider,
        system_prompt,
        messages,
        ToolStreamPolicy::default(),
        tx,
    )
    .await
}

pub async fn stream_with_tools(
    client: &reqwest::Client,
    provider: &ProviderProfile,
    system_prompt: Option<&str>,
    messages: &[AiMessage],
    tool_policy: ToolStreamPolicy,
    tx: &mpsc::UnboundedSender<StreamEvent>,
) -> Result<ResponseStats> {
    if matches!(provider.auth_mode, AuthMode::ApiKey | AuthMode::BearerToken)
        && provider.token.trim().is_empty()
    {
        anyhow::bail!(
            "No token/API key configured for '{}'. Open Settings to add one.",
            provider.name
        );
    }

    let base = provider.base_url.trim_end_matches('/');
    let url = format!("{base}/chat/completions");

    let mut payload_msgs = Vec::new();
    if let Some(sys) = system_prompt {
        payload_msgs.push(json!({ "role": "system", "content": sys }));
    }
    for m in messages {
        let parts = crate::attachments::extract_prompt_parts(&m.content);
        if parts.images.is_empty() {
            payload_msgs.push(json!({ "role": m.role, "content": m.content }));
        } else {
            let mut content_arr = Vec::new();
            if !parts.text.is_empty() {
                content_arr.push(json!({ "type": "text", "text": parts.text }));
            }
            for img in &parts.images {
                content_arr.push(json!({
                    "type": "image_url",
                    "image_url": {
                        "url": format!("data:{};base64,{}", img.mime_type, img.base64)
                    }
                }));
            }
            payload_msgs.push(json!({ "role": m.role, "content": content_arr }));
        }
    }

    let mut body = json!({
        "model": provider.model,
        "messages": payload_msgs,
        "stream": true
    });
    if provider.auth_mode != AuthMode::None {
        body["stream_options"] = json!({ "include_usage": true });
    }
    if tool_policy.any() {
        let defs = crate::agent::openai_tool_definitions_with_mcp(
            tool_policy.allow_system,
            tool_policy.allow_web,
            &tool_policy.mcp_tools,
        );
        if !defs.is_empty() {
            body["tools"] = Value::Array(defs);
            body["tool_choice"] = json!("auto");
        }
    }

    let headers = build_common_headers(provider)?;
    let mut retries_left = 2u8;
    let resp = loop {
        let r = client
            .post(&url)
            .headers(headers.clone())
            .json(&body)
            .send()
            .await
            .with_context(|| format!("request to {url} failed"))?;

        if r.status() != reqwest::StatusCode::BAD_REQUEST || retries_left == 0 {
            break r;
        }

        let status = r.status();
        let err_body = r.text().await.unwrap_or_default();
        let lower_err = err_body.to_ascii_lowercase();

        // Groq can return HTTP 400 `tool_use_failed` with the generated `<tool_call>` JSON
        // embedded in `error.failed_generation`; recover it cleanly if it parses.
        if tool_policy.any() {
            if let Ok(err_json) = serde_json::from_str::<Value>(&err_body) {
                if let Some(failed_gen) = err_json
                    .get("error")
                    .and_then(|e| e.get("failed_generation"))
                    .and_then(|v| v.as_str())
                {
                    let recovered = crate::agent::parse_tool_calls(failed_gen);
                    if !recovered.is_empty() {
                        for call in &recovered {
                            let mut args_with_purpose = call.args.clone();
                            if let (Some(p), Some(map)) =
                                (call.purpose.as_deref(), args_with_purpose.as_object_mut())
                            {
                                map.entry("purpose".to_string())
                                    .or_insert_with(|| Value::String(p.to_string()));
                            }
                            let xml = crate::agent::format_canonical_tool_call_xml(
                                &call.tool,
                                &args_with_purpose,
                            );
                            if tx.send(StreamEvent::Delta(xml)).is_err() {
                                anyhow::bail!("stream cancelled");
                            }
                        }
                        return Ok(ResponseStats::default());
                    }
                }
            }
        }

        let is_tool_use_failed = lower_err.contains("tool_use_failed");
        if is_tool_use_failed {
            let snippet: String = err_body.chars().take(400).collect();
            anyhow::bail!("HTTP {status}: {snippet}");
        }

        let has_stream_opts = body.get("stream_options").is_some();
        let has_tools = body.get("tools").is_some();
        let mentions_stream_opts =
            lower_err.contains("stream_options") || lower_err.contains("include_usage");
        let mentions_tools = lower_err.contains("tools")
            || lower_err.contains("tool_choice")
            || lower_err.contains("function calling")
            || lower_err.contains("unknown parameter")
            || lower_err.contains("unrecognized")
            || lower_err.contains("extra inputs")
            || lower_err.contains("not support");

        if has_stream_opts && (mentions_stream_opts || !has_tools) {
            if let Some(obj) = body.as_object_mut() {
                obj.remove("stream_options");
            }
            retries_left -= 1;
            continue;
        }
        if has_tools && (mentions_tools || !has_stream_opts) {
            if let Some(obj) = body.as_object_mut() {
                obj.remove("tools");
                obj.remove("tool_choice");
            }
            retries_left -= 1;
            continue;
        }

        let snippet: String = err_body.chars().take(400).collect();
        anyhow::bail!("HTTP {status}: {snippet}");
    };

    consume_openai_sse_stream(resp, tx).await
}

fn extract_openai_usage<'a>(val: &'a Value) -> Option<&'a Value> {
    val.get("usage")
        .filter(|v| !v.is_null())
        .or_else(|| {
            val.get("x_groq")
                .and_then(|g| g.get("usage"))
                .filter(|v| !v.is_null())
        })
}

async fn consume_openai_sse_stream(
    resp: reqwest::Response,
    tx: &mpsc::UnboundedSender<StreamEvent>,
) -> Result<ResponseStats> {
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
    let mut tool_calls_buf: BTreeMap<usize, (String, String)> = BTreeMap::new();

    let mut process_line = |line: &str| -> Result<bool> {
        let Some(data) = line.strip_prefix("data:") else {
            return Ok(false);
        };
        let payload = data.trim();
        if payload == "[DONE]" {
            return Ok(true);
        }
        if payload.is_empty() {
            return Ok(false);
        }
        let val: Value = serde_json::from_str(payload)
            .with_context(|| format!("invalid SSE JSON chunk: {payload}"))?;
        if let Some(err) = val
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(|m| m.as_str())
        {
            anyhow::bail!("{err}");
        }

        let delta_obj = &val["choices"][0]["delta"];
        let content_delta = delta_obj["content"].as_str().map(|s| s.to_string());
        let finish = val["choices"][0]["finish_reason"]
            .as_str()
            .map(|s| s.to_string());
        let usage = extract_openai_usage(&val);
        if usage.is_some() || finish.is_some() {
            agg_stats.merge(ResponseStats {
                input_tokens: usage
                    .and_then(|u| u.get("prompt_tokens"))
                    .and_then(|v| v.as_u64()),
                output_tokens: usage
                    .and_then(|u| u.get("completion_tokens"))
                    .and_then(|v| v.as_u64()),
                total_tokens: usage
                    .and_then(|u| u.get("total_tokens"))
                    .and_then(|v| v.as_u64()),
                duration_ms: 0,
                finish_reason: finish,
            });
        }

        let mut saw_activity = false;
        if delta_obj
            .get("reasoning")
            .and_then(|v| v.as_str())
            .is_some_and(|s| !s.is_empty())
            || delta_obj
                .get("reasoning_content")
                .and_then(|v| v.as_str())
                .is_some_and(|s| !s.is_empty())
        {
            saw_activity = true;
        }
        if let Some(arr) = delta_obj.get("tool_calls").and_then(|v| v.as_array()) {
            for item in arr {
                saw_activity = true;
                let idx = item
                    .get("index")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize;
                let entry = tool_calls_buf.entry(idx).or_default();
                if let Some(func) = item.get("function") {
                    if let Some(name) = func.get("name").and_then(|v| v.as_str()) {
                        entry.0.push_str(name);
                    }
                    if let Some(args_part) = func.get("arguments").and_then(|v| v.as_str()) {
                        entry.1.push_str(args_part);
                    }
                }
            }
        }

        if let Some(delta) = content_delta.filter(|d| !d.is_empty()) {
            if tx.send(StreamEvent::Delta(delta)).is_err() {
                anyhow::bail!("stream cancelled");
            }
        } else if saw_activity && tx.send(StreamEvent::Activity).is_err() {
            anyhow::bail!("stream cancelled");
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
                break;
            }
        }
    }

    if !raw_buf.is_empty() {
        let line = String::from_utf8_lossy(&raw_buf)
            .trim_end_matches('\r')
            .to_string();
        let _ = process_line(&line)?;
    }

    for (_, (name, raw_args)) in tool_calls_buf {
        let trimmed_name = name.trim();
        if trimmed_name.is_empty() {
            continue;
        }
        let parsed_args = if raw_args.trim().is_empty() {
            json!({})
        } else {
            serde_json::from_str::<Value>(&raw_args).unwrap_or_else(|_| json!({}))
        };
        let xml = crate::agent::format_canonical_tool_call_xml(trimmed_name, &parsed_args);
        if tx.send(StreamEvent::Delta(xml)).is_err() {
            anyhow::bail!("stream cancelled");
        }
    }

    Ok(agg_stats)
}

pub fn extract_openai_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)> {
    let val: Value = serde_json::from_str(payload)
        .with_context(|| format!("invalid SSE JSON chunk: {payload}"))?;
    if let Some(err) = val.get("error").and_then(|e| e.get("message")).and_then(|m| m.as_str()) {
        anyhow::bail!("{err}");
    }
    let delta = val["choices"][0]["delta"]["content"]
        .as_str()
        .map(|s| s.to_string());
    let finish = val["choices"][0]["finish_reason"].as_str().map(|s| s.to_string());
    let usage = extract_openai_usage(&val);
    let stats = if usage.is_some() || finish.is_some() {
        Some(ResponseStats {
            input_tokens: usage.and_then(|u| u.get("prompt_tokens")).and_then(|v| v.as_u64()),
            output_tokens: usage.and_then(|u| u.get("completion_tokens")).and_then(|v| v.as_u64()),
            total_tokens: usage.and_then(|u| u.get("total_tokens")).and_then(|v| v.as_u64()),
            duration_ms: 0,
            finish_reason: finish,
        })
    } else {
        None
    };
    Ok((delta, stats))
}

pub fn extract_openai_delta(payload: &str) -> Result<Option<String>> {
    Ok(extract_openai_chunk(payload)?.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_openai_sse_chunk() {
        let json = r#"{"choices":[{"delta":{"content":"Hello"}}]}"#;
        assert_eq!(extract_openai_delta(json).unwrap(), Some("Hello".into()));
    }

    #[test]
    fn parses_groq_x_groq_usage_chunk() {
        let json = r#"{"choices":[{"delta":{},"finish_reason":"stop"}],"usage":null,"x_groq":{"usage":{"prompt_tokens":1328,"completion_tokens":211,"total_tokens":1539}}}"#;
        let (delta, stats) = extract_openai_chunk(json).unwrap();
        assert_eq!(delta, None);
        let st = stats.unwrap();
        assert_eq!(st.input_tokens, Some(1328));
        assert_eq!(st.output_tokens, Some(211));
        assert_eq!(st.total_tokens, Some(1539));
        assert_eq!(st.finish_reason.as_deref(), Some("stop"));
    }
}

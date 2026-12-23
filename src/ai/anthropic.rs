use anyhow::{Context, Result};
use futures_util::StreamExt;
use reqwest::header::{HeaderName, HeaderValue};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use tokio::sync::mpsc;

use super::{
    AiMessage, ResponseStats, StreamEvent, ToolStreamPolicy, build_common_headers,
    coalesce_same_role_messages,
};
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
    let token = provider.token.trim();
    if token.is_empty() && provider.auth_mode.requires_token() {
        anyhow::bail!(
            "No API key/token configured for '{}'. Open Settings to add one.",
            provider.name
        );
    }

    let base = provider.base_url.trim_end_matches('/');
    let url = format!("{base}/messages");

    let coalesced = coalesce_same_role_messages(messages);
    let api_msgs: Vec<Value> = coalesced
        .iter()
        .map(|m| {
            let parts = crate::attachments::extract_prompt_parts(&m.content);
            if parts.images.is_empty() {
                json!({ "role": m.role, "content": m.content })
            } else {
                let mut blocks = Vec::new();
                for img in &parts.images {
                    blocks.push(json!({
                        "type": "image",
                        "source": {
                            "type": "base64",
                            "media_type": img.mime_type,
                            "data": img.base64
                        }
                    }));
                }
                if !parts.text.is_empty() {
                    blocks.push(json!({ "type": "text", "text": parts.text }));
                }
                json!({ "role": m.role, "content": blocks })
            }
        })
        .collect();

    let mut body = json!({
        "model": provider.model,
        "max_tokens": provider
            .max_output_tokens
            .unwrap_or(crate::storage::config::DEFAULT_MAX_OUTPUT_TOKENS),
        "messages": api_msgs,
        "stream": true
    });
    if let Some(sys) = system_prompt {
        body["system"] = json!(sys);
    }
    if tool_policy.any() {
        let defs = crate::agent::anthropic_tool_definitions_with_mcp(
            tool_policy.allow_system,
            tool_policy.allow_web,
            &tool_policy.mcp_tools,
        );
        if !defs.is_empty() {
            body["tools"] = Value::Array(defs);
            body["tool_choice"] = json!({ "type": "auto" });
        }
    }

    let mut headers = build_common_headers(provider)?;
    if !token.is_empty() {
        match provider.auth_mode {
            AuthMode::ApiKey => {
                headers.insert(
                    HeaderName::from_static("x-api-key"),
                    HeaderValue::from_str(token).context("invalid Anthropic key")?,
                );
            }
            AuthMode::BearerToken => {
                headers.insert(
                    reqwest::header::AUTHORIZATION,
                    HeaderValue::from_str(&format!("Bearer {token}"))?,
                );
            }
            AuthMode::CustomHeaders | AuthMode::None => {}
        }
    }
    headers.insert(
        HeaderName::from_static("anthropic-version"),
        HeaderValue::from_static("2023-06-01"),
    );

    let mut retries_left = 1u8;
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
        let retry_after = r
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let err_body = r.text().await.unwrap_or_default();
        let lower_err = err_body.to_ascii_lowercase();
        let has_tools = body.get("tools").is_some();
        let rejects_tools = lower_err.contains("tools")
            || lower_err.contains("tool_choice")
            || lower_err.contains("not support")
            || lower_err.contains("unknown")
            || lower_err.contains("unrecognized")
            || lower_err.contains("extra inputs");

        if has_tools && rejects_tools {
            if let Some(obj) = body.as_object_mut() {
                obj.remove("tools");
                obj.remove("tool_choice");
            }
            retries_left -= 1;
            continue;
        }

        let snippet: String = err_body.chars().take(400).collect();
        if let Some(ra) = retry_after {
            anyhow::bail!("HTTP {status} (retry-after: {ra}): {snippet}");
        }
        anyhow::bail!("HTTP {status}: {snippet}");
    };

    consume_anthropic_sse_stream(resp, tx).await
}

fn emit_anthropic_tool_use(
    name: &str,
    partial_json: &str,
    initial_input: Option<Value>,
    tx: &mpsc::UnboundedSender<StreamEvent>,
) -> Result<()> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Ok(());
    }
    let parsed_args = if !partial_json.trim().is_empty() {
        serde_json::from_str::<Value>(partial_json).unwrap_or_else(|_| json!({}))
    } else {
        initial_input.unwrap_or_else(|| json!({}))
    };
    let xml = crate::agent::format_canonical_tool_call_xml(trimmed_name, &parsed_args);
    if tx.send(StreamEvent::Delta(xml)).is_err() {
        anyhow::bail!("stream cancelled");
    }
    Ok(())
}

async fn consume_anthropic_sse_stream(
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
    let mut tool_uses: BTreeMap<usize, (String, String, Option<Value>)> = BTreeMap::new();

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
            .with_context(|| format!("invalid Anthropic SSE JSON: {payload}"))?;
        let ev_type = val["type"].as_str().unwrap_or("");
        match ev_type {
            "error" => {
                let msg = val["error"]["message"].as_str().unwrap_or("Anthropic error");
                anyhow::bail!("{msg}");
            }
            "message_start" => {
                if let Some(input) = val["message"]["usage"]["input_tokens"].as_u64() {
                    agg_stats.merge(ResponseStats {
                        input_tokens: Some(input),
                        ..Default::default()
                    });
                }
            }
            "message_delta" => {
                let output = val["usage"]["output_tokens"].as_u64();
                let finish = val["delta"]["stop_reason"].as_str().map(|s| s.to_string());
                if output.is_some() || finish.is_some() {
                    agg_stats.merge(ResponseStats {
                        output_tokens: output,
                        finish_reason: finish,
                        ..Default::default()
                    });
                }
            }
            "content_block_start" => {
                let idx = val.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let block = &val["content_block"];
                match block["type"].as_str().unwrap_or("") {
                    "tool_use" => {
                        let name = block["name"].as_str().unwrap_or("").to_string();
                        let initial_input = block
                            .get("input")
                            .filter(|v| v.as_object().is_some_and(|m| !m.is_empty()))
                            .cloned();
                        tool_uses.insert(idx, (name, String::new(), initial_input));
                        if tx.send(StreamEvent::Activity).is_err() {
                            anyhow::bail!("stream cancelled");
                        }
                    }
                    "thinking" => {
                        if tx.send(StreamEvent::Activity).is_err() {
                            anyhow::bail!("stream cancelled");
                        }
                    }
                    _ => {}
                }
            }
            "content_block_delta" => {
                let idx = val.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                let delta = &val["delta"];
                let delta_type = delta["type"].as_str().unwrap_or("");
                if let Some(text) = delta["text"].as_str().filter(|s| !s.is_empty()) {
                    if tx.send(StreamEvent::Delta(text.to_string())).is_err() {
                        anyhow::bail!("stream cancelled");
                    }
                } else if delta_type == "input_json_delta" {
                    if let Some(part) = delta["partial_json"].as_str() {
                        tool_uses.entry(idx).or_default().1.push_str(part);
                    }
                    if tx.send(StreamEvent::Activity).is_err() {
                        anyhow::bail!("stream cancelled");
                    }
                } else if matches!(delta_type, "thinking_delta" | "signature_delta") {
                    if tx.send(StreamEvent::Activity).is_err() {
                        anyhow::bail!("stream cancelled");
                    }
                }
            }
            "content_block_stop" => {
                let idx = val.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                if let Some((name, partial_json, initial_input)) = tool_uses.remove(&idx) {
                    emit_anthropic_tool_use(&name, &partial_json, initial_input, tx)?;
                }
            }
            _ => {}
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

    // Flush any remaining tool_use blocks in case a proxy omitted content_block_stop.
    for (_, (name, partial_json, initial_input)) in tool_uses {
        emit_anthropic_tool_use(&name, &partial_json, initial_input, tx)?;
    }

    Ok(agg_stats)
}

pub fn extract_anthropic_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)> {
    let val: Value = serde_json::from_str(payload)
        .with_context(|| format!("invalid Anthropic SSE JSON: {payload}"))?;
    if val["type"] == "error" {
        let msg = val["error"]["message"].as_str().unwrap_or("Anthropic error");
        anyhow::bail!("{msg}");
    }
    if val["type"] == "content_block_delta" {
        return Ok((val["delta"]["text"].as_str().map(|s| s.to_string()), None));
    }
    if val["type"] == "message_start" {
        let input = val["message"]["usage"]["input_tokens"].as_u64();
        if input.is_some() {
            return Ok((
                None,
                Some(ResponseStats {
                    input_tokens: input,
                    ..Default::default()
                }),
            ));
        }
    }
    if val["type"] == "message_delta" {
        let output = val["usage"]["output_tokens"].as_u64();
        let finish = val["delta"]["stop_reason"].as_str().map(|s| s.to_string());
        if output.is_some() || finish.is_some() {
            return Ok((
                None,
                Some(ResponseStats {
                    output_tokens: output,
                    finish_reason: finish,
                    ..Default::default()
                }),
            ));
        }
    }
    Ok((None, None))
}

pub fn extract_anthropic_delta(payload: &str) -> Result<Option<String>> {
    Ok(extract_anthropic_chunk(payload)?.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn read_http_request(stream: &mut tokio::net::TcpStream) -> String {
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let n = stream.read(&mut chunk).await.unwrap();
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
            let text = String::from_utf8_lossy(&buf);
            if let Some(hdr_end) = text.find("\r\n\r\n") {
                let headers = &text[..hdr_end];
                let content_len = headers
                    .lines()
                    .find_map(|l| {
                        let (k, v) = l.split_once(':')?;
                        if k.eq_ignore_ascii_case("content-length") {
                            v.trim().parse::<usize>().ok()
                        } else {
                            None
                        }
                    })
                    .unwrap_or(0);
                if buf.len() >= hdr_end + 4 + content_len {
                    break;
                }
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    fn test_provider(base_url: String) -> ProviderProfile {
        ProviderProfile {
            id: "anthropic-test".into(),
            name: "Anthropic Test".into(),
            kind: crate::storage::config::ProviderKind::Anthropic,
            auth_mode: AuthMode::ApiKey,
            base_url,
            model: "claude-haiku-4-5".into(),
            available_models: Vec::new(),
            token: "test-key".into(),
            extra_headers: BTreeMap::new(),
            max_output_tokens: Some(1024),
        }
    }

    #[test]
    fn parses_anthropic_delta() {
        let json = r#"{"type":"content_block_delta","delta":{"type":"text_delta","text":"Arch Linux"}}"#;
        assert_eq!(
            extract_anthropic_delta(json).unwrap(),
            Some("Arch Linux".into())
        );
    }

    #[tokio::test]
    async fn streams_native_tool_use_and_emits_canonical_xml() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let req = read_http_request(&mut sock).await;
            let sse = concat!(
                "data: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":12}}}\n\n",
                "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
                "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Checking \"}}\n\n",
                "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                "data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"web_fetch\",\"input\":{}}}\n\n",
                "data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"purpose\\\":\\\"Read notes\\\",\"}}\n\n",
                "data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"\\\"url\\\":\\\"https://example.com\\\"}\"}}\n\n",
                "data: {\"type\":\"content_block_stop\",\"index\":1}\n\n",
                "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":24}}\n\n",
                "data: {\"type\":\"message_stop\"}\n\n",
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                sse.len(),
                sse
            );
            sock.write_all(resp.as_bytes()).await.unwrap();
            req
        });

        let client = reqwest::Client::new();
        let provider = test_provider(format!("http://{addr}"));
        let (tx, mut rx) = mpsc::unbounded_channel();
        let stats = stream_with_tools(
            &client,
            &provider,
            Some("sys"),
            &[AiMessage {
                role: "user".into(),
                content: "fetch".into(),
            }],
            ToolStreamPolicy {
                allow_system: false,
                allow_web: true,
                ..Default::default()
            },
            &tx,
        )
        .await
        .unwrap();
        drop(tx);

        let req = server.await.unwrap();
        assert!(req.contains("\"tools\""), "expected tools in request: {req}");
        assert!(req.contains("\"input_schema\""), "expected input_schema: {req}");
        assert_eq!(stats.input_tokens, Some(12));
        assert_eq!(stats.output_tokens, Some(24));
        assert_eq!(stats.finish_reason.as_deref(), Some("tool_use"));

        let mut text = String::new();
        let mut saw_activity = false;
        while let Some(ev) = rx.recv().await {
            match ev {
                StreamEvent::Delta(d) => text.push_str(&d),
                StreamEvent::Activity => saw_activity = true,
                _ => {}
            }
        }
        assert!(saw_activity, "expected StreamEvent::Activity for tool_use");
        assert!(text.starts_with("Checking "), "got: {text}");
        let parsed = crate::agent::parse_tool_calls(&text);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].tool, "web_fetch");
        assert_eq!(parsed[0].purpose.as_deref(), Some("Read notes"));
        assert_eq!(parsed[0].args["url"].as_str(), Some("https://example.com"));
        assert!(parsed[0].args.get("purpose").is_none());
    }

    #[tokio::test]
    async fn retries_without_tools_on_http_400_rejection() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let mut reqs = Vec::new();
            for i in 0..2 {
                let (mut sock, _) = listener.accept().await.unwrap();
                reqs.push(read_http_request(&mut sock).await);
                let resp = if i == 0 {
                    let body = r#"{"error":{"message":"tools parameter is not supported"}}"#;
                    format!(
                        "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    )
                } else {
                    let sse = "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Recovered ok\"}}\n\n";
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        sse.len(),
                        sse
                    )
                };
                sock.write_all(resp.as_bytes()).await.unwrap();
            }
            reqs
        });

        let client = reqwest::Client::new();
        let provider = test_provider(format!("http://{addr}"));
        let (tx, mut rx) = mpsc::unbounded_channel();
        stream_with_tools(
            &client,
            &provider,
            None,
            &[AiMessage {
                role: "user".into(),
                content: "hi".into(),
            }],
            ToolStreamPolicy {
                allow_system: true,
                allow_web: false,
                ..Default::default()
            },
            &tx,
        )
        .await
        .unwrap();
        drop(tx);

        let reqs = server.await.unwrap();
        assert_eq!(reqs.len(), 2);
        assert!(reqs[0].contains("\"tools\""));
        assert!(!reqs[1].contains("\"tools\""));
        assert!(!reqs[1].contains("\"tool_choice\""));

        let mut text = String::new();
        while let Some(ev) = rx.recv().await {
            if let StreamEvent::Delta(d) = ev {
                text.push_str(&d);
            }
        }
        assert_eq!(text, "Recovered ok");
    }
}

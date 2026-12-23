use anyhow::{Context, Result};
use futures_util::StreamExt;
use reqwest::header::{HeaderName, HeaderValue};
use serde_json::{Value, json};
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
    let model = provider.model.trim().trim_start_matches("models/");
    let url = format!("{base}/models/{model}:streamGenerateContent?alt=sse");

    let coalesced = coalesce_same_role_messages(messages);
    let contents: Vec<Value> = coalesced
        .iter()
        .map(|m| {
            let role = if m.role == "assistant" { "model" } else { "user" };
            let parsed = crate::attachments::extract_prompt_parts(&m.content);
            if parsed.images.is_empty() {
                json!({
                    "role": role,
                    "parts": [{ "text": m.content }]
                })
            } else {
                let mut parts = Vec::new();
                for img in &parsed.images {
                    parts.push(json!({
                        "inlineData": {
                            "mimeType": img.mime_type,
                            "data": img.base64
                        }
                    }));
                }
                if !parsed.text.is_empty() {
                    parts.push(json!({ "text": parsed.text }));
                }
                json!({
                    "role": role,
                    "parts": parts
                })
            }
        })
        .collect();

    let mut body = json!({ "contents": contents });
    if let Some(sys) = system_prompt {
        body["systemInstruction"] = json!({ "parts": [{ "text": sys }] });
    }
    if tool_policy.any() {
        let defs = crate::agent::gemini_tool_definitions_with_mcp(
            tool_policy.allow_system,
            tool_policy.allow_web,
            &tool_policy.mcp_tools,
        );
        if !defs.is_empty() {
            body["tools"] = json!([{ "functionDeclarations": defs }]);
            body["toolConfig"] = json!({ "functionCallingConfig": { "mode": "AUTO" } });
        }
    }

    let mut headers = build_common_headers(provider)?;
    if !token.is_empty() {
        match provider.auth_mode {
            AuthMode::ApiKey => {
                headers.insert(
                    HeaderName::from_static("x-goog-api-key"),
                    HeaderValue::from_str(token).context("invalid Gemini API key")?,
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
            || lower_err.contains("toolconfig")
            || lower_err.contains("function")
            || lower_err.contains("not supported")
            || lower_err.contains("unknown name");

        if has_tools && rejects_tools {
            if let Some(obj) = body.as_object_mut() {
                obj.remove("tools");
                obj.remove("toolConfig");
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

    consume_gemini_sse_stream(resp, tx).await
}

async fn consume_gemini_sse_stream(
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
            .with_context(|| format!("invalid Gemini SSE JSON: {payload}"))?;
        if let Some(err) = val
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(|m| m.as_str())
        {
            anyhow::bail!("{err}");
        }

        let mut emitted = String::new();
        let mut saw_activity = false;
        if let Some(parts) = val["candidates"][0]["content"]["parts"].as_array() {
            for part in parts {
                if part.get("thought").and_then(|v| v.as_bool()) == Some(true) {
                    saw_activity = true;
                    continue;
                }
                if let Some(t) = part
                    .get("text")
                    .and_then(|t| t.as_str())
                    .filter(|s| !s.is_empty())
                {
                    emitted.push_str(t);
                }
                if let Some(fc) = part.get("functionCall") {
                    saw_activity = true;
                    let name = fc.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
                    if !name.is_empty() {
                        let args = fc.get("args").cloned().unwrap_or_else(|| json!({}));
                        emitted.push_str(&crate::agent::format_canonical_tool_call_xml(name, &args));
                    }
                }
            }
        }

        if emitted.is_empty() && !saw_activity {
            if let Some(reason) = val
                .get("promptFeedback")
                .and_then(|pf| pf.get("blockReason"))
                .and_then(|r| r.as_str())
                .filter(|s| !s.trim().is_empty())
            {
                anyhow::bail!("Gemini blocked the prompt ({reason})");
            }
        }

        let finish = val["candidates"][0]["finishReason"]
            .as_str()
            .map(|s| s.to_string());
        let um = val.get("usageMetadata");
        if um.is_some() || finish.is_some() {
            agg_stats.merge(ResponseStats {
                input_tokens: um
                    .and_then(|u| u.get("promptTokenCount"))
                    .and_then(|v| v.as_u64()),
                output_tokens: um
                    .and_then(|u| u.get("candidatesTokenCount"))
                    .and_then(|v| v.as_u64()),
                total_tokens: um
                    .and_then(|u| u.get("totalTokenCount"))
                    .and_then(|v| v.as_u64()),
                duration_ms: 0,
                finish_reason: finish,
            });
        }

        if !emitted.is_empty() {
            if tx.send(StreamEvent::Delta(emitted)).is_err() {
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

    Ok(agg_stats)
}

pub fn extract_gemini_chunk(payload: &str) -> Result<(Option<String>, Option<ResponseStats>)> {
    let val: Value = serde_json::from_str(payload)
        .with_context(|| format!("invalid Gemini SSE JSON: {payload}"))?;
    if let Some(err) = val.get("error").and_then(|e| e.get("message")).and_then(|m| m.as_str()) {
        anyhow::bail!("{err}");
    }
    let text = val["candidates"][0]["content"]["parts"]
        .as_array()
        .map(|parts| {
            parts
                .iter()
                .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
                .collect::<String>()
        })
        .filter(|s| !s.is_empty());
    if text.is_none() {
        if let Some(reason) = val
            .get("promptFeedback")
            .and_then(|pf| pf.get("blockReason"))
            .and_then(|r| r.as_str())
            .filter(|s| !s.trim().is_empty())
        {
            anyhow::bail!("Gemini blocked the prompt ({reason})");
        }
    }
    let finish = val["candidates"][0]["finishReason"].as_str().map(|s| s.to_string());
    let um = val.get("usageMetadata");
    let stats = if um.is_some() || finish.is_some() {
        Some(ResponseStats {
            input_tokens: um.and_then(|u| u.get("promptTokenCount")).and_then(|v| v.as_u64()),
            output_tokens: um.and_then(|u| u.get("candidatesTokenCount")).and_then(|v| v.as_u64()),
            total_tokens: um.and_then(|u| u.get("totalTokenCount")).and_then(|v| v.as_u64()),
            duration_ms: 0,
            finish_reason: finish,
        })
    } else {
        None
    };
    Ok((text, stats))
}

pub fn extract_gemini_delta(payload: &str) -> Result<Option<String>> {
    Ok(extract_gemini_chunk(payload)?.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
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
            id: "gemini-test".into(),
            name: "Gemini Test".into(),
            kind: crate::storage::config::ProviderKind::Gemini,
            auth_mode: AuthMode::ApiKey,
            base_url,
            model: "gemini-2.5-flash".into(),
            available_models: Vec::new(),
            token: "test-key".into(),
            extra_headers: BTreeMap::new(),
            max_output_tokens: None,
        }
    }

    #[test]
    fn parses_gemini_delta() {
        let json = r#"{"candidates":[{"content":{"parts":[{"text":"find . -type d"}]}}]}"#;
        assert_eq!(
            extract_gemini_delta(json).unwrap(),
            Some("find . -type d".into())
        );
    }

    #[test]
    fn reports_gemini_prompt_feedback_block_reason() {
        let json = r#"{"promptFeedback":{"blockReason":"SAFETY"}}"#;
        let err = extract_gemini_chunk(json).unwrap_err().to_string();
        assert!(err.contains("SAFETY"));
    }

    #[tokio::test]
    async fn streams_thought_text_and_function_call_as_canonical_xml() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let req = read_http_request(&mut sock).await;
            let sse = concat!(
                "data: {\"candidates\":[{\"content\":{\"parts\":[{\"thought\":true,\"text\":\"hidden reasoning\"}]}}]}\n\n",
                "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Checking weather. \"},{\"functionCall\":{\"name\":\"get_weather\",\"args\":{\"purpose\":\"Check forecast\",\"location\":\"Lahore\"}}}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":9,\"candidatesTokenCount\":14,\"totalTokenCount\":23}}\n\n",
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
                content: "weather".into(),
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
        assert!(req.contains("\"functionDeclarations\""), "got: {req}");
        assert!(req.contains("\"toolConfig\""), "got: {req}");
        assert_eq!(stats.input_tokens, Some(9));
        assert_eq!(stats.output_tokens, Some(14));
        assert_eq!(stats.total_tokens, Some(23));
        assert_eq!(stats.finish_reason.as_deref(), Some("STOP"));

        let mut text = String::new();
        let mut saw_activity = false;
        while let Some(ev) = rx.recv().await {
            match ev {
                StreamEvent::Delta(d) => text.push_str(&d),
                StreamEvent::Activity => saw_activity = true,
                _ => {}
            }
        }
        assert!(saw_activity, "expected StreamEvent::Activity for thought part");
        assert!(!text.contains("hidden reasoning"), "thought text leaked: {text}");
        assert!(text.starts_with("Checking weather. "), "got: {text}");
        let parsed = crate::agent::parse_tool_calls(&text);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].tool, "get_weather");
        assert_eq!(parsed[0].purpose.as_deref(), Some("Check forecast"));
        assert_eq!(parsed[0].args["location"].as_str(), Some("Lahore"));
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
                    let body = r#"{"error":{"message":"Unknown name toolConfig: function calling not supported"}}"#;
                    format!(
                        "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    )
                } else {
                    let sse = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Gemini ok\"}]}}]}\n\n";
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
        assert!(reqs[0].contains("\"toolConfig\""));
        assert!(!reqs[1].contains("\"tools\""));
        assert!(!reqs[1].contains("\"toolConfig\""));

        let mut text = String::new();
        while let Some(ev) = rx.recv().await {
            if let StreamEvent::Delta(d) = ev {
                text.push_str(&d);
            }
        }
        assert_eq!(text, "Gemini ok");
    }
}

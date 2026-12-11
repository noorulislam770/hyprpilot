use anyhow::{Context, Result};
use reqwest::header::{HeaderName, HeaderValue};
use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::{
    AiMessage, ResponseStats, StreamEvent, build_common_headers, coalesce_same_role_messages,
    consume_sse_stream_with_stats,
};
use crate::storage::config::{AuthMode, ProviderProfile};

pub async fn stream(
    client: &reqwest::Client,
    provider: &ProviderProfile,
    system_prompt: Option<&str>,
    messages: &[AiMessage],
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

    let resp = client
        .post(&url)
        .headers(headers)
        .json(&body)
        .send()
        .await
        .with_context(|| format!("request to {url} failed"))?;

    consume_sse_stream_with_stats(resp, tx, extract_anthropic_chunk).await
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

    #[test]
    fn parses_anthropic_delta() {
        let json = r#"{"type":"content_block_delta","delta":{"type":"text_delta","text":"Arch Linux"}}"#;
        assert_eq!(
            extract_anthropic_delta(json).unwrap(),
            Some("Arch Linux".into())
        );
    }
}

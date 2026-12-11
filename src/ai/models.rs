use anyhow::{Context, Result};
use reqwest::header::{AUTHORIZATION, HeaderName, HeaderValue};
use serde_json::Value;

use super::build_common_headers;
use crate::storage::config::{AuthMode, ProviderKind, ProviderProfile};

#[derive(Debug, Clone)]
pub struct FetchedModels {
    pub models: Vec<String>,
    pub recommended: Option<String>,
}

pub async fn fetch_available_models(
    client: &reqwest::Client,
    provider: &ProviderProfile,
) -> Result<FetchedModels> {
    let token = provider.token.trim();
    if matches!(provider.auth_mode, AuthMode::ApiKey | AuthMode::BearerToken) && token.is_empty() {
        anyhow::bail!("Add an API key/token for '{}' first.", provider.name);
    }

    let mut headers = build_common_headers(provider)?;
    let base = provider.base_url.trim_end_matches('/');

    let url = match provider.kind {
        ProviderKind::OpenAiCompatible => format!("{base}/models"),
        ProviderKind::Anthropic => {
            if !token.is_empty() {
                match provider.auth_mode {
                    AuthMode::ApiKey => {
                        headers.insert(
                            HeaderName::from_static("x-api-key"),
                            HeaderValue::from_str(token)?,
                        );
                    }
                    AuthMode::BearerToken => {
                        headers.insert(
                            AUTHORIZATION,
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
            format!("{base}/models")
        }
        ProviderKind::Gemini => {
            if !token.is_empty() {
                match provider.auth_mode {
                    AuthMode::ApiKey => {
                        headers.insert(
                            HeaderName::from_static("x-goog-api-key"),
                            HeaderValue::from_str(token)?,
                        );
                    }
                    AuthMode::BearerToken => {
                        headers.insert(
                            AUTHORIZATION,
                            HeaderValue::from_str(&format!("Bearer {token}"))?,
                        );
                    }
                    AuthMode::CustomHeaders | AuthMode::None => {}
                }
            }
            format!("{base}/models")
        }
    };

    // Anthropic (`has_more` / `last_id` -> `after_id`) and Gemini (`nextPageToken` ->
    // `pageToken`) paginate their model lists; follow a bounded number of pages.
    let mut entries = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..MAX_MODEL_PAGES {
        let mut page_url = reqwest::Url::parse(&url).with_context(|| format!("invalid URL {url}"))?;
        {
            let (size_key, cursor_key) = match provider.kind {
                ProviderKind::Anthropic => ("limit", "after_id"),
                ProviderKind::Gemini => ("pageSize", "pageToken"),
                ProviderKind::OpenAiCompatible => ("", ""),
            };
            if !size_key.is_empty() {
                let mut q = page_url.query_pairs_mut();
                q.append_pair(size_key, "1000");
                if let Some(c) = &cursor {
                    q.append_pair(cursor_key, c);
                }
            }
        }
        let req = client.get(page_url).headers(headers.clone());
        let resp = req
            .send()
            .await
            .with_context(|| format!("failed to fetch models from {url}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(300).collect();
            anyhow::bail!("HTTP {status}: {snippet}");
        }

        let json: Value = resp.json().await.context("invalid models JSON response")?;
        entries.extend(parse_model_entries(&json, &provider.kind, &provider.id));
        cursor = next_page_cursor(&json, &provider.kind);
        if cursor.is_none() {
            break;
        }
    }

    // Sort so lightweight/low-token models surface near the top while keeping list clean
    entries.sort_by_key(|e| (score_model(e, &provider.id), e.id.clone()));
    entries.dedup_by(|a, b| a.id == b.id);

    let recommended = entries.first().map(|e| e.id.clone());
    let models = entries.into_iter().map(|e| e.id).collect();
    Ok(FetchedModels {
        models,
        recommended,
    })
}

const MAX_MODEL_PAGES: usize = 10;

/// The cursor for the next page of a model listing, if the provider reports one.
fn next_page_cursor(json: &Value, kind: &ProviderKind) -> Option<String> {
    let cursor = match kind {
        ProviderKind::Anthropic => {
            if json.get("has_more").and_then(Value::as_bool) != Some(true) {
                return None;
            }
            json.get("last_id")
        }
        ProviderKind::Gemini => json.get("nextPageToken"),
        ProviderKind::OpenAiCompatible => None,
    }?;
    cursor
        .as_str()
        .filter(|c| !c.is_empty())
        .map(str::to_string)
}

#[derive(Debug, Clone)]
struct ModelCandidate {
    id: String,
    is_free_pricing: bool,
}

fn parse_model_entries(json: &Value, kind: &ProviderKind, provider_id: &str) -> Vec<ModelCandidate> {
    let mut out = Vec::new();
    match kind {
        ProviderKind::Gemini => {
            if let Some(arr) = json.get("models").and_then(|v| v.as_array()) {
                for item in arr {
                    let supports_gen = item
                        .get("supportedGenerationMethods")
                        .and_then(|m| m.as_array())
                        .is_some_and(|methods| {
                            methods.iter().any(|x| x.as_str() == Some("generateContent"))
                        });
                    if !supports_gen {
                        continue;
                    }
                    if let Some(name) = item.get("name").and_then(|n| n.as_str()) {
                        let clean = name.trim_start_matches("models/").to_string();
                        if !is_non_chat_gemini(&clean) {
                            out.push(ModelCandidate {
                                id: clean,
                                is_free_pricing: false,
                            });
                        }
                    }
                }
            }
        }
        ProviderKind::OpenAiCompatible | ProviderKind::Anthropic => {
            if let Some(arr) = json.get("data").and_then(|v| v.as_array()) {
                for item in arr {
                    let Some(id) = item.get("id").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    if provider_id == "openai" && is_non_chat_openai(id) {
                        continue;
                    }
                    if provider_id == "groq" && is_non_chat_groq(id) {
                        continue;
                    }
                    let is_free_pricing = item
                        .get("pricing")
                        .map(|p| {
                            p.get("prompt").and_then(|x| x.as_str()) == Some("0")
                                && p.get("completion").and_then(|x| x.as_str()) == Some("0")
                        })
                        .unwrap_or(false)
                        || id.ends_with(":free");
                    out.push(ModelCandidate {
                        id: id.to_string(),
                        is_free_pricing,
                    });
                }
            } else if let Some(arr) = json.get("models").and_then(|v| v.as_array()) {
                for item in arr {
                    if let Some(name) = item.get("name").and_then(|v| v.as_str()) {
                        out.push(ModelCandidate {
                            id: name.to_string(),
                            is_free_pricing: false,
                        });
                    }
                }
            }
        }
    }
    out
}

fn is_non_chat_openai(id: &str) -> bool {
    let l = id.to_lowercase();
    l.contains("embedding")
        || l.contains("whisper")
        || l.contains("tts")
        || l.contains("dall-e")
        || l.contains("moderation")
        || l.contains("realtime")
        || l.contains("transcribe")
        || l.contains("sora")
        || l.contains("image")
        || l.starts_with("babbage")
        || l.starts_with("davinci")
}

fn is_non_chat_groq(id: &str) -> bool {
    let l = id.to_lowercase();
    l.contains("whisper") || l.contains("guard") || l.contains("tts")
}

fn is_non_chat_gemini(id: &str) -> bool {
    let l = id.to_lowercase();
    l.contains("embedding")
        || l.contains("imagen")
        || l.contains("veo")
        || l.contains("aqa")
        || l.contains("robotics")
        || l.contains("tts")
}

/// Lower score = faster / cheaper / lower token footprint for simple Q&A tasks.
fn score_model(candidate: &ModelCandidate, provider_id: &str) -> i32 {
    let id = candidate.id.to_lowercase();
    let mut score = 100;

    if candidate.is_free_pricing || id.ends_with(":free") {
        score -= 60;
    }

    // Ultra-lightweight tiers
    if id.contains("nano") || id.contains("flash-lite") || id.contains("-lite") {
        score -= 45;
    } else if id.contains("mini") || id.contains("haiku") || id.contains("instant") {
        score -= 35;
    } else if id.contains("flash") || id.contains("small") || id.contains("8b") || id.contains("7b") {
        score -= 28;
    } else if id == "deepseek-chat" || id == "openrouter/free" {
        score -= 40;
    }

    // Prefer newer generation within same tier (subtle tie-breaker)
    if id.contains("3.8") || id.contains("4.1") || id.contains("4.5") || id.contains("gpt-5") {
        score -= 5;
    }

    // Penalize heavy / expensive / slow reasoning models for quick lookups
    if id.contains("opus") || id.contains("ultra") || id.contains("405b") || id.contains("671b") {
        score += 60;
    }
    if id.contains("reasoner") || id.contains("-r1") || id.contains("thinking") || id.starts_with("o1") || id.starts_with("o3") {
        score += 50;
    }
    if id.contains("pro") && !id.contains("flash") {
        score += 35;
    }
    if id.contains("preview") || id.contains("exp") {
        score += 12;
    }
    if provider_id == "openai" && id.contains("codex") {
        score += 30;
    }

    score
}

pub fn pick_lightweight_model(models: &[String], provider_id: &str) -> Option<String> {
    models
        .iter()
        .map(|id| ModelCandidate {
            id: id.clone(),
            is_free_pricing: id.ends_with(":free"),
        })
        .min_by_key(|c| (score_model(c, provider_id), c.id.clone()))
        .map(|c| c.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_page_cursor_follows_anthropic_and_gemini_pagination() {
        let a = serde_json::json!({ "data": [], "has_more": true, "last_id": "m-9" });
        assert_eq!(next_page_cursor(&a, &ProviderKind::Anthropic).as_deref(), Some("m-9"));
        let a_done = serde_json::json!({ "data": [], "has_more": false, "last_id": "m-9" });
        assert_eq!(next_page_cursor(&a_done, &ProviderKind::Anthropic), None);
        let g = serde_json::json!({ "models": [], "nextPageToken": "tok" });
        assert_eq!(next_page_cursor(&g, &ProviderKind::Gemini).as_deref(), Some("tok"));
        let g_done = serde_json::json!({ "models": [], "nextPageToken": "" });
        assert_eq!(next_page_cursor(&g_done, &ProviderKind::Gemini), None);
        assert_eq!(next_page_cursor(&g, &ProviderKind::OpenAiCompatible), None);
    }

    #[test]
    fn picks_lightweight_gemini_model() {
        let json: Value = serde_json::from_str(
            r#"{
                "models": [
                    { "name": "models/gemini-2.5-pro", "supportedGenerationMethods": ["generateContent"] },
                    { "name": "models/gemini-3.8-flash", "supportedGenerationMethods": ["generateContent"] },
                    { "name": "models/gemini-2.5-flash-lite", "supportedGenerationMethods": ["generateContent"] },
                    { "name": "models/text-embedding-004", "supportedGenerationMethods": ["embedContent"] }
                ]
            }"#,
        )
        .unwrap();
        let parsed = parse_model_entries(&json, &ProviderKind::Gemini, "gemini");
        let ids: Vec<String> = parsed.iter().map(|c| c.id.clone()).collect();
        assert!(!ids.contains(&"text-embedding-004".to_string()));
        let best = pick_lightweight_model(&ids, "gemini").unwrap();
        assert_eq!(best, "gemini-2.5-flash-lite");
    }

    #[test]
    fn picks_free_model_on_openrouter() {
        let json: Value = serde_json::from_str(
            r#"{
                "data": [
                    { "id": "anthropic/claude-opus-4", "pricing": { "prompt": "0.000015", "completion": "0.000075" } },
                    { "id": "google/gemma-3-12b-it:free", "pricing": { "prompt": "0", "completion": "0" } },
                    { "id": "openai/gpt-4o-mini", "pricing": { "prompt": "0.00000015", "completion": "0.0000006" } }
                ]
            }"#,
        )
        .unwrap();
        let mut parsed = parse_model_entries(&json, &ProviderKind::OpenAiCompatible, "openrouter");
        parsed.sort_by_key(|e| (score_model(e, "openrouter"), e.id.clone()));
        assert_eq!(parsed[0].id, "google/gemma-3-12b-it:free");
    }

    #[test]
    fn picks_lightweight_openai_and_anthropic_models() {
        let openai = vec![
            "gpt-4o".into(),
            "o3-pro".into(),
            "gpt-4.1-nano".into(),
            "gpt-4o-mini".into(),
        ];
        assert_eq!(
            pick_lightweight_model(&openai, "openai").as_deref(),
            Some("gpt-4.1-nano")
        );

        let claude = vec![
            "claude-opus-4-20250514".into(),
            "claude-sonnet-4-20250514".into(),
            "claude-3-5-haiku-latest".into(),
        ];
        assert_eq!(
            pick_lightweight_model(&claude, "anthropic").as_deref(),
            Some("claude-3-5-haiku-latest")
        );
    }

    #[test]
    fn classifies_model_tiers_accurately() {
        assert_eq!(classify_model_tier("deepseek/deepseek-r1:free"), ModelTier::Free);
        assert_eq!(classify_model_tier("gpt-4.1-mini"), ModelTier::Fast);
        assert_eq!(classify_model_tier("gemini-2.5-flash-lite"), ModelTier::Fast);
        assert_eq!(classify_model_tier("claude-3-5-haiku-latest"), ModelTier::Fast);
        assert_eq!(classify_model_tier("llama-3.1-8b-instant"), ModelTier::Fast);
        assert_eq!(classify_model_tier("gemma-2-27b-it"), ModelTier::Standard);
        assert_eq!(classify_model_tier("llama-2-13b-chat"), ModelTier::Standard);
        assert_eq!(classify_model_tier("mixtral-8x7b"), ModelTier::Standard);
        assert_eq!(classify_model_tier("claude-sonnet-4-5"), ModelTier::Standard);
        assert_eq!(classify_model_tier("claude-opus-4-6"), ModelTier::Flagship);
        assert_eq!(classify_model_tier("o3-pro"), ModelTier::Flagship);
        assert_eq!(classify_model_tier("deepseek-reasoner"), ModelTier::Flagship);
    }
}

/// Relative token / cost footprint tier for a model, used to color-code model pickers
/// consistently across both the GTK4 GUI and the Ratatui TUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelTier {
    /// Zero-cost / `:free` / local models.
    Free,
    /// Lightweight, low-latency, low-token-cost models (mini, nano, flash, haiku, 8b).
    Fast,
    /// General-purpose mid-tier models (sonnet, 4o, gpt-4.1, deepseek-chat).
    Standard,
    /// Heavy flagship or reasoning models with higher token usage (opus, o1/o3/o4, r1, reasoner, thinking).
    Flagship,
}

impl ModelTier {
    pub fn label(self) -> &'static str {
        match self {
            ModelTier::Free => "Free",
            ModelTier::Fast => "Fast",
            ModelTier::Standard => "Std",
            ModelTier::Flagship => "Heavy",
        }
    }
}

/// Classifies a model identifier into a [`ModelTier`] based on its token/cost profile.
pub fn classify_model_tier(model_id: &str) -> ModelTier {
    let id = model_id.to_lowercase();
    let tokens: Vec<&str> = id
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();
    let has_tok = |needle: &str| tokens.contains(&needle);

    if id.ends_with(":free") || has_tok("free") {
        return ModelTier::Free;
    }
    if has_tok("nano")
        || has_tok("lite")
        || has_tok("mini")
        || has_tok("haiku")
        || has_tok("flash")
        || has_tok("instant")
        || has_tok("small")
        || has_tok("8b")
        || has_tok("7b")
        || has_tok("3b")
        || has_tok("1b")
    {
        return ModelTier::Fast;
    }
    if has_tok("opus")
        || has_tok("reasoner")
        || has_tok("thinking")
        || has_tok("ultra")
        || has_tok("405b")
        || has_tok("o1")
        || has_tok("o3")
        || has_tok("o4")
        || has_tok("r1")
        || has_tok("pro")
        || id.contains("gpt-5")
    {
        return ModelTier::Flagship;
    }
    ModelTier::Standard
}

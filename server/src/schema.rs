use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SUPPORTED_SCHEMA_VERSION: u32 = 1;
pub const MAX_EVENTS_PER_BATCH: usize = 25;

const ALLOWED_OS: &[&str] = &["linux", "windows", "macos", "other"];
const ALLOWED_FRONTENDS: &[&str] = &["gui", "tui", "daemon", "cli"];
const ALLOWED_EVENTS: &[&str] = &[
    "session_start",
    "chat_sent",
    "tool_executed",
    "update_outcome",
    "api_error_category",
    "feature_used",
    "app_error",
    "bug_reported",
];
const ALLOWED_DIM_KEYS: &[&str] = &[
    "provider_kind",
    "model",
    "tool",
    "status",
    "category",
    "channel",
    "outcome",
    "feature",
    "from",
    "to",
    "quick_mode",
    "web_search",
    "agent_mode",
    "duration_bucket",
];

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TelemetryBatchInput {
    pub schema_version: u32,
    pub install_id: String,
    pub app_version: String,
    pub os: String,
    #[serde(default)]
    pub os_detail: String,
    pub arch: String,
    #[serde(default)]
    pub desktop: String,
    pub frontend: String,
    pub events: Vec<TelemetryEventInput>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TelemetryEventInput {
    pub event: String,
    #[serde(default)]
    pub ts_unix: i64,
    #[serde(default)]
    pub props: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct ValidatedBatch {
    pub install_id: String,
    pub app_version: String,
    pub os: String,
    pub arch: String,
    pub frontend: String,
    pub seen_day: String,
    pub events: Vec<ValidatedEvent>,
}

#[derive(Debug, Clone)]
pub struct ValidatedEvent {
    pub day: String,
    pub event: String,
    pub dim_key: String,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
    pub schema_version: u32,
    pub server_version: &'static str,
    pub uptime_secs: u64,
}

#[derive(Debug, Serialize)]
pub struct IngestResponse {
    pub accepted: usize,
}

/// Verifies canonical RFC 4122 UUIDv4 (`xxxxxxxx-xxxx-4xxx-[89ab]xxx-xxxxxxxxxxxx`).
pub fn is_valid_uuid_v4(raw: &str) -> bool {
    let b = raw.as_bytes();
    if b.len() != 36 {
        return false;
    }
    for (idx, &ch) in b.iter().enumerate() {
        match idx {
            8 | 13 | 18 | 23 => {
                if ch != b'-' {
                    return false;
                }
            }
            14 => {
                if ch != b'4' {
                    return false;
                }
            }
            19 => {
                let lower = ch.to_ascii_lowercase();
                if !matches!(lower, b'8' | b'9' | b'a' | b'b') {
                    return false;
                }
            }
            _ => {
                if !ch.is_ascii_hexdigit() {
                    return false;
                }
            }
        }
    }
    true
}

fn sanitize_token(raw: &str, max_len: usize) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .take(max_len)
        .collect();
    if cleaned.is_empty() {
        "unknown".to_string()
    } else {
        cleaned
    }
}

fn sanitize_prop_value(val: &serde_json::Value) -> Option<String> {
    let raw = match val {
        serde_json::Value::String(s) => s.trim().to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        _ => return None,
    };
    if raw.is_empty() || raw.len() > 48 {
        return None;
    }
    // Reject anything resembling file paths, URLs, emails, or free-form sentences.
    let lower = raw.to_ascii_lowercase();
    if raw.contains('/')
        || raw.contains('\\')
        || raw.contains('@')
        || raw.contains(' ')
        || lower.contains("http:")
        || lower.contains("https:")
    {
        return None;
    }
    if !raw
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ':'))
    {
        return None;
    }
    Some(raw)
}

fn sanitize_model_name(val: &serde_json::Value) -> Option<String> {
    let raw = match val {
        serde_json::Value::String(s) => s.trim().to_string(),
        _ => return None,
    };
    if raw.is_empty() || raw.len() > 64 {
        return None;
    }
    let lower = raw.to_ascii_lowercase();
    if raw.starts_with('/')
        || raw.contains("..")
        || raw.contains('\\')
        || raw.contains('@')
        || raw.contains(' ')
        || raw.matches('/').count() > 1
        || lower.contains("http:")
        || lower.contains("https:")
    {
        return None;
    }
    if !raw
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ':' | '/'))
    {
        return None;
    }
    Some(raw)
}

fn build_dim_key(props: &BTreeMap<String, serde_json::Value>) -> String {
    let mut parts = Vec::new();
    for key in ALLOWED_DIM_KEYS {
        let parsed = if *key == "model" {
            props.get(*key).and_then(sanitize_model_name)
        } else {
            props.get(*key).and_then(sanitize_prop_value)
        };
        if let Some(val) = parsed {
            parts.push(format!("{key}={val}"));
            if parts.len() >= 5 {
                break;
            }
        }
    }
    let joined = parts.join(",");
    if joined.len() > 220 {
        joined[..220].to_string()
    } else {
        joined
    }
}

fn day_from_ts(ts_unix: i64, now_day: &str) -> String {
    if ts_unix <= 0 {
        return now_day.to_string();
    }
    DateTime::<Utc>::from_timestamp(ts_unix, 0)
        .map(|dt| dt.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| now_day.to_string())
}

pub fn validate_batch(input: TelemetryBatchInput) -> Result<ValidatedBatch, String> {
    if input.schema_version != SUPPORTED_SCHEMA_VERSION {
        return Err(format!(
            "unsupported schema_version {} (expected {SUPPORTED_SCHEMA_VERSION})",
            input.schema_version
        ));
    }
    let install_id = input.install_id.trim().to_ascii_lowercase();
    if !is_valid_uuid_v4(&install_id) {
        return Err("install_id must be a valid UUIDv4".to_string());
    }
    if input.events.is_empty() || input.events.len() > MAX_EVENTS_PER_BATCH {
        return Err(format!(
            "events must contain between 1 and {MAX_EVENTS_PER_BATCH} items"
        ));
    }

    let os_lc = input.os.trim().to_ascii_lowercase();
    let os = if ALLOWED_OS.contains(&os_lc.as_str()) {
        os_lc
    } else {
        return Err(format!("invalid os '{}'", input.os));
    };

    let frontend_lc = input.frontend.trim().to_ascii_lowercase();
    let frontend = if ALLOWED_FRONTENDS.contains(&frontend_lc.as_str()) {
        frontend_lc
    } else {
        return Err(format!("invalid frontend '{}'", input.frontend));
    };

    let arch = sanitize_token(&input.arch.to_ascii_lowercase(), 16);
    let app_version = sanitize_token(input.app_version.trim_start_matches(['v', 'V']), 24);
    let today = Utc::now().format("%Y-%m-%d").to_string();

    let mut validated = Vec::with_capacity(input.events.len());
    for ev in &input.events {
        let ev_name = ev.event.trim().to_ascii_lowercase();
        if !ALLOWED_EVENTS.contains(&ev_name.as_str()) {
            return Err(format!("unsupported event '{}'", ev.event));
        }
        validated.push(ValidatedEvent {
            day: day_from_ts(ev.ts_unix, &today),
            event: ev_name,
            dim_key: build_dim_key(&ev.props),
        });
    }

    Ok(ValidatedBatch {
        install_id,
        app_version,
        os,
        arch,
        frontend,
        seen_day: today,
        events: validated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_v4_validation_works() {
        assert!(is_valid_uuid_v4("550e8400-e29b-41d4-a716-446655440000"));
        assert!(!is_valid_uuid_v4("550e8400-e29b-11d4-a716-446655440000")); // v1, not v4
        assert!(!is_valid_uuid_v4("not-a-uuid"));
    }

    #[test]
    fn strips_pii_props_from_dim_key() {
        let mut props = BTreeMap::new();
        props.insert("tool".into(), serde_json::json!("get_weather"));
        props.insert("status".into(), serde_json::json!("ok"));
        props.insert("model".into(), serde_json::json!("anthropic/claude-sonnet-4-5"));
        props.insert("category".into(), serde_json::json!("/home/user/secret.txt"));
        props.insert("provider_kind".into(), serde_json::json!("user@example.com"));
        let dim = build_dim_key(&props);
        assert_eq!(dim, "model=anthropic/claude-sonnet-4-5,tool=get_weather,status=ok");
    }

    #[test]
    fn rejects_path_traversal_in_model_prop() {
        let mut props = BTreeMap::new();
        props.insert("model".into(), serde_json::json!("/etc/passwd"));
        assert_eq!(build_dim_key(&props), "");
        props.insert("model".into(), serde_json::json!("a/b/c"));
        assert_eq!(build_dim_key(&props), "");
    }
}

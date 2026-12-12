//! Privacy-first, anonymous client telemetry (enabled by default, opt-out anytime in Settings or `:telemetry off`).
//!
//! Never collects prompts, replies, file paths, hostnames, usernames, API keys, or custom URLs.
//! Only coarse categorical metrics (OS family, arch, app version, frontend, model share, bug/error
//! categories, and feature/tool names) are queued and flushed asynchronously to the telemetry server.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const TELEMETRY_SCHEMA_VERSION: u32 = 1;
pub const MAX_RING_EVENTS: usize = 100;
pub const MAX_BATCH_EVENTS: usize = 25;
pub const DEFAULT_TELEMETRY_ENDPOINT: &str = "https://hyprpilot-telemetry.fly.dev";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TelemetryEvent {
    pub event: String,
    pub ts_unix: i64,
    #[serde(default)]
    pub props: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryBatch {
    pub schema_version: u32,
    pub install_id: String,
    pub app_version: String,
    pub os: String,
    pub os_detail: String,
    pub arch: String,
    pub desktop: String,
    pub frontend: String,
    pub events: Vec<TelemetryEvent>,
}

/// Validates canonical RFC 4122 UUIDv4 strings (`xxxxxxxx-xxxx-4xxx-[89ab]xxx-xxxxxxxxxxxx`).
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
                if !matches!(ch.to_ascii_lowercase(), b'8' | b'9' | b'a' | b'b') {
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

/// Generates a random RFC 4122 UUIDv4 string without adding external crate dependencies.
pub fn generate_uuid_v4() -> String {
    let mut bytes = [0u8; 16];
    let mut filled = false;

    #[cfg(unix)]
    {
        use std::io::Read;
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            if f.read_exact(&mut bytes).is_ok() {
                filled = true;
            }
        }
    }

    if !filled {
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        let c = COUNTER.fetch_add(1, Ordering::Relaxed);
        let ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let pid = u64::from(std::process::id());

        let mut h1 = RandomState::new().build_hasher();
        h1.write_u64(ns);
        h1.write_u64(c);
        h1.write_u64(pid);
        let hi = h1.finish();

        let mut h2 = RandomState::new().build_hasher();
        h2.write_u64(hi.rotate_left(17));
        h2.write_u64(c.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let lo = h2.finish();

        bytes[..8].copy_from_slice(&hi.to_le_bytes());
        bytes[8..].copy_from_slice(&lo.to_le_bytes());
    }

    // RFC 4122 version 4 and variant 1 bits
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7],
        bytes[8],
        bytes[9],
        bytes[10],
        bytes[11],
        bytes[12],
        bytes[13],
        bytes[14],
        bytes[15],
    )
}

/// Maps provider/network error strings to coarse safe categories without exposing details or URLs.
pub fn classify_api_error(err_msg: &str) -> &'static str {
    let lc = err_msg.to_ascii_lowercase();
    if lc.contains("401") || lc.contains("unauthorized") || lc.contains("invalid api key") {
        "http_401"
    } else if lc.contains("403") || lc.contains("forbidden") {
        "http_403"
    } else if lc.contains("404") || lc.contains("not found") {
        "http_404"
    } else if lc.contains("429") || lc.contains("rate limit") || lc.contains("too many requests") {
        "http_429"
    } else if lc.contains("500")
        || lc.contains("502")
        || lc.contains("503")
        || lc.contains("504")
        || lc.contains("server error")
    {
        "http_5xx"
    } else if lc.contains("timed out") || lc.contains("timeout") {
        "timeout"
    } else if lc.contains("dns")
        || lc.contains("connect")
        || lc.contains("network")
        || lc.contains("connection refused")
    {
        "network"
    } else {
        "other"
    }
}

/// Resolves the telemetry endpoint from config, `HYPRPILOT_TELEMETRY_URL`, or the built-in default.
pub fn resolve_endpoint(configured: &str) -> Option<String> {
    let trimmed = configured.trim().trim_end_matches('/');
    if !trimmed.is_empty() && (trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Some(trimmed.to_string());
    }
    if let Ok(env_url) = std::env::var("HYPRPILOT_TELEMETRY_URL") {
        let e = env_url.trim().trim_end_matches('/');
        if !e.is_empty() && (e.starts_with("https://") || e.starts_with("http://")) {
            return Some(e.to_string());
        }
    }
    Some(DEFAULT_TELEMETRY_ENDPOINT.to_string())
}

fn sanitize_prop_val_for_key(key: &str, raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if key == "model" {
        if trimmed.is_empty() || trimmed.len() > 64 {
            return None;
        }
        let lower = trimmed.to_ascii_lowercase();
        if trimmed.starts_with('/')
            || trimmed.contains("..")
            || trimmed.contains('\\')
            || trimmed.contains('@')
            || trimmed.contains(' ')
            || trimmed.matches('/').count() > 1
            || lower.contains("http:")
            || lower.contains("https:")
        {
            return None;
        }
        return trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ':' | '/'))
            .then(|| trimmed.to_string());
    }
    if trimmed.is_empty() || trimmed.len() > 48 {
        return None;
    }
    if trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('@')
        || trimmed.contains(' ')
    {
        return None;
    }
    if trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ':'))
    {
        Some(trimmed.to_string())
    } else {
        None
    }
}

/// Thread-safe bounded ring buffer for anonymous opt-out telemetry events.
#[derive(Default)]
pub struct TelemetryClient {
    queue: Mutex<VecDeque<TelemetryEvent>>,
}

impl TelemetryClient {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn queued_len(&self) -> usize {
        self.queue.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    /// Queues an event strictly when `enabled` is `true`. Bounded at [`MAX_RING_EVENTS`].
    pub fn record(&self, enabled: bool, event: &str, props: BTreeMap<String, String>) {
        if !enabled {
            return;
        }
        let clean_ev = event.trim().to_ascii_lowercase();
        if clean_ev.is_empty() || clean_ev.len() > 32 {
            return;
        }
        let mut safe_props = BTreeMap::new();
        for (k, v) in props {
            if let Some(sv) = sanitize_prop_val_for_key(&k, &v) {
                safe_props.insert(k, sv);
            }
        }
        let ts_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        if q.len() >= MAX_RING_EVENTS {
            q.pop_front();
        }
        q.push_back(TelemetryEvent {
            event: clean_ev,
            ts_unix,
            props: safe_props,
        });
    }

    pub fn drain_batch(&self, max: usize) -> Vec<TelemetryEvent> {
        let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        let n = max.min(q.len());
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            if let Some(item) = q.pop_front() {
                out.push(item);
            }
        }
        out
    }

    /// Flushes up to [`MAX_BATCH_EVENTS`] asynchronously to `<endpoint>/v1/telemetry/events`.
    /// Non-blocking UI-safe best-effort: re-queues events cleanly if the network request fails.
    pub async fn flush(
        &self,
        http: &reqwest::Client,
        endpoint: &str,
        install_id: &str,
        frontend: &str,
    ) -> bool {
        if !is_valid_uuid_v4(install_id) {
            return false;
        }
        let events = self.drain_batch(MAX_BATCH_EVENTS);
        if events.is_empty() {
            return true;
        }
        let env = crate::context::detect_environment();
        let batch = TelemetryBatch {
            schema_version: TELEMETRY_SCHEMA_VERSION,
            install_id: install_id.to_string(),
            app_version: crate::APP_VERSION.to_string(),
            os: env.os_family.to_string(),
            os_detail: env.os_pretty.clone(),
            arch: env.arch.to_string(),
            desktop: env.desktop.clone(),
            frontend: frontend.to_string(),
            events: events.clone(),
        };
        let url = format!("{}/v1/telemetry/events", endpoint.trim_end_matches('/'));
        let ok = match http
            .post(&url)
            .timeout(Duration::from_secs(5))
            .json(&batch)
            .send()
            .await
        {
            Ok(resp) => resp.status().is_success(),
            Err(_) => false,
        };
        if !ok {
            let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
            for ev in events.into_iter().rev() {
                if q.len() < MAX_RING_EVENTS {
                    q.push_front(ev);
                }
            }
        }
        ok
    }
}

/// Best-effort background sender for standalone events (e.g. CLI/GUI bug submission).
/// Never runs if `AppConfig.telemetry_enabled` is `false`.
pub fn send_one_shot_event(event: &str, props: BTreeMap<String, String>, frontend: &str) {
    let event = event.to_string();
    let frontend = frontend.to_string();
    std::thread::spawn(move || {
        let mut cfg = crate::storage::config::AppConfig::load_or_recover();
        if !cfg.telemetry_enabled {
            return;
        }
        let had_id = is_valid_uuid_v4(&cfg.telemetry_install_id);
        let install_id = cfg.ensure_telemetry_install_id().to_string();
        if !had_id {
            let _ = cfg.save();
        }
        let Some(endpoint) = resolve_endpoint(&cfg.telemetry_endpoint) else {
            return;
        };
        let client = TelemetryClient::new();
        client.record(true, &event, props);
        if let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() {
            let http = reqwest::Client::new();
            let _ = rt.block_on(client.flush(&http, &endpoint, &install_id, &frontend));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn default_endpoint_and_model_sanitization_work() {
        assert_eq!(
            resolve_endpoint("").as_deref(),
            Some(DEFAULT_TELEMETRY_ENDPOINT)
        );
        let c = TelemetryClient::new();
        let mut p = BTreeMap::new();
        p.insert("model".into(), "anthropic/claude-sonnet-4-5".into());
        p.insert("bad_path".into(), "/etc/passwd".into());
        c.record(true, "chat_sent", p);
        let drained = c.drain_batch(5);
        assert_eq!(
            drained[0].props.get("model").map(String::as_str),
            Some("anthropic/claude-sonnet-4-5")
        );
        assert!(!drained[0].props.contains_key("bad_path"));
    }

    #[test]
    fn generates_valid_unique_uuid_v4s() {
        let a = generate_uuid_v4();
        let b = generate_uuid_v4();
        assert!(is_valid_uuid_v4(&a), "invalid uuid a: {a}");
        assert!(is_valid_uuid_v4(&b), "invalid uuid b: {b}");
        assert_ne!(a, b);
    }

    #[test]
    fn ring_buffer_respects_opt_in_and_cap() {
        let client = TelemetryClient::new();
        client.record(false, "session_start", BTreeMap::new());
        assert_eq!(client.queued_len(), 0);

        for i in 0..115 {
            let mut p = BTreeMap::new();
            p.insert("tool".into(), format!("t{i}"));
            p.insert("secret".into(), "/home/noor/secret".into());
            client.record(true, "tool_executed", p);
        }
        assert_eq!(client.queued_len(), MAX_RING_EVENTS);
        let batch = client.drain_batch(MAX_BATCH_EVENTS);
        assert_eq!(batch.len(), MAX_BATCH_EVENTS);
        // Earliest 15 dropped -> first surviving is t15; path value stripped
        assert_eq!(batch[0].props.get("tool").map(String::as_str), Some("t15"));
        assert!(!batch[0].props.contains_key("secret"));
    }

    #[test]
    fn api_error_classifier_maps_expected_categories() {
        assert_eq!(classify_api_error("HTTP 401 Unauthorized"), "http_401");
        assert_eq!(classify_api_error("HTTP 429 too many requests"), "http_429");
        assert_eq!(classify_api_error("request timed out after 30s"), "timeout");
        assert_eq!(classify_api_error("dns lookup failed"), "network");
    }

    #[tokio::test]
    async fn flush_posts_valid_batch_to_http_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut buf = [0u8; 4096];
            let n = sock.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let _ = sock.write_all(b"HTTP/1.1 202 Accepted\r\nContent-Length: 15\r\n\r\n{\"accepted\":1}");
            req
        });

        let client = TelemetryClient::new();
        let mut props = BTreeMap::new();
        props.insert("provider_kind".into(), "gemini".into());
        client.record(true, "session_start", props);

        let id = generate_uuid_v4();
        let http = reqwest::Client::new();
        let endpoint = format!("http://{addr}");
        assert!(client.flush(&http, &endpoint, &id, "daemon").await);
        assert_eq!(client.queued_len(), 0);

        let raw_req = handle.join().unwrap();
        assert!(raw_req.contains("POST /v1/telemetry/events"));
        assert!(raw_req.contains("\"schema_version\":1"));
        assert!(raw_req.contains(&id));
    }
}

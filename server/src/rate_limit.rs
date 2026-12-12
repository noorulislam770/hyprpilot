use axum::http::HeaderMap;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// In-memory per-IP fixed-window rate limiter. Client IPs are never written to disk.
pub struct RateLimiter {
    limit_per_min: u32,
    buckets: Mutex<HashMap<String, (Instant, u32)>>,
}

impl RateLimiter {
    pub fn new(limit_per_min: u32) -> Self {
        Self {
            limit_per_min: limit_per_min.max(1),
            buckets: Mutex::new(HashMap::new()),
        }
    }

    pub fn allow(&self, ip_key: &str) -> bool {
        let now = Instant::now();
        let window = Duration::from_secs(60);
        let mut guard = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        if guard.len() > 1024 {
            guard.retain(|_, (started, _)| now.duration_since(*started) < window);
        }
        let entry = guard.entry(ip_key.to_string()).or_insert((now, 0));
        if now.duration_since(entry.0) >= window {
            *entry = (now, 1);
            return true;
        }
        if entry.1 >= self.limit_per_min {
            return false;
        }
        entry.1 += 1;
        true
    }
}

pub fn extract_client_ip(headers: &HeaderMap, peer: Option<SocketAddr>) -> String {
    for name in ["cf-connecting-ip", "fly-client-ip", "x-forwarded-for"] {
        if let Some(val) = headers.get(name).and_then(|v| v.to_str().ok()) {
            let first = val.split(',').next().unwrap_or("").trim();
            if !first.is_empty() {
                return first.to_string();
            }
        }
    }
    peer.map(|a| a.ip().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

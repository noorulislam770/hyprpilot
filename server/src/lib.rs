pub mod config;
pub mod dashboard;
pub mod db;
pub mod rate_limit;
pub mod schema;

use axum::{
    Json, Router,
    extract::{ConnectInfo, DefaultBodyLimit, FromRequestParts, Query, State},
    http::{HeaderMap, StatusCode, header, request::Parts},
    response::{Html, IntoResponse, Redirect},
    routing::{get, post},
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tower_http::cors::CorsLayer;

use config::ServerConfig;
use dashboard::ADMIN_DASHBOARD_HTML;
use db::{SummaryReport, TelemetryDb};
use rate_limit::{RateLimiter, extract_client_ip};
use schema::{
    HealthResponse, IngestResponse, SUPPORTED_SCHEMA_VERSION, TelemetryBatchInput, validate_batch,
};

const SESSION_COOKIE_NAME: &str = "hp_session";
const SESSION_TTL_HOURS: i64 = 24;

pub struct AppState {
    pub db: TelemetryDb,
    pub limiter: RateLimiter,
    pub admin_token: Option<String>,
    pub admin_user: String,
    pub admin_pass: String,
    pub sessions: Mutex<HashMap<String, (String, DateTime<Utc>)>>,
}

impl AppState {
    pub fn from_config(cfg: &ServerConfig) -> anyhow::Result<Self> {
        let db = TelemetryDb::open(&cfg.db_path)?;
        Ok(Self {
            db,
            limiter: RateLimiter::new(cfg.rate_limit_per_min),
            admin_token: cfg.admin_token.clone(),
            admin_user: cfg.admin_user.clone(),
            admin_pass: cfg.admin_pass.clone(),
            sessions: Mutex::new(HashMap::new()),
        })
    }

    pub fn in_memory_for_test(
        admin_token: Option<&str>,
        rate_limit_per_min: u32,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            db: TelemetryDb::open_in_memory()?,
            limiter: RateLimiter::new(rate_limit_per_min),
            admin_token: admin_token.map(str::to_string),
            admin_user: "noor".to_string(),
            admin_pass: "pilot1234".to_string(),
            sessions: Mutex::new(HashMap::new()),
        })
    }
}

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(|| async { Redirect::temporary("/admin") }))
        .route("/v1/health", get(health_handler))
        .route(
            "/v1/telemetry/events",
            post(ingest_events_handler).layer(DefaultBodyLimit::max(64 * 1024)),
        )
        .route("/v1/admin/login", post(admin_login_handler))
        .route("/v1/admin/logout", post(admin_logout_handler))
        .route("/v1/admin/me", get(admin_me_handler))
        .route("/v1/admin/summary", get(admin_summary_handler))
        .route("/admin", get(admin_page_handler))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn health_handler() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "hyprpilot-telemetry-server",
        schema_version: SUPPORTED_SCHEMA_VERSION,
    })
}

struct OptionalPeerAddr(Option<SocketAddr>);

impl<S> FromRequestParts<S> for OptionalPeerAddr
where
    S: Send + Sync,
{
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let addr = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ci| ci.0);
        Ok(Self(addr))
    }
}

async fn ingest_events_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    OptionalPeerAddr(peer): OptionalPeerAddr,
    Json(payload): Json<TelemetryBatchInput>,
) -> Result<(StatusCode, Json<IngestResponse>), (StatusCode, String)> {
    let ip = extract_client_ip(&headers, peer);
    if !state.limiter.allow(&ip) {
        return Err((StatusCode::TOO_MANY_REQUESTS, "rate limit exceeded".into()));
    }
    let validated = validate_batch(payload).map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    let accepted = state
        .db
        .ingest_batch(&validated)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")))?;
    Ok((StatusCode::ACCEPTED, Json(IngestResponse { accepted })))
}

#[derive(Debug, Deserialize)]
struct SummaryQuery {
    #[serde(default = "default_days")]
    days: u32,
    #[serde(default)]
    os: Option<String>,
}

fn default_days() -> u32 {
    30
}

#[derive(Debug, Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Debug, Serialize)]
struct AuthStatusResponse {
    authenticated: bool,
    username: String,
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn generate_session_token() -> String {
    let mut bytes = [0u8; 24];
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
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let c = SEQ.fetch_add(1, Ordering::Relaxed);
        let ns = Utc::now().timestamp_nanos_opt().unwrap_or(0) as u64;
        for (idx, chunk) in bytes.chunks_mut(8).enumerate() {
            let mut h = RandomState::new().build_hasher();
            h.write_u64(ns.wrapping_add(idx as u64 * 0x9E37_79B9_7F4A_7C15));
            h.write_u64(c);
            chunk.copy_from_slice(&h.finish().to_le_bytes());
        }
    }
    let mut hex = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

fn extract_session_cookie(headers: &HeaderMap) -> Option<String> {
    let cookie_hdr = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in cookie_hdr.split(';') {
        let trimmed = part.trim();
        if let Some(val) = trimmed.strip_prefix(&format!("{SESSION_COOKIE_NAME}=")) {
            let tok = val.trim();
            if !tok.is_empty() {
                return Some(tok.to_string());
            }
        }
    }
    None
}

fn authenticate_admin(state: &AppState, headers: &HeaderMap) -> Option<String> {
    if let Some(expected) = state.admin_token.as_deref() {
        let supplied = headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .unwrap_or("");
        if !supplied.is_empty() && constant_time_eq(supplied.as_bytes(), expected.as_bytes()) {
            return Some(state.admin_user.clone());
        }
    }

    let tok = extract_session_cookie(headers)?;
    let now = Utc::now();
    let mut sessions = state.sessions.lock().unwrap_or_else(|e| e.into_inner());
    sessions.retain(|_, (_, exp)| *exp > now);
    sessions.get(&tok).map(|(user, _)| user.clone())
}

fn is_https_request(headers: &HeaderMap) -> bool {
    headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.eq_ignore_ascii_case("https"))
}

async fn admin_login_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    OptionalPeerAddr(peer): OptionalPeerAddr,
    Json(req): Json<LoginRequest>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let ip = extract_client_ip(&headers, peer);
    if !state.limiter.allow(&format!("login:{ip}")) {
        return Err((StatusCode::TOO_MANY_REQUESTS, "too many login attempts".into()));
    }
    let user_ok = constant_time_eq(req.username.trim().as_bytes(), state.admin_user.as_bytes());
    let pass_ok = constant_time_eq(req.password.as_bytes(), state.admin_pass.as_bytes());
    if !user_ok || !pass_ok {
        return Err((StatusCode::UNAUTHORIZED, "Invalid username or password".into()));
    }

    let token = generate_session_token();
    let expires = Utc::now() + Duration::hours(SESSION_TTL_HOURS);
    {
        let mut sessions = state.sessions.lock().unwrap_or_else(|e| e.into_inner());
        let now = Utc::now();
        sessions.retain(|_, (_, exp)| *exp > now);
        sessions.insert(token.clone(), (state.admin_user.clone(), expires));
    }

    let secure_attr = if is_https_request(&headers) { "; Secure" } else { "" };
    let cookie = format!(
        "{SESSION_COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}{secure_attr}",
        SESSION_TTL_HOURS * 3600
    );
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::SET_COOKIE,
        cookie.parse().map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "failed to encode cookie".to_string(),
            )
        })?,
    );
    Ok((
        StatusCode::OK,
        resp_headers,
        Json(AuthStatusResponse {
            authenticated: true,
            username: state.admin_user.clone(),
        }),
    ))
}

async fn admin_logout_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Some(tok) = extract_session_cookie(&headers) {
        let mut sessions = state.sessions.lock().unwrap_or_else(|e| e.into_inner());
        sessions.remove(&tok);
    }
    let secure_attr = if is_https_request(&headers) { "; Secure" } else { "" };
    let clear = format!(
        "{SESSION_COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure_attr}"
    );
    let mut resp_headers = HeaderMap::new();
    if let Ok(val) = clear.parse() {
        resp_headers.insert(header::SET_COOKIE, val);
    }
    (
        StatusCode::OK,
        resp_headers,
        Json(AuthStatusResponse {
            authenticated: false,
            username: String::new(),
        }),
    )
}

async fn admin_me_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<AuthStatusResponse>, (StatusCode, String)> {
    let Some(user) = authenticate_admin(&state, &headers) else {
        return Err((StatusCode::UNAUTHORIZED, "authentication required".into()));
    };
    Ok(Json(AuthStatusResponse {
        authenticated: true,
        username: user,
    }))
}

async fn admin_summary_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<SummaryQuery>,
) -> Result<Json<SummaryReport>, (StatusCode, String)> {
    if authenticate_admin(&state, &headers).is_none() {
        return Err((StatusCode::UNAUTHORIZED, "authentication required".into()));
    }
    let report = state
        .db
        .query_summary(q.days, q.os.as_deref())
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")))?;
    Ok(Json(report))
}

async fn admin_page_handler() -> Html<&'static str> {
    Html(ADMIN_DASHBOARD_HTML)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn sample_batch_json(install_id: &str, count: usize) -> serde_json::Value {
        let events: Vec<serde_json::Value> = (0..count)
            .map(|i| match i % 3 {
                0 => serde_json::json!({
                    "event": "chat_sent",
                    "ts_unix": 0,
                    "props": {
                        "provider_kind": "Gemini",
                        "model": "gemini-2.5-flash",
                        "web_search": "true",
                        "agent_mode": "false",
                        "prompt_secret": "should-never-store",
                        "category": "/home/alice/file.txt"
                    }
                }),
                1 => serde_json::json!({
                    "event": "tool_executed",
                    "ts_unix": 0,
                    "props": { "tool": "get_weather", "status": "ok" }
                }),
                _ => serde_json::json!({
                    "event": "bug_reported",
                    "ts_unix": 0,
                    "props": { "channel": "github_api", "status": "created" }
                }),
            })
            .collect();
        serde_json::json!({
            "schema_version": 1,
            "install_id": install_id,
            "app_version": "0.27.0",
            "os": "linux",
            "os_detail": "Arch Linux",
            "arch": "x86_64",
            "desktop": "Hyprland",
            "frontend": "gui",
            "events": events
        })
    }

    #[tokio::test]
    async fn health_ingest_and_admin_summary_work_end_to_end() {
        let state = Arc::new(AppState::in_memory_for_test(Some("secret-admin"), 60).unwrap());
        let app = build_router(state);

        let health_resp = app
            .clone()
            .oneshot(Request::builder().uri("/v1/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(health_resp.status(), StatusCode::OK);

        let batch = sample_batch_json("550e8400-e29b-41d4-a716-446655440000", 3);
        let ingest_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/telemetry/events")
                    .header("content-type", "application/json")
                    .body(Body::from(batch.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ingest_resp.status(), StatusCode::ACCEPTED);

        // Unauthorized without bearer token or cookie
        let unauth = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/v1/admin/summary?days=7")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

        // Authorized via Bearer token returns model & bug breakdowns with PII stripped
        let ok = app
            .oneshot(
                Request::builder()
                    .uri("/v1/admin/summary?days=7")
                    .header("authorization", "Bearer secret-admin")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ok.status(), StatusCode::OK);
        let bytes = ok.into_body().collect().await.unwrap().to_bytes();
        let summary: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(summary["total_installs"], 1);
        assert_eq!(summary["total_events"], 3);
        assert_eq!(summary["total_chats"], 1);
        assert_eq!(summary["total_tool_calls"], 1);
        assert_eq!(summary["total_bugs_reported"], 1);
        assert_eq!(summary["by_model"][0]["label"], "gemini-2.5-flash");
        assert_eq!(summary["by_model"][0]["count"], 1);
        let dumped = summary.to_string();
        assert!(!dumped.contains("should-never-store"));
        assert!(!dumped.contains("/home/alice"));
    }

    #[tokio::test]
    async fn session_login_cookie_protects_summary_and_rejects_bad_passwords() {
        let state = Arc::new(AppState::in_memory_for_test(None, 60).unwrap());
        let app = build_router(state);

        // Bad password -> 401
        let bad_login = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/admin/login")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"username":"noor","password":"wrong"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_login.status(), StatusCode::UNAUTHORIZED);

        // Valid default credentials noor / pilot1234 -> 200 + Set-Cookie
        let good_login = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/admin/login")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"username":"noor","password":"pilot1234"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(good_login.status(), StatusCode::OK);
        let set_cookie = good_login
            .headers()
            .get(header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string();

        // Cookie authorizes /v1/admin/summary
        let summary_resp = app
            .oneshot(
                Request::builder()
                    .uri("/v1/admin/summary?days=30&os=all")
                    .header(header::COOKIE, set_cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(summary_resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn rejects_invalid_uuid_oversized_batch_and_enforces_rate_limit() {
        let state = Arc::new(AppState::in_memory_for_test(None, 2).unwrap());
        let app = build_router(state);

        let unauth = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/v1/admin/summary")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

        let bad_uuid = sample_batch_json("not-a-uuid", 1);
        let r1 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/telemetry/events")
                    .header("content-type", "application/json")
                    .body(Body::from(bad_uuid.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r1.status(), StatusCode::BAD_REQUEST);

        let big_batch = sample_batch_json("550e8400-e29b-41d4-a716-446655440000", 26);
        let r2 = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/telemetry/events")
                    .header("content-type", "application/json")
                    .body(Body::from(big_batch.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r2.status(), StatusCode::BAD_REQUEST);

        let ok_batch = sample_batch_json("550e8400-e29b-41d4-a716-446655440000", 1);
        let r3 = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/telemetry/events")
                    .header("content-type", "application/json")
                    .body(Body::from(ok_batch.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r3.status(), StatusCode::TOO_MANY_REQUESTS);
    }
}

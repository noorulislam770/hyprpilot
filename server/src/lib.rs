pub mod config;
pub mod dashboard;
pub mod db;
pub mod landing;
pub mod rate_limit;
pub mod schema;

use axum::{
    Json, Router,
    extract::{ConnectInfo, DefaultBodyLimit, FromRequestParts, Query, State},
    http::{HeaderMap, StatusCode, header, request::Parts},
    response::{Html, IntoResponse},
    routing::{get, post},
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

use config::ServerConfig;
use dashboard::ADMIN_DASHBOARD_HTML;
use db::{SummaryReport, SyncRecordPayload, TelemetryDb};
use landing::LANDING_PAGE_HTML;
use rate_limit::{RateLimiter, extract_client_ip};
use schema::{
    HealthResponse, IngestResponse, SUPPORTED_SCHEMA_VERSION, TelemetryBatchInput, validate_batch,
};

const SESSION_COOKIE_NAME: &str = "hp_session";
const SESSION_TTL_HOURS: i64 = 24;

/// Exact version of the running telemetry server binary (from `server/Cargo.toml`).
pub const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

static STARTED_AT: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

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
        STARTED_AT.get_or_init(std::time::Instant::now);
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
    build_router_with_docs(state, docs_directory())
}

fn docs_directory() -> PathBuf {
    std::env::var_os("HYPRPILOT_DOCS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/site"))
}

fn build_router_with_docs(state: Arc<AppState>, docs_dir: PathBuf) -> Router {
    Router::new()
        .route("/", get(landing_page_handler))
        .nest_service(
            "/docs",
            ServeDir::new(docs_dir).append_index_html_on_directories(true),
        )
        .route("/v1/health", get(health_handler))
        .route(
            "/v1/telemetry/events",
            post(ingest_events_handler).layer(DefaultBodyLimit::max(64 * 1024)),
        )
        // Admin Console & Operations
        .route("/v1/admin/login", post(admin_login_handler))
        .route("/v1/admin/logout", post(admin_logout_handler))
        .route("/v1/admin/me", get(admin_me_handler))
        .route("/v1/admin/summary", get(admin_summary_handler))
        .route("/v1/admin/password", post(admin_change_password_handler))
        .route("/v1/admin/reset-telemetry", post(admin_reset_telemetry_handler))
        .route("/admin", get(admin_page_handler))
        // Cloud Phase 2: Account Auth & Zero-Knowledge E2EE Cross-Device Sync
        .route("/v1/auth/register", post(sync_register_handler))
        .route("/v1/auth/login", post(sync_login_handler))
        .route("/v1/auth/logout", post(sync_logout_handler))
        .route("/v1/auth/me", get(sync_me_handler))
        .route("/v1/sync/pull", get(sync_pull_handler))
        .route(
            "/v1/sync/push",
            post(sync_push_handler).layer(DefaultBodyLimit::max(2 * 1024 * 1024)),
        )
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn health_handler() -> Json<HealthResponse> {
    let started = STARTED_AT.get_or_init(std::time::Instant::now);
    Json(HealthResponse {
        status: "ok",
        service: "hyprpilot-telemetry-server",
        schema_version: SUPPORTED_SCHEMA_VERSION,
        server_version: SERVER_VERSION,
        uptime_secs: started.elapsed().as_secs(),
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

#[derive(Debug, Deserialize)]
struct ChangePasswordRequest {
    current_password: String,
    new_password: String,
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

fn extract_bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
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
    if let (Some(expected), Some(supplied)) =
        (state.admin_token.as_deref(), extract_bearer_token(headers))
    {
        if constant_time_eq(supplied.as_bytes(), expected.as_bytes()) {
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
    let pass_ok = state.db.verify_admin_password(&req.password, &state.admin_pass);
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

async fn admin_change_password_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<ChangePasswordRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    if authenticate_admin(&state, &headers).is_none() {
        return Err((StatusCode::UNAUTHORIZED, "authentication required".into()));
    }
    if !state
        .db
        .verify_admin_password(&req.current_password, &state.admin_pass)
    {
        return Err((StatusCode::UNAUTHORIZED, "Current password is incorrect".into()));
    }
    state
        .db
        .set_admin_password_override(&req.new_password)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("{e}")))?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn admin_reset_telemetry_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    if authenticate_admin(&state, &headers).is_none() {
        return Err((StatusCode::UNAUTHORIZED, "authentication required".into()));
    }
    state
        .db
        .reset_telemetry()
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")))?;
    Ok(Json(serde_json::json!({ "reset": true })))
}

async fn admin_page_handler() -> Html<&'static str> {
    Html(ADMIN_DASHBOARD_HTML)
}

async fn landing_page_handler() -> Html<&'static str> {
    Html(LANDING_PAGE_HTML)
}

// ---------------------------------------------------------------------------
// Cloud Phase 2: Account Auth & Zero-Knowledge E2EE Sync Handlers
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct SyncAuthRequest {
    username: String,
    password: String,
    #[serde(default)]
    device_name: String,
}

#[derive(Debug, Serialize)]
struct SyncAuthResponse {
    user_id: String,
    username: String,
    kdf_salt_b64: String,
    access_token: String,
}

#[derive(Debug, Serialize)]
struct SyncMeResponse {
    user_id: String,
    username: String,
    kdf_salt_b64: String,
    synced_records: u64,
}

#[derive(Debug, Deserialize)]
struct SyncPullQuery {
    #[serde(default)]
    since_ts: i64,
    #[serde(default = "default_pull_limit")]
    limit: usize,
}

fn default_pull_limit() -> usize {
    100
}

#[derive(Debug, Serialize)]
struct SyncPullResponse {
    server_ts: i64,
    records: Vec<SyncRecordPayload>,
    has_more: bool,
}

#[derive(Debug, Deserialize)]
struct SyncPushRequest {
    records: Vec<SyncRecordPayload>,
}

#[derive(Debug, Serialize)]
struct SyncPushResponse {
    accepted: usize,
    server_ts: i64,
}

async fn sync_register_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    OptionalPeerAddr(peer): OptionalPeerAddr,
    Json(req): Json<SyncAuthRequest>,
) -> Result<(StatusCode, Json<SyncAuthResponse>), (StatusCode, String)> {
    let ip = extract_client_ip(&headers, peer);
    if !state.limiter.allow(&format!("sync_reg:{ip}")) {
        return Err((StatusCode::TOO_MANY_REQUESTS, "rate limit exceeded".into()));
    }
    let session = state
        .db
        .register_user(&req.username, &req.password, &req.device_name)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("{e}")))?;
    Ok((
        StatusCode::CREATED,
        Json(SyncAuthResponse {
            user_id: session.user_id,
            username: session.username,
            kdf_salt_b64: session.kdf_salt_b64,
            access_token: session.access_token,
        }),
    ))
}

async fn sync_login_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    OptionalPeerAddr(peer): OptionalPeerAddr,
    Json(req): Json<SyncAuthRequest>,
) -> Result<Json<SyncAuthResponse>, (StatusCode, String)> {
    let ip = extract_client_ip(&headers, peer);
    if !state.limiter.allow(&format!("sync_login:{ip}")) {
        return Err((StatusCode::TOO_MANY_REQUESTS, "rate limit exceeded".into()));
    }
    let session = state
        .db
        .login_user(&req.username, &req.password, &req.device_name)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("auth error: {e}")))?
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "Invalid username or password".to_string()))?;
    Ok(Json(SyncAuthResponse {
        user_id: session.user_id,
        username: session.username,
        kdf_salt_b64: session.kdf_salt_b64,
        access_token: session.access_token,
    }))
}

async fn sync_logout_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Json<serde_json::Value> {
    if let Some(tok) = extract_bearer_token(&headers) {
        let _ = state.db.revoke_sync_token(tok);
    }
    Json(serde_json::json!({ "ok": true }))
}

async fn sync_me_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<SyncMeResponse>, (StatusCode, String)> {
    let tok = extract_bearer_token(&headers)
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "missing bearer token".to_string()))?;
    let (user_id, username, kdf_salt_b64) = state
        .db
        .authenticate_sync_token(tok)
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "invalid or expired token".to_string()))?;
    let synced_records = state.db.count_user_sync_records(&user_id);
    Ok(Json(SyncMeResponse {
        user_id,
        username,
        kdf_salt_b64,
        synced_records,
    }))
}

async fn sync_pull_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<SyncPullQuery>,
) -> Result<Json<SyncPullResponse>, (StatusCode, String)> {
    let tok = extract_bearer_token(&headers)
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "missing bearer token".to_string()))?;
    let (user_id, _, _) = state
        .db
        .authenticate_sync_token(tok)
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "invalid or expired token".to_string()))?;
    let (server_ts, records, has_more) = state
        .db
        .pull_sync_records(&user_id, q.since_ts, q.limit)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("sync pull error: {e}")))?;
    Ok(Json(SyncPullResponse {
        server_ts,
        records,
        has_more,
    }))
}

async fn sync_push_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<SyncPushRequest>,
) -> Result<Json<SyncPushResponse>, (StatusCode, String)> {
    let tok = extract_bearer_token(&headers)
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "missing bearer token".to_string()))?;
    let (user_id, _, _) = state
        .db
        .authenticate_sync_token(tok)
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, "invalid or expired token".to_string()))?;
    let (accepted, server_ts) = state
        .db
        .push_sync_records(&user_id, &req.records)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("{e}")))?;
    Ok(Json(SyncPushResponse {
        accepted,
        server_ts,
    }))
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
            "app_version": "0.28.0",
            "os": "linux",
            "os_detail": "Arch Linux",
            "arch": "x86_64",
            "desktop": "Hyprland",
            "frontend": "gui",
            "events": events
        })
    }

    #[tokio::test]
    async fn public_landing_page_and_admin_dashboard_are_separate() {
        let state = Arc::new(AppState::in_memory_for_test(None, 60).unwrap());
        let app = build_router(state);

        let landing = app
            .clone()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(landing.status(), StatusCode::OK);
        let landing_html = landing.into_body().collect().await.unwrap().to_bytes();
        let landing_html = String::from_utf8_lossy(&landing_html);
        assert!(landing_html.contains("Your AI, at home on your desktop"));
        assert!(
            landing_html.contains("api.github.com/repos/noorulislam770/hyprpilot/releases/latest")
        );
        assert!(landing_html.contains("id=\"contribute\""));
        assert!(landing_html.contains("href=\"/docs/\">Documentation</a>"));
        assert!(!landing_html.contains("Admin Console &amp; Operations"));

        let admin = app
            .oneshot(
                Request::builder()
                    .uri("/admin")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(admin.status(), StatusCode::OK);
        let admin_html = admin.into_body().collect().await.unwrap().to_bytes();
        assert!(String::from_utf8_lossy(&admin_html).contains("HyprPilot Analytics"));
    }

    #[tokio::test]
    async fn docs_route_serves_generated_static_files() {
        let docs_dir =
            std::env::temp_dir().join(format!("hyprpilot-docs-route-test-{}", std::process::id()));
        std::fs::create_dir_all(docs_dir.join("assets")).unwrap();
        std::fs::write(
            docs_dir.join("index.html"),
            "<!doctype html><title>Docs fixture</title>",
        )
        .unwrap();
        std::fs::write(docs_dir.join("assets/site.css"), "body { color: red; }").unwrap();

        let state = Arc::new(AppState::in_memory_for_test(None, 60).unwrap());
        let app = build_router_with_docs(state, docs_dir.clone());

        let index = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/docs/")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(index.status(), StatusCode::OK);
        assert!(
            String::from_utf8_lossy(&index.into_body().collect().await.unwrap().to_bytes())
                .contains("Docs fixture")
        );

        let asset = app
            .oneshot(
                Request::builder()
                    .uri("/docs/assets/site.css")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(asset.status(), StatusCode::OK);
        assert_eq!(
            String::from_utf8_lossy(&asset.into_body().collect().await.unwrap().to_bytes()),
            "body { color: red; }"
        );

        std::fs::remove_dir_all(docs_dir).unwrap();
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
        let hb = health_resp.into_body().collect().await.unwrap().to_bytes();
        let hj: serde_json::Value = serde_json::from_slice(&hb).unwrap();
        assert_eq!(hj["server_version"], SERVER_VERSION);
        assert!(hj["uptime_secs"].is_u64());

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
        let dumped = summary.to_string();
        assert!(!dumped.contains("should-never-store"));
        assert!(!dumped.contains("/home/alice"));
    }

    #[tokio::test]
    async fn session_login_password_rotation_and_reset_telemetry_work() {
        let state = Arc::new(AppState::in_memory_for_test(None, 60).unwrap());
        let app = build_router(state);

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
        let cookie = good_login
            .headers()
            .get(header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_string();

        // Rotate password
        let chg = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/admin/password")
                    .header("content-type", "application/json")
                    .header(header::COOKIE, &cookie)
                    .body(Body::from(
                        r#"{"current_password":"pilot1234","new_password":"NewStrongPass99!"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(chg.status(), StatusCode::OK);

        // Old password now rejected; new password works
        let old_try = app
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
        assert_eq!(old_try.status(), StatusCode::UNAUTHORIZED);

        let new_try = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/admin/login")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"username":"noor","password":"NewStrongPass99!"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(new_try.status(), StatusCode::OK);

        // Ingest then reset telemetry
        let batch = sample_batch_json("550e8400-e29b-41d4-a716-446655440000", 1);
        let _ = app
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
        let rst = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/admin/reset-telemetry")
                    .header(header::COOKIE, &cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(rst.status(), StatusCode::OK);

        let summary_resp = app
            .oneshot(
                Request::builder()
                    .uri("/v1/admin/summary?days=30")
                    .header(header::COOKIE, &cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let bytes = summary_resp.into_body().collect().await.unwrap().to_bytes();
        let summary: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(summary["total_installs"], 0);
        assert_eq!(summary["total_events"], 0);
    }

    #[tokio::test]
    async fn phase2_sync_register_login_push_and_pull_roundtrip() {
        let state = Arc::new(AppState::in_memory_for_test(None, 60).unwrap());
        let app = build_router(state);

        let reg = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/auth/register")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"username":"alice_e2ee","password":"SyncUserPass123","device_name":"archbox"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(reg.status(), StatusCode::CREATED);
        let reg_bytes = reg.into_body().collect().await.unwrap().to_bytes();
        let reg_json: serde_json::Value = serde_json::from_slice(&reg_bytes).unwrap();
        let token = reg_json["access_token"].as_str().unwrap().to_string();
        assert!(!reg_json["kdf_salt_b64"].as_str().unwrap().is_empty());

        let push = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/sync/push")
                    .header("content-type", "application/json")
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .body(Body::from(
                        serde_json::json!({
                            "records": [{
                                "record_kind": "conversation",
                                "record_id": "550e8400-e29b-41d4-a716-446655440000",
                                "lamport_ts": 1,
                                "ciphertext_b64": "ZW5jcnlwdGVk",
                                "nonce_b64": "bm9uY2UxMjM0NTY=",
                                "deleted": false,
                                "updated_at_ms": 1700000000000i64
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(push.status(), StatusCode::OK);

        let pull = app
            .oneshot(
                Request::builder()
                    .uri("/v1/sync/pull?since_ts=0")
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(pull.status(), StatusCode::OK);
        let pull_bytes = pull.into_body().collect().await.unwrap().to_bytes();
        let pull_json: serde_json::Value = serde_json::from_slice(&pull_bytes).unwrap();
        assert_eq!(pull_json["server_ts"], 1);
        assert_eq!(pull_json["records"][0]["ciphertext_b64"], "ZW5jcnlwdGVk");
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

pub mod config;
pub mod dashboard;
pub mod db;
pub mod rate_limit;
pub mod schema;

use axum::{
    Json, Router,
    extract::{ConnectInfo, DefaultBodyLimit, FromRequestParts, Query, State},
    http::{HeaderMap, StatusCode, request::Parts},
    response::Html,
    routing::{get, post},
};
use std::convert::Infallible;
use serde::Deserialize;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;

use config::ServerConfig;
use dashboard::ADMIN_DASHBOARD_HTML;
use db::{SummaryReport, TelemetryDb};
use rate_limit::{RateLimiter, extract_client_ip};
use schema::{
    HealthResponse, IngestResponse, SUPPORTED_SCHEMA_VERSION, TelemetryBatchInput, validate_batch,
};

pub struct AppState {
    pub db: TelemetryDb,
    pub limiter: RateLimiter,
    pub admin_token: Option<String>,
}

impl AppState {
    pub fn from_config(cfg: &ServerConfig) -> anyhow::Result<Self> {
        let db = TelemetryDb::open(&cfg.db_path)?;
        Ok(Self {
            db,
            limiter: RateLimiter::new(cfg.rate_limit_per_min),
            admin_token: cfg.admin_token.clone(),
        })
    }

    pub fn in_memory_for_test(admin_token: Option<&str>, rate_limit_per_min: u32) -> anyhow::Result<Self> {
        Ok(Self {
            db: TelemetryDb::open_in_memory()?,
            limiter: RateLimiter::new(rate_limit_per_min),
            admin_token: admin_token.map(str::to_string),
        })
    }
}

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/v1/health", get(health_handler))
        .route(
            "/v1/telemetry/events",
            post(ingest_events_handler).layer(DefaultBodyLimit::max(64 * 1024)),
        )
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
}

fn default_days() -> u32 {
    30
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

async fn admin_summary_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<SummaryQuery>,
) -> Result<Json<SummaryReport>, (StatusCode, String)> {
    let Some(expected) = state.admin_token.as_deref() else {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            "HYPRPILOT_ADMIN_TOKEN is not configured".into(),
        ));
    };
    let supplied = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    if !constant_time_eq(supplied.as_bytes(), expected.as_bytes()) {
        return Err((StatusCode::UNAUTHORIZED, "invalid admin token".into()));
    }
    let report = state
        .db
        .query_summary(q.days)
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
            .map(|i| {
                serde_json::json!({
                    "event": if i % 2 == 0 { "session_start" } else { "tool_executed" },
                    "ts_unix": 0,
                    "props": {
                        "tool": "get_weather",
                        "status": "ok",
                        "prompt_secret": "should-never-store",
                        "category": "/home/alice/file.txt"
                    }
                })
            })
            .collect();
        serde_json::json!({
            "schema_version": 1,
            "install_id": install_id,
            "app_version": "0.23.0",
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

        let batch = sample_batch_json("550e8400-e29b-41d4-a716-446655440000", 2);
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

        // Unauthorized without bearer token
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

        // Authorized summary returns rolled-up counts with PII stripped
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
        assert_eq!(summary["total_events"], 2);
        let dumped = summary.to_string();
        assert!(!dumped.contains("should-never-store"));
        assert!(!dumped.contains("/home/alice"));
    }

    #[tokio::test]
    async fn rejects_invalid_uuid_oversized_batch_and_enforces_rate_limit() {
        let state = Arc::new(AppState::in_memory_for_test(None, 2).unwrap());
        let app = build_router(state);

        // Admin summary returns 503 when HYPRPILOT_ADMIN_TOKEN is unset
        let no_tok = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/v1/admin/summary")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(no_tok.status(), StatusCode::SERVICE_UNAVAILABLE);

        // Bad UUID -> 400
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

        // > 25 events -> 400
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

        // 3rd request from same IP hits rate limit (limit_per_min = 2) -> 429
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

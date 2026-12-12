use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub bind_addr: String,
    pub db_path: PathBuf,
    pub admin_token: Option<String>,
    pub admin_user: String,
    pub admin_pass: String,
    pub rate_limit_per_min: u32,
}

impl ServerConfig {
    pub fn from_env() -> Self {
        let bind_addr = env::var("HYPRPILOT_SERVER_BIND")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "0.0.0.0:8080".to_string());

        let db_path = env::var("HYPRPILOT_DB_PATH")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("./data/telemetry.db"));

        let admin_token = env::var("HYPRPILOT_ADMIN_TOKEN")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let admin_user = env::var("HYPRPILOT_ADMIN_USER")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "noor".to_string());

        let admin_pass = env::var("HYPRPILOT_ADMIN_PASS")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "pilot1234".to_string());

        let rate_limit_per_min = env::var("HYPRPILOT_RATE_LIMIT_PER_MIN")
            .ok()
            .and_then(|v| v.trim().parse::<u32>().ok())
            .filter(|&n| n > 0)
            .unwrap_or(60);

        Self {
            bind_addr,
            db_path,
            admin_token,
            admin_user,
            admin_pass,
            rate_limit_per_min,
        }
    }
}

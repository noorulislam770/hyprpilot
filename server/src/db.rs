use anyhow::{Context, Result, bail};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use chrono::{Duration, Utc};
use ring::{
    digest, pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::Mutex;

use crate::schema::ValidatedBatch;

const PBKDF2_ITERS: u32 = 210_000;
const TOKEN_TTL_MS: i64 = 30 * 24 * 3600 * 1000;

#[derive(Debug, Clone, Serialize)]
pub struct DimCount {
    pub label: String,
    pub count: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DailyPoint {
    pub day: String,
    pub events: u64,
    pub active_installs: u64,
    pub new_installs: u64,
    pub chats: u64,
    pub errors: u64,
    pub bugs: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SummaryReport {
    pub days: u32,
    pub os_filter: String,
    pub total_installs: u64,
    pub active_today: u64,
    pub active_window: u64,
    pub dau: u64,
    pub wau: u64,
    pub mau: u64,
    pub stickiness_pct: f64,
    pub new_installs_window: u64,
    pub returning_installs_window: u64,
    pub total_events: u64,
    pub total_chats: u64,
    pub total_tool_calls: u64,
    pub total_bugs_reported: u64,
    pub total_errors: u64,
    pub error_rate_pct: f64,
    pub update_conversion_pct: f64,
    pub sync_users_total: u64,
    pub sync_records_total: u64,
    pub by_os: Vec<DimCount>,
    pub by_arch: Vec<DimCount>,
    pub by_version: Vec<DimCount>,
    pub by_frontend: Vec<DimCount>,
    pub by_model: Vec<DimCount>,
    pub by_provider: Vec<DimCount>,
    pub by_tool: Vec<DimCount>,
    pub by_feature: Vec<DimCount>,
    pub top_events: Vec<DimCount>,
    pub update_outcomes: Vec<DimCount>,
    pub error_categories: Vec<DimCount>,
    pub bugs_by_os: Vec<DimCount>,
    pub bugs_by_version: Vec<DimCount>,
    pub bugs_by_channel: Vec<DimCount>,
    pub daily: Vec<DailyPoint>,
}

#[derive(Debug, Clone)]
pub struct AuthSessionInfo {
    pub user_id: String,
    pub username: String,
    pub kdf_salt_b64: String,
    pub access_token: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SyncRecordPayload {
    pub record_kind: String,
    pub record_id: String,
    pub lamport_ts: i64,
    pub ciphertext_b64: String,
    pub nonce_b64: String,
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub updated_at_ms: i64,
}

pub struct TelemetryDb {
    conn: Mutex<Connection>,
}

fn rand_bytes<const N: usize>() -> Result<[u8; N]> {
    let mut buf = [0u8; N];
    SystemRandom::new()
        .fill(&mut buf)
        .map_err(|_| anyhow::anyhow!("CSPRNG failed"))?;
    Ok(buf)
}

fn rand_hex(len_bytes: usize) -> Result<String> {
    let mut buf = vec![0u8; len_bytes];
    SystemRandom::new()
        .fill(&mut buf)
        .map_err(|_| anyhow::anyhow!("CSPRNG failed"))?;
    let mut s = String::with_capacity(len_bytes * 2);
    for b in buf {
        use std::fmt::Write as _;
        let _ = write!(&mut s, "{b:02x}");
    }
    Ok(s)
}

pub fn generate_uuid_v4_string() -> Result<String> {
    let mut b = rand_bytes::<16>()?;
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    Ok(format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
    ))
}

fn hash_password(password: &str) -> Result<(String, String)> {
    let salt = rand_bytes::<16>()?;
    let mut hash = [0u8; 32];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(PBKDF2_ITERS).unwrap(),
        &salt,
        password.as_bytes(),
        &mut hash,
    );
    Ok((B64.encode(salt), B64.encode(hash)))
}

fn verify_password(password: &str, salt_b64: &str, hash_b64: &str) -> bool {
    let Ok(salt) = B64.decode(salt_b64.as_bytes()) else {
        return false;
    };
    let Ok(expected) = B64.decode(hash_b64.as_bytes()) else {
        return false;
    };
    pbkdf2::verify(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(PBKDF2_ITERS).unwrap(),
        &salt,
        password.as_bytes(),
        &expected,
    )
    .is_ok()
}

fn sha256_hex(raw: &str) -> String {
    let d = digest::digest(&digest::SHA256, raw.as_bytes());
    let mut out = String::with_capacity(64);
    for b in d.as_ref() {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn sorted_dim_vec(map: BTreeMap<String, u64>, limit: usize) -> Vec<DimCount> {
    let mut items: Vec<DimCount> = map
        .into_iter()
        .map(|(label, count)| DimCount { label, count })
        .collect();
    items.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.label.cmp(&b.label)));
    items.truncate(limit);
    items
}

fn parse_dim_pairs(dim_key: &str) -> Vec<(&str, &str)> {
    dim_key
        .split(',')
        .filter_map(|part| {
            let (k, v) = part.split_once('=')?;
            let k = k.trim();
            let v = v.trim();
            if k.is_empty() || v.is_empty() {
                None
            } else {
                Some((k, v))
            }
        })
        .collect()
}

impl TelemetryDb {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .with_context(|| format!("failed to create {}", parent.display()))?;
            }
        }
        let conn = Connection::open(path)
            .with_context(|| format!("failed to open telemetry db at {}", path.display()))?;
        Self::init_conn(conn)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::init_conn(conn)
    }

    fn init_conn(conn: Connection) -> Result<Self> {
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA busy_timeout = 5000;

            CREATE TABLE IF NOT EXISTS installations (
                install_id TEXT PRIMARY KEY,
                first_seen_day TEXT NOT NULL,
                last_seen_day TEXT NOT NULL,
                os TEXT NOT NULL,
                arch TEXT NOT NULL,
                app_version TEXT NOT NULL,
                frontend TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS daily_rollups (
                day TEXT NOT NULL,
                os TEXT NOT NULL,
                app_version TEXT NOT NULL,
                event TEXT NOT NULL,
                dim_key TEXT NOT NULL DEFAULT '',
                count INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (day, os, app_version, event, dim_key)
            );

            CREATE TABLE IF NOT EXISTS admin_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS users (
                user_id TEXT PRIMARY KEY,
                username TEXT NOT NULL UNIQUE,
                pw_salt_b64 TEXT NOT NULL,
                pw_hash_b64 TEXT NOT NULL,
                kdf_salt_b64 TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS user_tokens (
                token_sha256 TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                device_name TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL,
                expires_at_ms INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS sync_records (
                user_id TEXT NOT NULL,
                record_kind TEXT NOT NULL,
                record_id TEXT NOT NULL,
                lamport_ts INTEGER NOT NULL,
                ciphertext_b64 TEXT NOT NULL,
                nonce_b64 TEXT NOT NULL,
                deleted INTEGER NOT NULL DEFAULT 0,
                updated_at_ms INTEGER NOT NULL,
                PRIMARY KEY (user_id, record_kind, record_id)
            );

            CREATE INDEX IF NOT EXISTS idx_installs_last_seen ON installations(last_seen_day);
            CREATE INDEX IF NOT EXISTS idx_rollups_day ON daily_rollups(day);
            CREATE INDEX IF NOT EXISTS idx_sync_cursor ON sync_records(user_id, lamport_ts);
            ",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn verify_admin_password(&self, candidate: &str, env_fallback: &str) -> bool {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let stored: Option<String> = conn
            .query_row(
                "SELECT value FROM admin_settings WHERE key = 'admin_pw_pbkdf2'",
                [],
                |r| r.get(0),
            )
            .optional()
            .unwrap_or(None);
        if let Some(combined) = stored {
            if let Some((salt, hash)) = combined.split_once(':') {
                return verify_password(candidate, salt, hash);
            }
            return false;
        }
        candidate.as_bytes().len() == env_fallback.as_bytes().len()
            && candidate
                .as_bytes()
                .iter()
                .zip(env_fallback.as_bytes())
                .fold(0u8, |acc, (&a, &b)| acc | (a ^ b))
                == 0
    }

    pub fn set_admin_password_override(&self, new_pass: &str) -> Result<()> {
        if new_pass.len() < 8 {
            bail!("New password must be at least 8 characters");
        }
        let (salt, hash) = hash_password(new_pass)?;
        let val = format!("{salt}:{hash}");
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute(
            "INSERT INTO admin_settings (key, value) VALUES ('admin_pw_pbkdf2', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![val],
        )?;
        Ok(())
    }

    pub fn reset_telemetry(&self) -> Result<()> {
        let mut conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        tx.execute("DELETE FROM daily_rollups", [])?;
        tx.execute("DELETE FROM installations", [])?;
        tx.commit()?;
        Ok(())
    }

    pub fn register_user(&self, username: &str, password: &str, device_name: &str) -> Result<AuthSessionInfo> {
        let clean_user = username.trim().to_ascii_lowercase();
        if clean_user.len() < 3
            || clean_user.len() > 32
            || !clean_user
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            bail!("Username must be 3-32 characters (letters, digits, '.', '_', '-')");
        }
        if password.len() < 8 {
            bail!("Password must be at least 8 characters");
        }
        let user_id = generate_uuid_v4_string()?;
        let (pw_salt_b64, pw_hash_b64) = hash_password(password)?;
        let kdf_salt_b64 = B64.encode(rand_bytes::<16>()?);
        let now_ms = Utc::now().timestamp_millis();

        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let exists: i64 = conn.query_row(
            "SELECT COUNT(*) FROM users WHERE username = ?1",
            params![clean_user],
            |r| r.get(0),
        )?;
        if exists > 0 {
            bail!("Username is already registered");
        }
        conn.execute(
            "INSERT INTO users (user_id, username, pw_salt_b64, pw_hash_b64, kdf_salt_b64, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![user_id, clean_user, pw_salt_b64, pw_hash_b64, kdf_salt_b64, now_ms],
        )?;
        drop(conn);
        self.issue_user_token(&user_id, &clean_user, &kdf_salt_b64, device_name)
    }

    pub fn login_user(&self, username: &str, password: &str, device_name: &str) -> Result<Option<AuthSessionInfo>> {
        let clean_user = username.trim().to_ascii_lowercase();
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let row: Option<(String, String, String, String)> = conn
            .query_row(
                "SELECT user_id, pw_salt_b64, pw_hash_b64, kdf_salt_b64 FROM users WHERE username = ?1",
                params![clean_user],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        drop(conn);

        let Some((user_id, pw_salt, pw_hash, kdf_salt)) = row else {
            return Ok(None);
        };
        if !verify_password(password, &pw_salt, &pw_hash) {
            return Ok(None);
        }
        let info = self.issue_user_token(&user_id, &clean_user, &kdf_salt, device_name)?;
        Ok(Some(info))
    }

    fn issue_user_token(
        &self,
        user_id: &str,
        username: &str,
        kdf_salt_b64: &str,
        device_name: &str,
    ) -> Result<AuthSessionInfo> {
        let token = format!("hps_{}", rand_hex(24)?);
        let tok_hash = sha256_hex(&token);
        let now_ms = Utc::now().timestamp_millis();
        let exp_ms = now_ms + TOKEN_TTL_MS;
        let clean_dev: String = device_name
            .trim()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-' | '.'))
            .take(40)
            .collect();
        let dev = if clean_dev.is_empty() { "desktop" } else { clean_dev.as_str() };

        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute("DELETE FROM user_tokens WHERE expires_at_ms <= ?1", params![now_ms])?;
        conn.execute(
            "INSERT INTO user_tokens (token_sha256, user_id, device_name, created_at_ms, expires_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![tok_hash, user_id, dev, now_ms, exp_ms],
        )?;
        Ok(AuthSessionInfo {
            user_id: user_id.to_string(),
            username: username.to_string(),
            kdf_salt_b64: kdf_salt_b64.to_string(),
            access_token: token,
        })
    }

    /// Returns `(user_id, username, kdf_salt_b64)` when bearer token is valid.
    pub fn authenticate_sync_token(&self, token: &str) -> Option<(String, String, String)> {
        let tok_hash = sha256_hex(token.trim());
        let now_ms = Utc::now().timestamp_millis();
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        conn.query_row(
            "SELECT u.user_id, u.username, u.kdf_salt_b64
             FROM user_tokens t
             JOIN users u ON u.user_id = t.user_id
             WHERE t.token_sha256 = ?1 AND t.expires_at_ms > ?2",
            params![tok_hash, now_ms],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .unwrap_or(None)
    }

    pub fn revoke_sync_token(&self, token: &str) -> Result<()> {
        let tok_hash = sha256_hex(token.trim());
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        conn.execute("DELETE FROM user_tokens WHERE token_sha256 = ?1", params![tok_hash])?;
        Ok(())
    }

    pub fn count_user_sync_records(&self, user_id: &str) -> u64 {
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        conn.query_row(
            "SELECT COUNT(*) FROM sync_records WHERE user_id = ?1 AND deleted = 0",
            params![user_id],
            |r| Ok(r.get::<_, i64>(0)?.max(0) as u64),
        )
        .unwrap_or(0)
    }

    pub fn push_sync_records(&self, user_id: &str, items: &[SyncRecordPayload]) -> Result<(usize, i64)> {
        if items.len() > 50 {
            bail!("maximum 50 sync records per push batch");
        }
        let mut conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;
        let mut max_ts: i64 = tx.query_row(
            "SELECT COALESCE(MAX(lamport_ts), 0) FROM sync_records WHERE user_id = ?1",
            params![user_id],
            |r| r.get(0),
        )?;

        let now_ms = Utc::now().timestamp_millis();
        let mut accepted = 0usize;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO sync_records (
                    user_id, record_kind, record_id, lamport_ts, ciphertext_b64, nonce_b64, deleted, updated_at_ms
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(user_id, record_kind, record_id) DO UPDATE SET
                    lamport_ts = excluded.lamport_ts,
                    ciphertext_b64 = excluded.ciphertext_b64,
                    nonce_b64 = excluded.nonce_b64,
                    deleted = excluded.deleted,
                    updated_at_ms = excluded.updated_at_ms",
            )?;
            for item in items {
                let kind = item.record_kind.trim();
                if kind != "conversation" && kind != "settings" {
                    bail!("invalid record_kind '{kind}'");
                }
                let rec_id = item.record_id.trim();
                if rec_id.is_empty() || rec_id.len() > 96 {
                    bail!("invalid record_id");
                }
                if !item.deleted && (item.ciphertext_b64.is_empty() || item.nonce_b64.is_empty()) {
                    bail!("ciphertext_b64 and nonce_b64 required for non-deleted records");
                }
                max_ts = (max_ts + 1).max(item.lamport_ts);
                let upd = if item.updated_at_ms > 0 { item.updated_at_ms } else { now_ms };
                stmt.execute(params![
                    user_id,
                    kind,
                    rec_id,
                    max_ts,
                    item.ciphertext_b64,
                    item.nonce_b64,
                    if item.deleted { 1 } else { 0 },
                    upd
                ])?;
                accepted += 1;
            }
        }
        tx.commit()?;
        Ok((accepted, max_ts))
    }

    pub fn pull_sync_records(
        &self,
        user_id: &str,
        since_ts: i64,
        limit: usize,
    ) -> Result<(i64, Vec<SyncRecordPayload>, bool)> {
        let cap = limit.clamp(1, 200) as i64;
        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let mut stmt = conn.prepare(
            "SELECT record_kind, record_id, lamport_ts, ciphertext_b64, nonce_b64, deleted, updated_at_ms
             FROM sync_records
             WHERE user_id = ?1 AND lamport_ts > ?2
             ORDER BY lamport_ts ASC
             LIMIT ?3",
        )?;
        let mut rows = stmt.query(params![user_id, since_ts, cap + 1])?;
        let mut out = Vec::new();
        while let Some(r) = rows.next()? {
            out.push(SyncRecordPayload {
                record_kind: r.get(0)?,
                record_id: r.get(1)?,
                lamport_ts: r.get(2)?,
                ciphertext_b64: r.get(3)?,
                nonce_b64: r.get(4)?,
                deleted: r.get::<_, i64>(5)? != 0,
                updated_at_ms: r.get(6)?,
            });
        }
        let has_more = out.len() as i64 > cap;
        if has_more {
            out.truncate(cap as usize);
        }
        let server_ts = out.last().map(|r| r.lamport_ts).unwrap_or(since_ts);
        Ok((server_ts, out, has_more))
    }

    pub fn ingest_batch(&self, batch: &ValidatedBatch) -> Result<usize> {
        let mut conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());
        let tx = conn.transaction()?;

        tx.execute(
            "INSERT INTO installations (
                install_id, first_seen_day, last_seen_day, os, arch, app_version, frontend
             ) VALUES (?1, ?2, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(install_id) DO UPDATE SET
                last_seen_day = MAX(installations.last_seen_day, excluded.last_seen_day),
                os = excluded.os,
                arch = excluded.arch,
                app_version = excluded.app_version,
                frontend = excluded.frontend",
            params![
                batch.install_id,
                batch.seen_day,
                batch.os,
                batch.arch,
                batch.app_version,
                batch.frontend
            ],
        )?;

        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO daily_rollups (day, os, app_version, event, dim_key, count)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1)
                 ON CONFLICT(day, os, app_version, event, dim_key)
                 DO UPDATE SET count = daily_rollups.count + 1",
            )?;
            for ev in &batch.events {
                stmt.execute(params![
                    ev.day,
                    batch.os,
                    batch.app_version,
                    ev.event,
                    ev.dim_key
                ])?;
            }
        }

        tx.commit()?;
        Ok(batch.events.len())
    }

    pub fn query_summary(&self, days: u32, os_filter: Option<&str>) -> Result<SummaryReport> {
        let days = days.clamp(1, 365);
        let os_norm = match os_filter.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            Some("linux") => "linux",
            Some("windows") => "windows",
            Some("macos") => "macos",
            Some("other") => "other",
            _ => "all",
        };
        let now = Utc::now();
        let today = now.format("%Y-%m-%d").to_string();
        let cutoff = (now - Duration::days(i64::from(days.saturating_sub(1))))
            .format("%Y-%m-%d")
            .to_string();
        let wau_cutoff = (now - Duration::days(6)).format("%Y-%m-%d").to_string();
        let mau_cutoff = (now - Duration::days(29)).format("%Y-%m-%d").to_string();

        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());

        let count_installs = |sql: &str, p1: &str| -> u64 {
            conn.query_row(sql, params![p1, os_norm], |r| {
                Ok(r.get::<_, i64>(0)?.max(0) as u64)
            })
            .unwrap_or(0)
        };

        let total_installs = conn
            .query_row(
                "SELECT COUNT(*) FROM installations WHERE (?1 = 'all' OR os = ?1)",
                params![os_norm],
                |r| Ok(r.get::<_, i64>(0)?.max(0) as u64),
            )
            .unwrap_or(0);
        let active_today = count_installs(
            "SELECT COUNT(*) FROM installations WHERE last_seen_day = ?1 AND (?2 = 'all' OR os = ?2)",
            &today,
        );
        let active_window = count_installs(
            "SELECT COUNT(*) FROM installations WHERE last_seen_day >= ?1 AND (?2 = 'all' OR os = ?2)",
            &cutoff,
        );
        let wau = count_installs(
            "SELECT COUNT(*) FROM installations WHERE last_seen_day >= ?1 AND (?2 = 'all' OR os = ?2)",
            &wau_cutoff,
        );
        let mau = count_installs(
            "SELECT COUNT(*) FROM installations WHERE last_seen_day >= ?1 AND (?2 = 'all' OR os = ?2)",
            &mau_cutoff,
        );
        let new_installs_window = count_installs(
            "SELECT COUNT(*) FROM installations WHERE first_seen_day >= ?1 AND (?2 = 'all' OR os = ?2)",
            &cutoff,
        );
        let returning_installs_window = active_window.saturating_sub(new_installs_window);
        let stickiness_pct = if mau > 0 {
            ((active_today as f64 / mau as f64) * 1000.0).round() / 10.0
        } else {
            0.0
        };
        let sync_users_total: u64 = conn
            .query_row("SELECT COUNT(*) FROM users", [], |r| {
                Ok(r.get::<_, i64>(0)?.max(0) as u64)
            })
            .unwrap_or(0);
        let sync_records_total: u64 = conn
            .query_row("SELECT COUNT(*) FROM sync_records WHERE deleted = 0", [], |r| {
                Ok(r.get::<_, i64>(0)?.max(0) as u64)
            })
            .unwrap_or(0);

        let query_dim = |sql: &str, p1: &str| -> Result<Vec<DimCount>> {
            let mut stmt = conn.prepare(sql)?;
            let rows = stmt
                .query_map(params![p1, os_norm], |r| {
                    Ok(DimCount {
                        label: r.get(0)?,
                        count: r.get::<_, i64>(1)?.max(0) as u64,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        };

        let by_os = query_dim(
            "SELECT os, COUNT(*) AS c FROM installations
             WHERE last_seen_day >= ?1 AND (?2 = 'all' OR os = ?2)
             GROUP BY os ORDER BY c DESC LIMIT 10",
            &cutoff,
        )?;
        let by_arch = query_dim(
            "SELECT arch, COUNT(*) AS c FROM installations
             WHERE last_seen_day >= ?1 AND (?2 = 'all' OR os = ?2)
             GROUP BY arch ORDER BY c DESC LIMIT 10",
            &cutoff,
        )?;
        let by_version = query_dim(
            "SELECT app_version, COUNT(*) AS c FROM installations
             WHERE last_seen_day >= ?1 AND (?2 = 'all' OR os = ?2)
             GROUP BY app_version ORDER BY c DESC LIMIT 14",
            &cutoff,
        )?;
        let by_frontend = query_dim(
            "SELECT frontend, COUNT(*) AS c FROM installations
             WHERE last_seen_day >= ?1 AND (?2 = 'all' OR os = ?2)
             GROUP BY frontend ORDER BY c DESC LIMIT 10",
            &cutoff,
        )?;
        let top_events = query_dim(
            "SELECT CASE WHEN dim_key = '' THEN event ELSE event || ' · ' || dim_key END AS lbl, SUM(count) AS c
             FROM daily_rollups WHERE day >= ?1 AND (?2 = 'all' OR os = ?2)
             GROUP BY event, dim_key ORDER BY c DESC LIMIT 20",
            &cutoff,
        )?;

        let mut total_events: u64 = 0;
        let mut total_chats: u64 = 0;
        let mut total_tool_calls: u64 = 0;
        let mut total_bugs_reported: u64 = 0;
        let mut total_errors: u64 = 0;
        let mut update_installed: u64 = 0;
        let mut update_total: u64 = 0;

        let mut model_map: BTreeMap<String, u64> = BTreeMap::new();
        let mut provider_map: BTreeMap<String, u64> = BTreeMap::new();
        let mut tool_map: BTreeMap<String, u64> = BTreeMap::new();
        let mut feature_map: BTreeMap<String, u64> = BTreeMap::new();
        let mut update_map: BTreeMap<String, u64> = BTreeMap::new();
        let mut error_map: BTreeMap<String, u64> = BTreeMap::new();
        let mut bug_os_map: BTreeMap<String, u64> = BTreeMap::new();
        let mut bug_ver_map: BTreeMap<String, u64> = BTreeMap::new();
        let mut bug_chan_map: BTreeMap<String, u64> = BTreeMap::new();
        let mut daily_ev_map: BTreeMap<String, (u64, u64, u64, u64)> = BTreeMap::new();

        {
            let mut stmt = conn.prepare(
                "SELECT day, os, app_version, event, dim_key, count
                 FROM daily_rollups
                 WHERE day >= ?1 AND (?2 = 'all' OR os = ?2)",
            )?;
            let mut rows = stmt.query(params![cutoff, os_norm])?;
            while let Some(r) = rows.next()? {
                let day: String = r.get(0)?;
                let os: String = r.get(1)?;
                let app_version: String = r.get(2)?;
                let event: String = r.get(3)?;
                let dim_key: String = r.get(4)?;
                let cnt: u64 = r.get::<_, i64>(5)?.max(0) as u64;

                total_events += cnt;
                let d_entry = daily_ev_map.entry(day).or_insert((0, 0, 0, 0));
                d_entry.0 += cnt;
                let pairs = parse_dim_pairs(&dim_key);

                match event.as_str() {
                    "chat_sent" => {
                        total_chats += cnt;
                        d_entry.1 += cnt;
                        for &(k, v) in &pairs {
                            match k {
                                "model" => *model_map.entry(v.to_string()).or_insert(0) += cnt,
                                "provider_kind" => *provider_map.entry(v.to_string()).or_insert(0) += cnt,
                                "web_search" if v == "true" => {
                                    *feature_map.entry("Web Search".into()).or_insert(0) += cnt
                                }
                                "agent_mode" if v == "true" => {
                                    *feature_map.entry("Agent Mode".into()).or_insert(0) += cnt
                                }
                                _ => {}
                            }
                        }
                    }
                    "session_start" => {
                        for &(k, v) in &pairs {
                            if k == "model" && !model_map.contains_key(v) {
                                model_map.entry(v.to_string()).or_insert(0);
                            } else if k == "provider_kind" && !provider_map.contains_key(v) {
                                provider_map.entry(v.to_string()).or_insert(0);
                            }
                        }
                    }
                    "tool_executed" => {
                        total_tool_calls += cnt;
                        for &(k, v) in &pairs {
                            if k == "tool" {
                                *tool_map.entry(v.to_string()).or_insert(0) += cnt;
                            }
                        }
                    }
                    "feature_used" => {
                        for &(k, v) in &pairs {
                            if k == "feature" {
                                *feature_map.entry(v.to_string()).or_insert(0) += cnt;
                            }
                        }
                    }
                    "update_outcome" => {
                        update_total += cnt;
                        let lbl = if dim_key.is_empty() {
                            "unknown".to_string()
                        } else {
                            dim_key.clone()
                        };
                        *update_map.entry(lbl).or_insert(0) += cnt;
                        if pairs.iter().any(|&(k, v)| k == "status" && v == "installed") {
                            update_installed += cnt;
                        }
                    }
                    "api_error_category" | "app_error" => {
                        total_errors += cnt;
                        d_entry.2 += cnt;
                        let mut cat = None;
                        for &(k, v) in &pairs {
                            if k == "category" {
                                cat = Some(v.to_string());
                                break;
                            }
                        }
                        let lbl = cat.unwrap_or_else(|| {
                            if dim_key.is_empty() {
                                event.clone()
                            } else {
                                dim_key.clone()
                            }
                        });
                        *error_map.entry(lbl).or_insert(0) += cnt;
                    }
                    "bug_reported" => {
                        total_bugs_reported += cnt;
                        d_entry.3 += cnt;
                        *bug_os_map.entry(os).or_insert(0) += cnt;
                        *bug_ver_map.entry(app_version).or_insert(0) += cnt;
                        let chan = pairs
                            .iter()
                            .find(|&&(k, _)| k == "channel")
                            .map(|&(_, v)| v.to_string())
                            .unwrap_or_else(|| "direct".to_string());
                        *bug_chan_map.entry(chan).or_insert(0) += cnt;
                    }
                    _ => {}
                }
            }
        }

        if model_map.values().any(|&v| v > 0) {
            model_map.retain(|_, v| *v > 0);
        }
        if provider_map.values().any(|&v| v > 0) {
            provider_map.retain(|_, v| *v > 0);
        }

        let error_rate_pct = if total_chats > 0 {
            ((total_errors as f64 / total_chats as f64) * 1000.0).round() / 10.0
        } else {
            0.0
        };
        let update_conversion_pct = if update_total > 0 {
            ((update_installed as f64 / update_total as f64) * 1000.0).round() / 10.0
        } else {
            0.0
        };

        let mut active_by_day: BTreeMap<String, u64> = BTreeMap::new();
        {
            let mut stmt = conn.prepare(
                "SELECT last_seen_day, COUNT(*) FROM installations
                 WHERE last_seen_day >= ?1 AND (?2 = 'all' OR os = ?2)
                 GROUP BY last_seen_day",
            )?;
            let mut rows = stmt.query(params![cutoff, os_norm])?;
            while let Some(r) = rows.next()? {
                active_by_day.insert(r.get(0)?, r.get::<_, i64>(1)?.max(0) as u64);
            }
        }
        let mut new_by_day: BTreeMap<String, u64> = BTreeMap::new();
        {
            let mut stmt = conn.prepare(
                "SELECT first_seen_day, COUNT(*) FROM installations
                 WHERE first_seen_day >= ?1 AND (?2 = 'all' OR os = ?2)
                 GROUP BY first_seen_day",
            )?;
            let mut rows = stmt.query(params![cutoff, os_norm])?;
            while let Some(r) = rows.next()? {
                new_by_day.insert(r.get(0)?, r.get::<_, i64>(1)?.max(0) as u64);
            }
        }

        let mut all_days: std::collections::BTreeSet<String> = daily_ev_map.keys().cloned().collect();
        all_days.extend(active_by_day.keys().cloned());
        all_days.extend(new_by_day.keys().cloned());
        let daily: Vec<DailyPoint> = all_days
            .into_iter()
            .map(|day| {
                let (events, chats, errors, bugs) = daily_ev_map.get(&day).copied().unwrap_or((0, 0, 0, 0));
                DailyPoint {
                    active_installs: active_by_day.get(&day).copied().unwrap_or(0),
                    new_installs: new_by_day.get(&day).copied().unwrap_or(0),
                    events,
                    chats,
                    errors,
                    bugs,
                    day,
                }
            })
            .collect();

        Ok(SummaryReport {
            days,
            os_filter: os_norm.to_string(),
            total_installs,
            active_today,
            active_window,
            dau: active_today,
            wau,
            mau,
            stickiness_pct,
            new_installs_window,
            returning_installs_window,
            total_events,
            total_chats,
            total_tool_calls,
            total_bugs_reported,
            total_errors,
            error_rate_pct,
            update_conversion_pct,
            sync_users_total,
            sync_records_total,
            by_os,
            by_arch,
            by_version,
            by_frontend,
            by_model: sorted_dim_vec(model_map, 16),
            by_provider: sorted_dim_vec(provider_map, 12),
            by_tool: sorted_dim_vec(tool_map, 14),
            by_feature: sorted_dim_vec(feature_map, 12),
            top_events,
            update_outcomes: sorted_dim_vec(update_map, 12),
            error_categories: sorted_dim_vec(error_map, 12),
            bugs_by_os: sorted_dim_vec(bug_os_map, 10),
            bugs_by_version: sorted_dim_vec(bug_ver_map, 12),
            bugs_by_channel: sorted_dim_vec(bug_chan_map, 10),
            daily,
        })
    }
}

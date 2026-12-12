use anyhow::{Context, Result};
use chrono::{Duration, Utc};
use rusqlite::{Connection, params};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Mutex;

use crate::schema::ValidatedBatch;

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

pub struct TelemetryDb {
    conn: Mutex<Connection>,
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

            CREATE INDEX IF NOT EXISTS idx_installs_last_seen ON installations(last_seen_day);
            CREATE INDEX IF NOT EXISTS idx_rollups_day ON daily_rollups(day);
            ",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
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

        // Scan daily_rollups rows in window once for exact KV & daily analytics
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
                                "provider_kind" => {
                                    *provider_map.entry(v.to_string()).or_insert(0) += cnt
                                }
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

        // Remove zero-count placeholder entries if real chats exist, otherwise keep them cleanly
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

        // Per-day active & new installs lookup across window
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

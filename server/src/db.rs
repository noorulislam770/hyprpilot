use anyhow::{Context, Result};
use chrono::{Duration, Utc};
use rusqlite::{Connection, params};
use serde::Serialize;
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
}

#[derive(Debug, Clone, Serialize)]
pub struct SummaryReport {
    pub days: u32,
    pub total_installs: u64,
    pub active_today: u64,
    pub active_window: u64,
    pub total_events: u64,
    pub by_os: Vec<DimCount>,
    pub by_version: Vec<DimCount>,
    pub by_frontend: Vec<DimCount>,
    pub top_events: Vec<DimCount>,
    pub update_outcomes: Vec<DimCount>,
    pub error_categories: Vec<DimCount>,
    pub daily: Vec<DailyPoint>,
}

pub struct TelemetryDb {
    conn: Mutex<Connection>,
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

    pub fn query_summary(&self, days: u32) -> Result<SummaryReport> {
        let days = days.clamp(1, 365);
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let cutoff = (Utc::now() - Duration::days(i64::from(days.saturating_sub(1))))
            .format("%Y-%m-%d")
            .to_string();

        let conn = self.conn.lock().unwrap_or_else(|e| e.into_inner());

        let total_installs: u64 = conn
            .query_row("SELECT COUNT(*) FROM installations", [], |r| {
                Ok(r.get::<_, i64>(0)?.max(0) as u64)
            })
            .unwrap_or(0);
        let active_today: u64 = conn
            .query_row(
                "SELECT COUNT(*) FROM installations WHERE last_seen_day = ?1",
                params![today],
                |r| Ok(r.get::<_, i64>(0)?.max(0) as u64),
            )
            .unwrap_or(0);
        let active_window: u64 = conn
            .query_row(
                "SELECT COUNT(*) FROM installations WHERE last_seen_day >= ?1",
                params![cutoff],
                |r| Ok(r.get::<_, i64>(0)?.max(0) as u64),
            )
            .unwrap_or(0);
        let total_events: u64 = conn
            .query_row(
                "SELECT COALESCE(SUM(count), 0) FROM daily_rollups WHERE day >= ?1",
                params![cutoff],
                |r| Ok(r.get::<_, i64>(0)?.max(0) as u64),
            )
            .unwrap_or(0);

        let query_dim = |sql: &str, p: &str| -> Result<Vec<DimCount>> {
            let mut stmt = conn.prepare(sql)?;
            let rows = stmt
                .query_map(params![p], |r| {
                    Ok(DimCount {
                        label: r.get(0)?,
                        count: r.get::<_, i64>(1)?.max(0) as u64,
                    })
                })?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Ok(rows)
        };

        let by_os = query_dim(
            "SELECT os, COUNT(*) AS c FROM installations WHERE last_seen_day >= ?1 GROUP BY os ORDER BY c DESC LIMIT 10",
            &cutoff,
        )?;
        let by_version = query_dim(
            "SELECT app_version, COUNT(*) AS c FROM installations WHERE last_seen_day >= ?1 GROUP BY app_version ORDER BY c DESC LIMIT 12",
            &cutoff,
        )?;
        let by_frontend = query_dim(
            "SELECT frontend, COUNT(*) AS c FROM installations WHERE last_seen_day >= ?1 GROUP BY frontend ORDER BY c DESC LIMIT 10",
            &cutoff,
        )?;
        let top_events = query_dim(
            "SELECT CASE WHEN dim_key = '' THEN event ELSE event || ' · ' || dim_key END AS lbl, SUM(count) AS c
             FROM daily_rollups WHERE day >= ?1
             GROUP BY event, dim_key ORDER BY c DESC LIMIT 15",
            &cutoff,
        )?;
        let update_outcomes = query_dim(
            "SELECT CASE WHEN dim_key = '' THEN 'unknown' ELSE dim_key END AS lbl, SUM(count) AS c
             FROM daily_rollups WHERE day >= ?1 AND event = 'update_outcome'
             GROUP BY dim_key ORDER BY c DESC LIMIT 12",
            &cutoff,
        )?;
        let error_categories = query_dim(
            "SELECT CASE WHEN dim_key = '' THEN event ELSE dim_key END AS lbl, SUM(count) AS c
             FROM daily_rollups WHERE day >= ?1 AND event IN ('api_error_category', 'app_error')
             GROUP BY event, dim_key ORDER BY c DESC LIMIT 12",
            &cutoff,
        )?;

        let mut daily_stmt = conn.prepare(
            "SELECT d.day, COALESCE(SUM(d.count), 0) AS ev_cnt,
                    (SELECT COUNT(*) FROM installations i WHERE i.last_seen_day = d.day) AS act_cnt
             FROM daily_rollups d
             WHERE d.day >= ?1
             GROUP BY d.day
             ORDER BY d.day ASC",
        )?;
        let daily = daily_stmt
            .query_map(params![cutoff], |r| {
                Ok(DailyPoint {
                    day: r.get(0)?,
                    events: r.get::<_, i64>(1)?.max(0) as u64,
                    active_installs: r.get::<_, i64>(2)?.max(0) as u64,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(SummaryReport {
            days,
            total_installs,
            active_today,
            active_window,
            total_events,
            by_os,
            by_version,
            by_frontend,
            top_events,
            update_outcomes,
            error_categories,
            daily,
        })
    }
}

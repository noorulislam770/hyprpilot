//! In-app bug reporting, sanitized diagnostics capture, GitHub Issue submission,
//! and local bug status tracking (`Fixed` / `Rejected` notifications).

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use crate::APP_VERSION;
use crate::daemon::BUILD_ID;
use crate::platform::desktop::desktop_label;
use crate::platform::ipc::LocalStream;
use crate::storage::config::{AppConfig, config_path, daemon_socket_path, data_dir};
use crate::updater::GITHUB_REPO;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticsSnapshot {
    pub app_version: String,
    pub build_id: String,
    pub os: String,
    pub arch: String,
    pub desktop: String,
    pub frontend: String,
    pub active_provider_kind: String,
    pub active_model: String,
    pub daemon_reachable: bool,
    pub config_exists: bool,
    pub history_db_bytes: u64,
    pub recent_status: String,
}

impl DiagnosticsSnapshot {
    /// Captures a sanitized runtime snapshot. Never includes API keys, tokens, or chat contents.
    pub fn capture(frontend: &str, recent_status: &str) -> Self {
        let cfg = AppConfig::load_or_recover();
        let active_provider_kind = cfg
            .active_provider()
            .map(|p| format!("{:?}", p.kind))
            .unwrap_or_else(|| "None".to_string());
        let active_model = cfg
            .active_provider()
            .map(|p| p.model.clone())
            .unwrap_or_else(|| "-".to_string());
        let daemon_reachable = LocalStream::connect(&daemon_socket_path()).is_ok();
        let config_exists = config_path().is_file();
        let history_db_bytes = fs::metadata(data_dir().join("history.db"))
            .map(|m| m.len())
            .unwrap_or(0);

        Self {
            app_version: APP_VERSION.to_string(),
            build_id: BUILD_ID.to_string(),
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            desktop: desktop_label().to_string(),
            frontend: frontend.to_string(),
            active_provider_kind,
            active_model,
            daemon_reachable,
            config_exists,
            history_db_bytes,
            recent_status: recent_status.trim().chars().take(240).collect(),
        }
    }

    /// Formats a structured GitHub Issue markdown body for automated & human triage.
    pub fn format_issue_body(&self, description: &str, steps: &str) -> String {
        let desc = if description.trim().is_empty() {
            "_No description provided._"
        } else {
            description.trim()
        };
        let repro = if steps.trim().is_empty() {
            "_Not provided._"
        } else {
            steps.trim()
        };
        let status_line = if self.recent_status.is_empty() {
            "-".to_string()
        } else {
            format!("`{}`", self.recent_status.replace('`', "'"))
        };
        format!(
            "## Bug Description\n\n{desc}\n\n\
             ## Steps to Reproduce\n\n{repro}\n\n\
             ## Automatic Diagnostics (Sanitized)\n\n\
             | Field | Value |\n\
             | --- | --- |\n\
             | **HyprPilot Version** | `v{}` (build `{}`) |\n\
             | **Frontend** | `{}` |\n\
             | **OS / Arch** | `{}` / `{}` |\n\
             | **Desktop** | `{}` |\n\
             | **Provider Kind** | `{}` |\n\
             | **Active Model** | `{}` |\n\
             | **Daemon Reachable** | `{}` |\n\
             | **Config Present** | `{}` |\n\
             | **History DB Size** | `{} bytes` |\n\
             | **Recent UI Status** | {} |\n\n\
             <!-- hyprpilot-auto-report v1 -->",
            self.app_version,
            self.build_id,
            self.frontend,
            self.os,
            self.arch,
            self.desktop,
            self.active_provider_kind,
            self.active_model,
            self.daemon_reachable,
            self.config_exists,
            self.history_db_bytes,
            status_line,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BugStatus {
    Open,
    InProgress,
    Fixed,
    Rejected,
    Closed,
}

impl BugStatus {
    pub fn label(self) -> &'static str {
        match self {
            BugStatus::Open => "Open",
            BugStatus::InProgress => "In Progress",
            BugStatus::Fixed => "Fixed",
            BugStatus::Rejected => "Rejected",
            BugStatus::Closed => "Closed",
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, BugStatus::Fixed | BugStatus::Rejected | BugStatus::Closed)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackedBug {
    pub issue_number: u64,
    pub title: String,
    pub html_url: String,
    pub reported_at: String,
    pub last_status: BugStatus,
    #[serde(default)]
    pub notified_terminal: bool,
}

#[derive(Debug, Clone)]
pub struct BugStatusUpdate {
    pub issue_number: u64,
    pub title: String,
    pub html_url: String,
    pub new_status: BugStatus,
}

#[derive(Debug, Clone)]
pub enum BugSubmitOutcome {
    CreatedOnGitHub {
        issue_number: u64,
        html_url: String,
    },
    OpenedPrefilledBrowser {
        prefilled_url: String,
    },
}

pub fn tracked_bugs_path() -> PathBuf {
    data_dir().join("reported_bugs.json")
}

pub fn load_tracked_bugs() -> Vec<TrackedBug> {
    let path = tracked_bugs_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_tracked_bugs(bugs: &[TrackedBug]) -> Result<()> {
    let path = tracked_bugs_path();
    let json = serde_json::to_string_pretty(bugs)?;
    crate::platform::fs::write_private_file(&path, json.as_bytes())
}

pub fn record_reported_bug(issue_number: u64, title: &str, html_url: &str) -> Result<()> {
    let mut bugs = load_tracked_bugs();
    if let Some(existing) = bugs.iter_mut().find(|b| b.issue_number == issue_number) {
        existing.title = title.to_string();
        existing.html_url = html_url.to_string();
    } else {
        bugs.push(TrackedBug {
            issue_number,
            title: title.to_string(),
            html_url: html_url.to_string(),
            reported_at: chrono::Utc::now().to_rfc3339(),
            last_status: BugStatus::Open,
            notified_terminal: false,
        });
    }
    save_tracked_bugs(&bugs)
}

/// Builds a pre-filled GitHub New Issue URL when neither a token nor `gh` CLI is configured.
pub fn build_prefilled_issue_url(title: &str, body: &str) -> String {
    let mut url = reqwest::Url::parse(&format!("https://github.com/{GITHUB_REPO}/issues/new"))
        .expect("static GitHub URL is valid");
    url.query_pairs_mut()
        .append_pair("labels", "bug")
        .append_pair("title", title.trim())
        .append_pair("body", body);
    url.into()
}

#[derive(Debug, Deserialize)]
struct CreatedIssueResp {
    number: u64,
    html_url: String,
}

#[derive(Debug, Deserialize)]
struct IssueStatusResp {
    #[serde(default)]
    title: String,
    state: String,
    #[serde(default)]
    state_reason: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    labels: Vec<IssueLabel>,
}

#[derive(Debug, Deserialize)]
struct IssueLabel {
    name: String,
}

/// Classifies a GitHub issue's state + labels into a [`BugStatus`].
pub fn classify_issue_status(
    state: &str,
    state_reason: Option<&str>,
    labels: &[&str],
) -> BugStatus {
    let has_label = |needle: &str| labels.iter().any(|l| l.eq_ignore_ascii_case(needle));
    if state.eq_ignore_ascii_case("closed") {
        if has_label("fixed") || has_label("resolved") || state_reason == Some("completed") {
            if has_label("invalid")
                || has_label("rejected")
                || has_label("wontfix")
                || has_label("duplicate")
            {
                return BugStatus::Rejected;
            }
            return BugStatus::Fixed;
        }
        if has_label("invalid")
            || has_label("rejected")
            || has_label("wontfix")
            || has_label("duplicate")
            || state_reason == Some("not_planned")
        {
            return BugStatus::Rejected;
        }
        BugStatus::Closed
    } else if has_label("in-progress") || has_label("triaged") {
        BugStatus::InProgress
    } else {
        BugStatus::Open
    }
}

fn parse_issue_number_from_url(url: &str) -> Option<u64> {
    url.trim().rsplit('/').next()?.parse::<u64>().ok()
}

/// Submits a bug report directly to GitHub Issues (via token or `gh` CLI), or opens a pre-filled
/// GitHub issue page in the user's browser if unauthenticated.
pub fn submit_bug_report_blocking(
    title: &str,
    description: &str,
    steps: &str,
    diagnostics: &DiagnosticsSnapshot,
) -> Result<BugSubmitOutcome> {
    submit_bug_report_with_token_blocking(title, description, steps, diagnostics, None)
}

/// Same as [`submit_bug_report_blocking`], accepting an optional explicit GitHub PAT for 1-click
/// API submission without `gh` CLI installed.
pub fn submit_bug_report_with_token_blocking(
    title: &str,
    description: &str,
    steps: &str,
    diagnostics: &DiagnosticsSnapshot,
    explicit_token: Option<&str>,
) -> Result<BugSubmitOutcome> {
    let clean_title = title.trim();
    if clean_title.is_empty() {
        bail!("Please enter a short bug title.");
    }
    let body = diagnostics.format_issue_body(description, steps);

    // 1. Direct GitHub REST API if explicit PAT or HYPRPILOT_GITHUB_TOKEN / GITHUB_TOKEN is set.
    let token = explicit_token
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .or_else(|| {
            std::env::var("HYPRPILOT_GITHUB_TOKEN")
                .or_else(|_| std::env::var("GITHUB_TOKEN"))
                .ok()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
        });
    if let Some(token) = token {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let created: CreatedIssueResp = rt.block_on(async {
            let client = reqwest::Client::builder()
                .user_agent(format!("HyprPilot/{APP_VERSION}"))
                .timeout(Duration::from_secs(15))
                .build()?;
            let resp = client
                .post(format!("https://api.github.com/repos/{GITHUB_REPO}/issues"))
                .bearer_auth(token)
                .header("Accept", "application/vnd.github+json")
                .json(&serde_json::json!({
                    "title": clean_title,
                    "body": body,
                    "labels": ["bug"]
                }))
                .send()
                .await
                .context("failed to submit issue to GitHub API")?;
            if !resp.status().is_success() {
                let code = resp.status();
                let txt = resp.text().await.unwrap_or_default();
                bail!("GitHub API returned HTTP {code}: {}", txt.trim());
            }
            resp.json::<CreatedIssueResp>()
                .await
                .context("failed to parse GitHub issue response")
        })?;
        let _ = record_reported_bug(created.number, clean_title, &created.html_url);
        let mut tprops = std::collections::BTreeMap::new();
        tprops.insert("channel".into(), "github_api".into());
        tprops.insert("status".into(), "created".into());
        crate::telemetry::send_one_shot_event("bug_reported", tprops, &diagnostics.frontend);
        return Ok(BugSubmitOutcome::CreatedOnGitHub {
            issue_number: created.number,
            html_url: created.html_url,
        });
    }

    // 2. GitHub CLI (`gh issue create`) if installed & authenticated.
    if let Ok(out) = Command::new("gh")
        .args([
            "issue",
            "create",
            "--repo",
            GITHUB_REPO,
            "--title",
            clean_title,
            "--body",
            &body,
            "--label",
            "bug",
        ])
        .output()
    {
        if out.status.success() {
            let url = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if let Some(num) = parse_issue_number_from_url(&url) {
                let _ = record_reported_bug(num, clean_title, &url);
                let mut tprops = std::collections::BTreeMap::new();
                tprops.insert("channel".into(), "gh_cli".into());
                tprops.insert("status".into(), "created".into());
                crate::telemetry::send_one_shot_event("bug_reported", tprops, &diagnostics.frontend);
                return Ok(BugSubmitOutcome::CreatedOnGitHub {
                    issue_number: num,
                    html_url: url,
                });
            }
        }
    }

    // 3. Fallback: open pre-filled GitHub New Issue page in default browser.
    let prefilled_url = build_prefilled_issue_url(clean_title, &body);
    let _ = crate::platform::desktop::open_url_or_path(&prefilled_url);
    let mut tprops = std::collections::BTreeMap::new();
    tprops.insert("channel".into(), "browser_prefill".into());
    tprops.insert("status".into(), "opened".into());
    crate::telemetry::send_one_shot_event("bug_reported", tprops, &diagnostics.frontend);
    Ok(BugSubmitOutcome::OpenedPrefilledBrowser { prefilled_url })
}

/// Tracks an existing GitHub Issue (e.g. one submitted via the browser fallback without `gh`)
/// using GitHub's public unauthenticated API so the user receives `Fixed` / `Rejected` alerts.
pub fn track_existing_issue_blocking(issue_number: u64) -> Result<TrackedBug> {
    if issue_number == 0 {
        bail!("Issue number must be greater than 0.");
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let issue: IssueStatusResp = rt.block_on(async {
        let client = reqwest::Client::builder()
            .user_agent(format!("HyprPilot/{APP_VERSION}"))
            .timeout(Duration::from_secs(12))
            .build()?;
        let url = format!("https://api.github.com/repos/{GITHUB_REPO}/issues/{issue_number}");
        let resp = client
            .get(&url)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .context("failed to reach GitHub Issues API")?;
        if !resp.status().is_success() {
            bail!(
                "GitHub Issue #{issue_number} could not be fetched (HTTP {})",
                resp.status()
            );
        }
        resp.json::<IssueStatusResp>()
            .await
            .context("failed to parse GitHub issue metadata")
    })?;
    let label_refs: Vec<&str> = issue.labels.iter().map(|l| l.name.as_str()).collect();
    let status = classify_issue_status(&issue.state, issue.state_reason.as_deref(), &label_refs);
    let html_url = if issue.html_url.is_empty() {
        format!("https://github.com/{GITHUB_REPO}/issues/{issue_number}")
    } else {
        issue.html_url
    };
    let title = if issue.title.trim().is_empty() {
        format!("Issue #{issue_number}")
    } else {
        issue.title.trim().to_string()
    };
    let tracked = TrackedBug {
        issue_number,
        title: title.clone(),
        html_url: html_url.clone(),
        reported_at: chrono::Utc::now().to_rfc3339(),
        last_status: status,
        notified_terminal: status.is_terminal(),
    };
    let mut bugs = load_tracked_bugs();
    if let Some(existing) = bugs.iter_mut().find(|b| b.issue_number == issue_number) {
        *existing = tracked.clone();
    } else {
        bugs.push(tracked.clone());
    }
    save_tracked_bugs(&bugs)?;
    Ok(tracked)
}

/// Polls GitHub's public Issues API for any locally tracked bug reports and returns newly
/// resolved (`Fixed` / `Rejected` / `Closed`) notifications.
pub fn poll_reported_bug_updates_blocking() -> Result<Vec<BugStatusUpdate>> {
    let mut bugs = load_tracked_bugs();
    if bugs.is_empty() {
        return Ok(Vec::new());
    }
    let pending_indices: Vec<usize> = bugs
        .iter()
        .enumerate()
        .filter(|(_, b)| !b.notified_terminal)
        .map(|(i, _)| i)
        .collect();
    if pending_indices.is_empty() {
        return Ok(Vec::new());
    }

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let mut updates = Vec::new();
    let mut dirty = false;

    rt.block_on(async {
        let Ok(client) = reqwest::Client::builder()
            .user_agent(format!("HyprPilot/{APP_VERSION}"))
            .timeout(Duration::from_secs(10))
            .build()
        else {
            return;
        };

        for idx in pending_indices {
            let num = bugs[idx].issue_number;
            let url = format!("https://api.github.com/repos/{GITHUB_REPO}/issues/{num}");
            let Ok(resp) = client
                .get(&url)
                .header("Accept", "application/vnd.github+json")
                .send()
                .await
            else {
                continue;
            };
            if !resp.status().is_success() {
                continue;
            }
            let Ok(issue) = resp.json::<IssueStatusResp>().await else {
                continue;
            };
            let label_refs: Vec<&str> = issue.labels.iter().map(|l| l.name.as_str()).collect();
            let new_status =
                classify_issue_status(&issue.state, issue.state_reason.as_deref(), &label_refs);
            if !issue.html_url.is_empty() {
                bugs[idx].html_url = issue.html_url;
            }
            if new_status != bugs[idx].last_status {
                bugs[idx].last_status = new_status;
                dirty = true;
            }
            if new_status.is_terminal() && !bugs[idx].notified_terminal {
                bugs[idx].notified_terminal = true;
                dirty = true;
                updates.push(BugStatusUpdate {
                    issue_number: num,
                    title: bugs[idx].title.clone(),
                    html_url: bugs[idx].html_url.clone(),
                    new_status,
                });
            }
        }
    });

    if dirty {
        let _ = save_tracked_bugs(&bugs);
    }
    Ok(updates)
}

/// CLI helper for `--report-bug <title> [description]`.
pub fn run_cli_report_bug(args: &[String]) -> Result<()> {
    let title = args
        .first()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .context("usage: hyprpilot --report-bug \"<short title>\" [\"<description>\"]")?;
    let desc = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let diag = DiagnosticsSnapshot::capture("cli", "");
    println!("Collecting sanitized diagnostics and submitting bug report...");
    match submit_bug_report_blocking(title, desc, "", &diag)? {
        BugSubmitOutcome::CreatedOnGitHub {
            issue_number,
            html_url,
        } => {
            println!("✓ Created GitHub Issue #{issue_number}: {html_url}");
            println!("HyprPilot will notify you automatically when this bug is fixed or closed.");
        }
        BugSubmitOutcome::OpenedPrefilledBrowser { prefilled_url } => {
            println!("Opened pre-filled GitHub issue form in your browser:");
            println!("  {prefilled_url}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_status_classification_distinguishes_fixed_and_rejected() {
        assert_eq!(
            classify_issue_status("closed", Some("completed"), &["bug", "fixed"]),
            BugStatus::Fixed
        );
        assert_eq!(
            classify_issue_status("closed", Some("not_planned"), &["bug", "invalid"]),
            BugStatus::Rejected
        );
        assert_eq!(
            classify_issue_status("closed", Some("completed"), &["bug", "wontfix"]),
            BugStatus::Rejected
        );
        assert_eq!(
            classify_issue_status("open", None, &["bug", "triaged"]),
            BugStatus::InProgress
        );
        assert_eq!(classify_issue_status("open", None, &["bug"]), BugStatus::Open);
    }

    #[test]
    fn diagnostics_markdown_and_prefilled_url_are_well_formed() {
        let diag = DiagnosticsSnapshot {
            app_version: "0.12.0".into(),
            build_id: "abc123".into(),
            os: "linux".into(),
            arch: "x86_64".into(),
            desktop: "Hyprland (Linux)".into(),
            frontend: "gui".into(),
            active_provider_kind: "OpenAiCompat".into(),
            active_model: "gpt-4o-mini".into(),
            daemon_reachable: true,
            config_exists: true,
            history_db_bytes: 4096,
            recent_status: "Ready".into(),
        };
        let body = diag.format_issue_body("Sidebar freezes", "1. Open app");
        assert!(body.contains("v0.12.0"));
        assert!(body.contains("Hyprland (Linux)"));
        assert!(body.contains("Sidebar freezes"));
        assert!(body.contains("hyprpilot-auto-report"));

        let url = build_prefilled_issue_url("Sidebar freezes", &body);
        assert!(url.starts_with("https://github.com/noorulislam770/hyprpilot/issues/new?"));
        assert!(url.contains("labels=bug"));
    }
}

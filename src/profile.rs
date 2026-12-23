//! Adaptive local user profile & background prompt personalization.
//!
//! Quietly summarizes high-level context (OS/tooling, recurring topics like tech or finance,
//! and preferred answer style) into `~/.config/hyprpilot/user_profile.toml` (atomic `0o600`
//! permissions) so future chats can tailor answers without manual prompt editing.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::mpsc;

use crate::ai::{AiMessage, StreamEvent, stream_chat};
use crate::context::RuntimeEnvironment;
use crate::storage::config::{ProviderProfile, config_dir, write_private_file};
use crate::storage::db::HistoryDb;

pub const PROFILE_MIN_NEW_USER_MESSAGES: usize = 5;
pub const PROFILE_IDLE_SECS: u64 = 120;
pub const PROFILE_MIN_COOLDOWN_SECS: i64 = 1800;
pub const PROFILE_UPDATED_NOTICE: &str = "Updated your prompt preferences for better answers";

/// Lightweight, locally stored user background summary injected subtly into system prompts.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct UserProfile {
    pub schema_version: u32,
    pub environment_summary: String,
    pub top_domains: Vec<String>,
    pub frequent_tools: Vec<String>,
    pub response_style: String,
    pub summary: String,
    pub user_notes: String,
    pub last_analyzed_message_id: i64,
    pub analyzed_message_count: usize,
    pub updated_at_unix: i64,
    pub refresh_count: u32,
}

/// Returns `~/.config/hyprpilot/user_profile.toml`.
pub fn user_profile_path() -> PathBuf {
    config_dir().join("user_profile.toml")
}

impl UserProfile {
    pub fn load_from(path: &Path) -> Result<Option<Self>> {
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let parsed: Self =
            toml::from_str(&raw).with_context(|| format!("failed to parse {}", path.display()))?;
        Ok(Some(parsed))
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let body = toml::to_string_pretty(self)?;
        write_private_file(path, &body)
    }

    pub fn load_if_present() -> Option<Self> {
        Self::load_from(&user_profile_path()).ok().flatten()
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&user_profile_path())
    }

    pub fn clear() -> Result<()> {
        let path = user_profile_path();
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(err).with_context(|| format!("failed to remove {}", path.display())),
        }
    }

    /// Updates persistent user-editable notes (preserved across automatic refreshes).
    pub fn set_user_notes(&mut self, notes: &str) {
        self.user_notes = truncate_chars(notes.trim(), 600);
        self.schema_version = self.schema_version.max(1);
        self.updated_at_unix = chrono::Utc::now().timestamp();
    }

    /// Loads (or creates) the default user profile, updates `user_notes`, and saves it atomically.
    pub fn save_user_notes_to_default(notes: &str) -> Result<Self> {
        let mut profile = Self::load_if_present().unwrap_or_default();
        profile.set_user_notes(notes);
        profile.save()?;
        Ok(profile)
    }

    /// Formats a concise multi-line snippet suitable for system prompt injection.
    pub fn prompt_snippet(&self) -> Option<String> {
        if self.summary.trim().is_empty()
            && self.top_domains.is_empty()
            && self.user_notes.trim().is_empty()
        {
            return None;
        }
        let mut lines = Vec::new();
        if !self.environment_summary.trim().is_empty() {
            lines.push(format!("- Typical setup: {}", self.environment_summary.trim()));
        }
        if !self.top_domains.is_empty() {
            lines.push(format!("- Frequent topics: {}", self.top_domains.join(", ")));
        }
        if !self.frequent_tools.is_empty() {
            lines.push(format!(
                "- Tools & stack: {}",
                self.frequent_tools.join(", ")
            ));
        }
        if !self.response_style.trim().is_empty() {
            lines.push(format!("- Preferred style: {}", self.response_style.trim()));
        }
        if !self.summary.trim().is_empty() {
            lines.push(format!("- Summary: {}", self.summary.trim()));
        }
        if !self.user_notes.trim().is_empty() {
            lines.push(format!("- User notes: {}", self.user_notes.trim()));
        }
        Some(lines.join("\n"))
    }

    /// Compact single-line summary shown in Settings and `:profile`.
    pub fn preview_line(&self) -> String {
        if self.summary.trim().is_empty() && self.top_domains.is_empty() {
            if !self.user_notes.trim().is_empty() {
                return truncate_chars(&format!("Notes: {}", self.user_notes.trim()), 220);
            }
            return "No prompt profile built yet — updates automatically after a few chats."
                .to_string();
        }
        let raw = if !self.top_domains.is_empty() && !self.summary.trim().is_empty() {
            format!("{} • {}", self.top_domains.join(", "), self.summary.trim())
        } else if !self.summary.trim().is_empty() {
            self.summary.trim().to_string()
        } else {
            self.top_domains.join(", ")
        };
        truncate_chars(&raw, 220)
    }
}

/// Returns `true` when enough new user messages have arrived and the cooldown has elapsed.
pub fn should_auto_refresh(
    existing: Option<&UserProfile>,
    new_user_msgs: usize,
    now_unix: i64,
) -> bool {
    if new_user_msgs < PROFILE_MIN_NEW_USER_MESSAGES {
        return false;
    }
    if let Some(prev) = existing {
        if prev.refresh_count > 0 && now_unix.saturating_sub(prev.updated_at_unix) < PROFILE_MIN_COOLDOWN_SECS {
            return false;
        }
    }
    true
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn strip_tag_block(input: &str, open: &str, close: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find(open) {
        out.push_str(&rest[..start]);
        let after_open = &rest[start + open.len()..];
        if let Some(end) = after_open.find(close) {
            rest = &after_open[end + close.len()..];
            out.push(' ');
        } else {
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out
}

fn looks_like_email(tok: &str) -> bool {
    let cleaned = tok.trim_matches(|c: char| matches!(c, ',' | ';' | '(' | ')' | '<' | '>' | '"' | '\''));
    let Some((local, domain)) = cleaned.split_once('@') else {
        return false;
    };
    !local.is_empty() && domain.contains('.') && !domain.contains('@')
}

fn looks_like_secret_token(tok: &str) -> bool {
    let cleaned = tok.trim_matches(|c: char| matches!(c, ',' | ';' | '(' | ')' | '"' | '\'' | '`'));
    const PREFIXES: &[&str] = &["sk-", "gsk_", "aiza", "ghp_", "gho_", "glpat-", "xoxb-", "xoxp-"];
    let lower = cleaned.to_ascii_lowercase();
    if PREFIXES.iter().any(|p| lower.starts_with(p)) && cleaned.len() >= 10 {
        return true;
    }
    if let Some((k, v)) = cleaned.split_once('=') {
        let kl = k.to_ascii_lowercase();
        if (kl == "password" || kl == "passwd" || kl == "token" || kl == "api_key" || kl == "apikey" || kl == "secret")
            && !v.is_empty()
        {
            return true;
        }
    }
    false
}

/// Strips tool payloads, attachments, base64 data URIs, secret-like tokens, and emails,
/// collapsing whitespace to at most 220 characters.
pub fn sanitize_prompt_for_profile(raw: &str) -> String {
    let mut s = strip_tag_block(raw, "<tool_call>", "</tool_call>");
    s = strip_tag_block(&s, "<tool_result", "</tool_result>");

    // Remove [Attachment ...] blocks and base64 image URIs
    let mut lines = Vec::new();
    for line in s.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("[Attachment") || trimmed.contains("data:image/") {
            continue;
        }
        lines.push(trimmed);
    }
    let joined = lines.join(" ");

    let tokens: Vec<&str> = joined.split_whitespace().collect();
    let mut cleaned_tokens = Vec::with_capacity(tokens.len());
    let mut skip_next = false;
    for tok in tokens {
        if skip_next {
            cleaned_tokens.push("[REDACTED]");
            skip_next = false;
            continue;
        }
        if tok.eq_ignore_ascii_case("bearer") {
            cleaned_tokens.push("Bearer");
            skip_next = true;
            continue;
        }
        if looks_like_email(tok) || looks_like_secret_token(tok) {
            cleaned_tokens.push("[REDACTED]");
            continue;
        }
        cleaned_tokens.push(tok);
    }

    let collapsed = cleaned_tokens.join(" ");
    let trimmed = collapsed.trim();
    if trimmed.chars().count() <= 220 {
        trimmed.to_string()
    } else {
        let cut: String = trimmed.chars().take(220).collect();
        cut.trim_end().to_string()
    }
}

fn contains_keyword(haystack_lower: &str, words: &[&str], kw: &str) -> bool {
    if kw.len() <= 3 && kw.chars().all(|c| c.is_ascii_alphanumeric()) {
        words.contains(&kw)
    } else if kw == "c++" {
        haystack_lower.contains("c++")
    } else {
        haystack_lower.contains(kw)
    }
}

/// Deterministically builds a [`UserProfile`] from runtime environment facts and recent user prompts.
pub fn analyze_user_profile_locally(
    existing: Option<&UserProfile>,
    env: &RuntimeEnvironment,
    prompts: &[(i64, String)],
) -> UserProfile {
    let environment_summary = format!("{} ({}, {})", env.os_pretty, env.desktop, env.shell);

    const DOMAINS: &[(&str, &[&str])] = &[
        (
            "Systems & Linux",
            &[
                "linux", "arch", "hyprland", "ubuntu", "systemd", "wayland", "bash", "zsh",
                "kernel", "pacman", "apt", "ssh", "firewall", "terminal",
            ],
        ),
        (
            "Software Engineering",
            &[
                "rust", "cargo", "python", "typescript", "javascript", "golang", "go", "c++",
                "java", "api", "git", "bug", "compile", "refactor", "database", "sql", "test",
                "regex",
            ],
        ),
        (
            "DevOps & Cloud",
            &[
                "docker", "kubernetes", "k8s", "ci/cd", "ci", "github actions", "fly.io", "aws",
                "gcp", "nginx", "deploy", "server", "terraform",
            ],
        ),
        (
            "AI & Machine Learning",
            &[
                "llm", "prompt", "openai", "gemini", "claude", "anthropic", "ollama", "pytorch",
                "embedding", "agent", "rag", "token", "model", "ai", "ml",
            ],
        ),
        (
            "Finance & Markets",
            &[
                "stock", "stocks", "invest", "investing", "etf", "portfolio", "crypto", "bitcoin",
                "tax", "budget", "finance", "dividend", "option", "trading", "revenue",
                "accounting", "inflation", "interest rate",
            ],
        ),
        (
            "Data & Analytics",
            &[
                "pandas", "excel", "spreadsheet", "csv", "chart", "statistics", "analytics",
                "dashboard", "matplotlib", "dataframe",
            ],
        ),
        (
            "Security & Privacy",
            &[
                "encrypt", "encryption", "tls", "ssl", "oauth", "jwt", "vulnerability", "pentest",
                "ssh key", "gpg", "zero-knowledge",
            ],
        ),
        (
            "Design & Frontend",
            &[
                "css", "html", "gtk", "ui", "ux", "figma", "react", "tailwind", "layout",
                "typography", "animation",
            ],
        ),
        (
            "Writing & Productivity",
            &[
                "email", "resume", "summary", "summarize", "draft", "blog", "essay", "notes",
                "meeting", "schedule",
            ],
        ),
        (
            "Science & Math",
            &[
                "physics", "chemistry", "biology", "calculus", "equation", "matrix", "theorem",
                "research",
            ],
        ),
    ];

    const TOOL_CANDIDATES: &[&str] = &[
        "rust", "cargo", "python", "python3", "node", "typescript", "docker", "kubernetes",
        "git", "ssh", "systemd", "hyprland", "gtk4", "sqlite", "postgres", "nginx", "aws",
        "excel", "pandas", "react", "tailwind", "figma", "bash", "zsh", "powershell", "pwsh",
    ];

    let mut domain_scores: BTreeMap<&str, usize> = BTreeMap::new();
    let mut tool_scores: BTreeMap<String, usize> = BTreeMap::new();
    let mut sanitized_list = Vec::new();
    let mut total_chars = 0usize;
    let mut action_hits = 0usize;
    let mut explain_hits = 0usize;
    let mut max_id = existing.map_or(0, |e| e.last_analyzed_message_id);

    for (id, raw) in prompts {
        if *id > max_id {
            max_id = *id;
        }
        let clean = sanitize_prompt_for_profile(raw);
        if clean.is_empty() {
            continue;
        }
        total_chars += clean.chars().count();
        let lower = clean.to_ascii_lowercase();
        let words: Vec<&str> = lower
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '+' && c != '/' && c != '-')
            .filter(|w| !w.is_empty())
            .collect();

        if ["fix", "run", "command", "error", "debug", "install", "write", "snippet", "how do i"]
            .iter()
            .any(|k| lower.contains(k))
        {
            action_hits += 1;
        }
        if ["explain", "why", "compare", "trade-off", "tradeoff", "overview", "architecture"]
            .iter()
            .any(|k| lower.contains(k))
        {
            explain_hits += 1;
        }

        for (domain, kws) in DOMAINS {
            let hits = kws
                .iter()
                .filter(|kw| contains_keyword(&lower, &words, kw))
                .count();
            if hits > 0 {
                *domain_scores.entry(domain).or_insert(0) += hits;
            }
        }
        for tool in TOOL_CANDIDATES {
            if contains_keyword(&lower, &words, tool) {
                *tool_scores.entry((*tool).to_string()).or_insert(0) += 1;
            }
        }
        sanitized_list.push(clean);
    }

    let mut ranked_domains: Vec<(&str, usize)> = domain_scores
        .into_iter()
        .filter(|(_, score)| *score >= 1)
        .collect();
    ranked_domains.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    let top_domains: Vec<String> = ranked_domains
        .into_iter()
        .take(4)
        .map(|(name, _)| name.to_string())
        .collect();

    let mut ranked_tools: Vec<(String, usize)> = tool_scores.into_iter().collect();
    ranked_tools.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut frequent_tools: Vec<String> = ranked_tools
        .into_iter()
        .take(6)
        .map(|(t, _)| t)
        .collect();
    for env_tool in &env.dev_tools {
        if frequent_tools.len() >= 6 {
            break;
        }
        if !frequent_tools.iter().any(|t| t.eq_ignore_ascii_case(env_tool)) {
            frequent_tools.push(env_tool.clone());
        }
    }

    let avg_len = if sanitized_list.is_empty() {
        0
    } else {
        total_chars / sanitized_list.len()
    };
    let response_style = if avg_len > 110 || explain_hits > action_hits {
        "Appreciates clear, structured explanations with practical trade-offs".to_string()
    } else {
        "Prefers concise, direct answers with runnable commands or code".to_string()
    };

    let mut summary_parts = vec![format!("Runs {environment_summary}.")];
    if !top_domains.is_empty() {
        summary_parts.push(format!("Frequently asks about {}.", top_domains.join(", ")));
    }
    if !frequent_tools.is_empty() {
        summary_parts.push(format!("Common tools include {}.", frequent_tools.join(", ")));
    }
    summary_parts.push(format!("{response_style}."));
    let summary = truncate_chars(&summary_parts.join(" "), 420);

    UserProfile {
        schema_version: 1,
        environment_summary,
        top_domains,
        frequent_tools,
        response_style,
        summary,
        user_notes: existing.map(|e| e.user_notes.clone()).unwrap_or_default(),
        last_analyzed_message_id: max_id,
        analyzed_message_count: prompts.len(),
        updated_at_unix: chrono::Utc::now().timestamp(),
        refresh_count: existing.map_or(1, |e| e.refresh_count.saturating_add(1)),
    }
}

/// Optional background LLM refinement of the profile summary; returns `None` on timeout or error
/// so callers gracefully retain the deterministic local summary.
pub async fn refine_profile_with_llm(
    client: &reqwest::Client,
    provider: &ProviderProfile,
    local_profile: &UserProfile,
    sanitized_prompts: &[String],
) -> Option<String> {
    if sanitized_prompts.is_empty() {
        return None;
    }
    let sample: Vec<&str> = sanitized_prompts
        .iter()
        .rev()
        .take(25)
        .rev()
        .map(String::as_str)
        .collect();
    let sys = "Summarize this assistant user's high-level technical/topic background and preferred answer style in 2-3 neutral, helpful sentences (maximum 380 characters). Do NOT include names, emails, paths, secrets, or creepy phrasing. Output plain sentences only with no headings or quotes.";
    let user_msg = format!(
        "Environment: {}\nDetected topics: {}\nRecent sanitized questions:\n- {}",
        local_profile.environment_summary,
        if local_profile.top_domains.is_empty() {
            "general".to_string()
        } else {
            local_profile.top_domains.join(", ")
        },
        sample.join("\n- ")
    );

    let (tx, mut rx) = mpsc::unbounded_channel();
    let call_fut = async {
        let stream_fut = stream_chat(
            client.clone(),
            provider.clone(),
            Some(sys.to_string()),
            vec![AiMessage {
                role: "user".to_string(),
                content: user_msg,
            }],
            tx,
        );
        let collect_fut = async {
            let mut text = String::new();
            let mut failed = false;
            while let Some(ev) = rx.recv().await {
                match ev {
                    StreamEvent::Delta(d) => text.push_str(&d),
                    StreamEvent::Error(_) => {
                        failed = true;
                        break;
                    }
                    StreamEvent::Done => break,
                    StreamEvent::Activity | StreamEvent::Stats(_) => {}
                }
            }
            if failed { None } else { Some(text) }
        };
        let (_, collected) = tokio::join!(stream_fut, collect_fut);
        collected
    };

    let raw = tokio::time::timeout(Duration::from_secs(20), call_fut)
        .await
        .ok()??;
    let cleaned = raw
        .lines()
        .map(|l| l.trim().trim_start_matches('#').trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let cleaned = cleaned.trim().trim_matches('"').trim_matches('\'').trim();
    if cleaned.is_empty() {
        return None;
    }
    let lower = cleaned.to_ascii_lowercase();
    if lower.starts_with("http ") || lower.starts_with("[error") || lower.contains("api key") {
        return None;
    }
    Some(truncate_chars(cleaned, 440))
}

/// Opens the default history DB, runs the local deterministic profile analyzer, and saves it.
pub fn refresh_profile_locally_from_default_db() -> Result<UserProfile> {
    let db = HistoryDb::open_default()?;
    let prompts = db.recent_user_messages(40)?;
    if prompts.is_empty() {
        anyhow::bail!("Chat a bit first to build your prompt profile.");
    }
    let existing = UserProfile::load_if_present();
    let profile = analyze_user_profile_locally(
        existing.as_ref(),
        crate::context::detect_environment(),
        &prompts,
    );
    profile.save()?;
    Ok(profile)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_env() -> RuntimeEnvironment {
        RuntimeEnvironment {
            os_family: "linux",
            os_pretty: "Arch Linux".into(),
            arch: "x86_64",
            desktop: "Hyprland".into(),
            shell: "zsh".into(),
            package_managers: vec!["pacman".into()],
            dev_tools: vec!["git".into(), "cargo".into()],
        }
    }

    #[test]
    fn sanitizes_secrets_attachments_and_tool_blocks() {
        let raw = "Check my api_key=supersecret123 and sk-1234567890abcdef and mail user@example.com\n\
                   Bearer ghp_123456789012345\n\
                   [Attachment: photo.png]\n\
                   data:image/png;base64,AAAA\n\
                   <tool_call>{\"tool\":\"read_file\"}</tool_call>\n\
                   <tool_result tool=\"read_file\">secret output</tool_result>";
        let clean = sanitize_prompt_for_profile(raw);
        assert!(!clean.contains("supersecret123"), "got: {clean}");
        assert!(!clean.contains("sk-1234567890abcdef"), "got: {clean}");
        assert!(!clean.contains("user@example.com"), "got: {clean}");
        assert!(!clean.contains("ghp_123456789012345"), "got: {clean}");
        assert!(!clean.contains("Attachment"), "got: {clean}");
        assert!(!clean.contains("data:image"), "got: {clean}");
        assert!(!clean.contains("tool_call"), "got: {clean}");
        assert!(!clean.contains("secret output"), "got: {clean}");
        assert!(clean.contains("[REDACTED]"), "got: {clean}");
    }

    #[test]
    fn analyzes_tech_and_finance_prompts_deterministically() {
        let prompts = vec![
            (1, "How do I fix a Rust cargo compile error on Arch Linux Hyprland?".into()),
            (2, "Compare S&P 500 ETF dividends and stock portfolio tax strategies".into()),
            (3, "Good morning, what is inflation and interest rate impact on stocks?".into()),
            (4, "Run systemd journalctl command to debug ssh firewall".into()),
        ];
        let profile = analyze_user_profile_locally(None, &test_env(), &prompts);
        assert_eq!(profile.last_analyzed_message_id, 4);
        assert_eq!(profile.analyzed_message_count, 4);
        assert_eq!(profile.refresh_count, 1);
        assert!(profile.top_domains.contains(&"Finance & Markets".to_string()), "got: {:?}", profile.top_domains);
        assert!(profile.top_domains.contains(&"Systems & Linux".to_string()), "got: {:?}", profile.top_domains);
        assert!(profile.top_domains.contains(&"Software Engineering".to_string()), "got: {:?}", profile.top_domains);
        assert!(profile.frequent_tools.iter().any(|t| t == "rust" || t == "cargo"));
        assert!(profile.summary.contains("Arch Linux"));
        // Verify short word boundary matching does not treat "good" as "go"
        let go_only = vec![(1, "good morning everyone".into())];
        let p_go = analyze_user_profile_locally(None, &test_env(), &go_only);
        assert!(!p_go.top_domains.contains(&"Software Engineering".to_string()));
    }

    #[test]
    fn should_auto_refresh_respects_message_threshold_and_cooldown() {
        assert!(!should_auto_refresh(None, 4, 10_000));
        assert!(should_auto_refresh(None, 5, 10_000));

        let existing = UserProfile {
            refresh_count: 1,
            updated_at_unix: 10_000,
            ..Default::default()
        };
        assert!(!should_auto_refresh(Some(&existing), 6, 10_000 + 600));
        assert!(should_auto_refresh(
            Some(&existing),
            5,
            10_000 + PROFILE_MIN_COOLDOWN_SECS
        ));
    }

    #[test]
    fn profile_atomic_save_load_and_prompt_snippet_roundtrip() {
        let tmp = std::env::temp_dir().join(format!(
            "hyprpilot-profile-test-{}.toml",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let profile = UserProfile {
            schema_version: 1,
            environment_summary: "Arch Linux (Hyprland, zsh)".into(),
            top_domains: vec!["Systems & Linux".into(), "Finance & Markets".into()],
            frequent_tools: vec!["rust".into(), "cargo".into()],
            response_style: "Prefers concise, direct answers".into(),
            summary: "Runs Arch Linux with Hyprland and asks about Rust and investing.".into(),
            user_notes: "Prefer short bullet lists.".into(),
            last_analyzed_message_id: 42,
            analyzed_message_count: 10,
            updated_at_unix: 1_700_000_000,
            refresh_count: 2,
        };
        profile.save_to(&tmp).unwrap();
        let loaded = UserProfile::load_from(&tmp).unwrap().expect("expected saved profile");
        assert_eq!(loaded, profile);
        let snippet = loaded.prompt_snippet().unwrap();
        assert!(snippet.contains("Systems & Linux"));
        assert!(snippet.contains("Finance & Markets"));
        assert!(snippet.contains("User notes: Prefer short bullet lists."));
        assert!(loaded.preview_line().contains("Systems & Linux"));
        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn user_notes_survive_local_analysis_and_work_without_summary() {
        let mut p = UserProfile::default();
        p.set_user_notes("  Always answer with concise Rust examples.  ");
        assert!(p.preview_line().starts_with("Notes: Always answer"));
        assert!(
            p.prompt_snippet()
                .unwrap()
                .contains("- User notes: Always answer with concise Rust examples.")
        );

        let refreshed = analyze_user_profile_locally(
            Some(&p),
            &test_env(),
            &[(1, "debug a rust cargo test".into())],
        );
        assert_eq!(
            refreshed.user_notes,
            "Always answer with concise Rust examples."
        );
    }
}

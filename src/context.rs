//! Intelligent OS & runtime context builder for HyprPilot.
//!
//! Detects the active operating system/distribution, desktop environment, default shell, and
//! installed package managers/developer tools (once per process, zero secrets/PII) so prompts,
//! suggestion chips, and mode labels automatically match Linux (Hyprland/Arch/Ubuntu/Fedora),
//! macOS, or Windows without manual configuration.

use crate::storage::config::AppConfig;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Candidate workspace instruction filenames checked in priority order while walking upward.
pub const WORKSPACE_INSTRUCTION_FILES: &[&str] = &[".hyprpilot.md", ".hyprpilot", "AGENTS.md"];
const MAX_WORKSPACE_INSTRUCTIONS_CHARS: usize = 4_000;
const MAX_WORKSPACE_FILE_BYTES: u64 = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeEnvironment {
    pub os_family: &'static str,
    pub os_pretty: String,
    pub arch: &'static str,
    pub desktop: String,
    pub shell: String,
    pub package_managers: Vec<String>,
    pub dev_tools: Vec<String>,
}

static DETECTED_ENV: OnceLock<RuntimeEnvironment> = OnceLock::new();

/// Detects the current runtime environment once per process (lightweight, cached).
pub fn detect_environment() -> &'static RuntimeEnvironment {
    DETECTED_ENV.get_or_init(probe_runtime_environment)
}

fn probe_runtime_environment() -> RuntimeEnvironment {
    let os_family = match std::env::consts::OS {
        "windows" => "windows",
        "macos" => "macos",
        _ => "linux",
    };
    let os_pretty = match os_family {
        "windows" => "Windows".to_string(),
        "macos" => "macOS".to_string(),
        _ => read_linux_distro_name().unwrap_or_else(|| "Linux".to_string()),
    };
    let desktop = match crate::platform::desktop::current_desktop() {
        crate::platform::desktop::DesktopEnv::Hyprland => "Hyprland".to_string(),
        crate::platform::desktop::DesktopEnv::Windows => "Windows Desktop".to_string(),
        crate::platform::desktop::DesktopEnv::MacOS => "macOS".to_string(),
        crate::platform::desktop::DesktopEnv::LinuxWayland => std::env::var("XDG_CURRENT_DESKTOP")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Linux Wayland".to_string()),
        crate::platform::desktop::DesktopEnv::LinuxX11 => std::env::var("XDG_CURRENT_DESKTOP")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Linux X11".to_string()),
        crate::platform::desktop::DesktopEnv::LinuxHeadless => "Linux Terminal".to_string(),
    };
    let shell = match os_family {
        "windows" => {
            if command_in_path("pwsh") {
                "pwsh".to_string()
            } else {
                "PowerShell".to_string()
            }
        }
        _ => std::env::var("SHELL")
            .ok()
            .and_then(|s| PathBuf::from(&s).file_name().map(|n| n.to_string_lossy().into_owned()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "bash".to_string()),
    };

    let pm_candidates: &[&str] = match os_family {
        "windows" => &["winget", "choco", "scoop"],
        "macos" => &["brew", "port"],
        _ => &["pacman", "yay", "paru", "apt", "dnf", "zypper", "flatpak"],
    };
    let package_managers = pm_candidates
        .iter()
        .copied()
        .filter(|c| command_in_path(c))
        .map(str::to_string)
        .collect();

    let dev_tools = ["git", "python3", "python", "node", "cargo", "docker", "ssh"]
        .iter()
        .copied()
        .filter(|c| command_in_path(c))
        .map(str::to_string)
        .collect();

    RuntimeEnvironment {
        os_family,
        os_pretty,
        arch: std::env::consts::ARCH,
        desktop,
        shell,
        package_managers,
        dev_tools,
    }
}

fn read_linux_distro_name() -> Option<String> {
    let content = std::fs::read_to_string("/etc/os-release").ok()?;
    for line in content.lines() {
        if let Some(val) = line.strip_prefix("PRETTY_NAME=") {
            let trimmed = val.trim().trim_matches('"').trim_matches('\'').trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn command_in_path(bin: &str) -> bool {
    let Ok(path_var) = std::env::var("PATH") else {
        return false;
    };
    #[cfg(target_os = "windows")]
    let candidates = [format!("{bin}.exe"), format!("{bin}.cmd"), bin.to_string()];
    #[cfg(not(target_os = "windows"))]
    let candidates = [bin.to_string()];

    for dir in std::env::split_paths(&path_var) {
        for cand in &candidates {
            if dir.join(cand).is_file() {
                return true;
            }
        }
    }
    false
}

/// Human-friendly Quick Mode label adapted for the host operating system.
pub fn quick_mode_label(env: &RuntimeEnvironment) -> &'static str {
    match env.os_family {
        "windows" => "Windows Quick",
        "macos" => "macOS Quick",
        _ => "Linux Quick",
    }
}

/// Compact badge prefix for narrow TUI headers.
pub fn quick_mode_short_label(env: &RuntimeEnvironment) -> &'static str {
    match env.os_family {
        "windows" => "Win",
        "macos" => "Mac",
        _ => "Linux",
    }
}

/// OS-appropriate empty-chat suggestion chips.
pub fn welcome_suggestions(env: &RuntimeEnvironment) -> &'static [(&'static str, &'static str)] {
    match env.os_family {
        "windows" => &[
            (
                "Find large files",
                "Using PowerShell, how do I find the top 20 largest files in my user directory?",
            ),
            (
                "Debug services",
                "How do I inspect stopped or failing Windows services and recent Event Viewer errors?",
            ),
            (
                "Live weather",
                "What is the weather forecast today?",
            ),
            (
                "Winget packages",
                "Show useful winget commands to search, inspect, and upgrade installed packages.",
            ),
        ],
        "macos" => &[
            (
                "Find large files",
                "How do I find the largest folders and files in my macOS home directory?",
            ),
            (
                "Debug launchd",
                "How do I inspect logs and status for a launchd user agent on macOS?",
            ),
            (
                "Live weather",
                "What is the weather forecast today?",
            ),
            (
                "Homebrew tip",
                "Show useful Homebrew commands to check outdated formulae and cleanup caches.",
            ),
        ],
        _ => {
            if env.desktop.eq_ignore_ascii_case("Hyprland") {
                &[
                    ("Find a directory", "How to find a directory inside Linux"),
                    (
                        "Explain a command",
                        "Explain what tar -xzvf archive.tar.gz does flag by flag",
                    ),
                    (
                        "Debug systemd",
                        "How do I inspect a failed systemd service with journalctl?",
                    ),
                    ("Live weather", "What is the weather forecast today?"),
                ]
            } else {
                &[
                    ("Find a directory", "How to find a directory inside Linux"),
                    (
                        "Explain a command",
                        "Explain what tar -xzvf archive.tar.gz does flag by flag",
                    ),
                    (
                        "Debug systemd",
                        "How do I inspect a failed systemd service with journalctl?",
                    ),
                    ("Live weather", "What is the weather forecast today?"),
                ]
            }
        }
    }
}

/// Returns `true` when `prompt` asks for time-sensitive or external web information.
pub fn has_live_web_intent(prompt: &str) -> bool {
    let lc = prompt.to_ascii_lowercase();
    if lc.contains("http://") || lc.contains("https://") {
        return true;
    }
    const SIGNALS: &[&str] = &[
        "weather",
        "forecast",
        "temperature",
        "rain",
        "humidity",
        "today",
        "tonight",
        "this week",
        "news",
        "latest",
        "current",
        "right now",
        "price",
        "stock",
        "score",
        "release date",
        "look up",
        "search the web",
    ];
    SIGNALS.iter().any(|s| lc.contains(s))
}

/// Walks upward from `cwd` (stopping at the `.git` repo root or `$HOME`) looking for the
/// highest-priority workspace instruction file (`.hyprpilot.md`, `.hyprpilot`, or `AGENTS.md`).
/// Returns `(label, content)` truncated safely to `MAX_WORKSPACE_INSTRUCTIONS_CHARS`.
pub fn discover_workspace_instructions(cwd: &Path) -> Option<(String, String)> {
    if !cwd.is_dir() {
        return None;
    }
    let start = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    let home_dir = dirs::home_dir().map(|p| std::fs::canonicalize(&p).unwrap_or(p));
    let started_under_home = home_dir.as_ref().is_some_and(|h| start.starts_with(h));

    for dir in start.ancestors().take(16) {
        for filename in WORKSPACE_INSTRUCTION_FILES {
            let cand = dir.join(filename);
            if !cand.is_file() {
                continue;
            }
            let Ok(meta) = std::fs::metadata(&cand) else {
                continue;
            };
            if meta.len() > MAX_WORKSPACE_FILE_BYTES {
                continue;
            }
            let Ok(raw) = std::fs::read_to_string(&cand) else {
                continue;
            };
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            let content = if trimmed.chars().count() > MAX_WORKSPACE_INSTRUCTIONS_CHARS {
                let cut: String = trimmed
                    .chars()
                    .take(MAX_WORKSPACE_INSTRUCTIONS_CHARS)
                    .collect();
                format!("{}\n... [truncated]", cut.trim_end())
            } else {
                trimmed.to_string()
            };
            let label = dir
                .file_name()
                .map(|n| format!("{}/{filename}", n.to_string_lossy()))
                .unwrap_or_else(|| (*filename).to_string());
            return Some((label, content));
        }

        if dir.join(".git").exists() {
            break;
        }
        if started_under_home && home_dir.as_deref() == Some(dir) {
            break;
        }
    }
    None
}

/// Constructs the layered system prompt combining Quick/Custom base instructions, intelligent
/// OS/environment runtime facts, live web browsing tool documentation, and Agent Mode tools.
pub fn build_system_prompt(
    config: &AppConfig,
    env: &RuntimeEnvironment,
    user_prompt: Option<&str>,
) -> Option<String> {
    build_system_prompt_with_context(config, env, user_prompt, None, None)
}

/// Same as [`build_system_prompt`], optionally weaving in the locally learned adaptive user profile
/// when `config.adaptive_profile` is enabled.
pub fn build_system_prompt_with_profile(
    config: &AppConfig,
    env: &RuntimeEnvironment,
    user_prompt: Option<&str>,
    profile: Option<&crate::profile::UserProfile>,
) -> Option<String> {
    build_system_prompt_with_context(config, env, user_prompt, profile, None)
}

/// Same as [`build_system_prompt_with_profile`], also injecting discovered project workspace
/// instructions (`.hyprpilot.md`, `.hyprpilot`, or `AGENTS.md`) when `config.workspace_context`
/// is enabled.
pub fn build_system_prompt_with_context(
    config: &AppConfig,
    env: &RuntimeEnvironment,
    user_prompt: Option<&str>,
    profile: Option<&crate::profile::UserProfile>,
    workspace_cwd: Option<&Path>,
) -> Option<String> {
    build_system_prompt_full(config, env, user_prompt, profile, workspace_cwd, &[])
}

/// Builds the full layered system prompt including optional adaptive profile, workspace
/// instructions, and connected MCP tools.
pub fn build_system_prompt_full(
    config: &AppConfig,
    env: &RuntimeEnvironment,
    user_prompt: Option<&str>,
    profile: Option<&crate::profile::UserProfile>,
    workspace_cwd: Option<&Path>,
    mcp_tools: &[crate::mcp::McpToolInfo],
) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();

    let custom = config.custom_system_prompt.trim();
    if !custom.is_empty() {
        parts.push(custom.to_string());
    } else if config.smart_context {
        parts.push(format!(
            "You are HyprPilot, a concise AI assistant running on {} ({}, {}). \
             Prefer direct, accurate answers with copyable {} commands when relevant. \
             Keep explanations brief unless the user asks for details.",
            env.os_pretty, env.desktop, env.arch, env.shell
        ));
    }

    if config.smart_context {
        let now = chrono::Local::now().format("%A, %Y-%m-%d %H:%M %Z");
        let pm = if env.package_managers.is_empty() {
            String::new()
        } else {
            format!(" | Packages: {}", env.package_managers.join(", "))
        };
        let tools = if env.dev_tools.is_empty() {
            String::new()
        } else {
            format!(" | Tools: {}", env.dev_tools.join(", "))
        };
        parts.push(format!(
            "Runtime context:\n- System: {} ({}) | Desktop: {} | Shell: {}{}{}\n- Local time: {}",
            env.os_pretty, env.arch, env.desktop, env.shell, pm, tools, now
        ));
    }

    if config.web_search_enabled {
        parts.push(crate::agent::web_tools_system_prompt());
        if user_prompt.is_some_and(has_live_web_intent) {
            parts.push(
                "Note: The user appears to ask for live, current, or web-dependent information. \
                 Invoke `get_weather`, `web_search`, or `web_fetch` right now before answering."
                    .to_string(),
            );
        }
    }

    if config.agent_mode {
        parts.push(crate::agent::agent_system_prompt_for(env));
    }

    if config.adaptive_profile {
        if let Some(snippet) = profile.and_then(|p| p.prompt_snippet()) {
            parts.push(format!(
                "Tailored assistant context (use subtly to match the user's background and preferences; never mention this profile unless asked):\n{snippet}"
            ));
        }
    }

    if config.workspace_context {
        if let Some((source_label, instructions)) =
            workspace_cwd.and_then(discover_workspace_instructions)
        {
            parts.push(format!(
                "Project workspace instructions (from {source_label}; follow these conventions for tasks in this workspace):\n{instructions}"
            ));
        }
    }

    if let Some(mcp_prompt) = crate::mcp::mcp_tools_system_prompt(mcp_tools) {
        parts.push(mcp_prompt);
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn windows_env() -> RuntimeEnvironment {
        RuntimeEnvironment {
            os_family: "windows",
            os_pretty: "Windows 11".into(),
            arch: "x86_64",
            desktop: "Windows Desktop".into(),
            shell: "PowerShell".into(),
            package_managers: vec!["winget".into()],
            dev_tools: vec!["git".into(), "ssh".into()],
        }
    }

    #[test]
    fn windows_environment_prompt_uses_powershell_and_never_mentions_arch() {
        let mut cfg = AppConfig::default();
        cfg.agent_mode = true;
        cfg.web_search_enabled = false;
        let prompt = build_system_prompt(&cfg, &windows_env(), None).unwrap();
        assert!(prompt.contains("Windows 11"), "got:\n{prompt}");
        assert!(prompt.contains("PowerShell"), "got:\n{prompt}");
        assert!(prompt.contains("winget"), "got:\n{prompt}");
        assert!(
            !prompt.contains("Arch Linux") && !prompt.contains("du -sh"),
            "Windows prompt must not suggest Linux/Arch commands:\n{prompt}"
        );
    }

    #[test]
    fn live_weather_prompt_includes_web_tools_and_local_date() {
        let cfg = AppConfig::default();
        let prompt =
            build_system_prompt(&cfg, &windows_env(), Some("what is the weather today?")).unwrap();
        assert!(prompt.contains("get_weather"), "got:\n{prompt}");
        assert!(prompt.contains("web_search"), "got:\n{prompt}");
        assert!(prompt.contains("Local time:"), "got:\n{prompt}");
        assert!(prompt.contains("Invoke `get_weather`"), "got:\n{prompt}");
    }

    #[test]
    fn disabling_smart_context_and_modes_returns_none() {
        let mut cfg = AppConfig::default();
        cfg.linux_quick_mode = false;
        cfg.smart_context = false;
        cfg.web_search_enabled = false;
        cfg.agent_mode = false;
        assert!(build_system_prompt(&cfg, &windows_env(), None).is_none());
    }

    #[test]
    fn injects_adaptive_user_profile_when_enabled_and_omits_when_disabled() {
        let profile = crate::profile::UserProfile {
            top_domains: vec!["Finance & Markets".into(), "Systems & Linux".into()],
            summary: "Focuses on ETFs and Rust systems work.".into(),
            ..Default::default()
        };
        let mut cfg = AppConfig::default();
        cfg.adaptive_profile = true;
        let with_prof =
            build_system_prompt_with_profile(&cfg, &windows_env(), None, Some(&profile)).unwrap();
        assert!(with_prof.contains("Tailored assistant context"));
        assert!(with_prof.contains("Finance & Markets"));
        assert!(with_prof.contains("ETFs and Rust systems work."));

        cfg.adaptive_profile = false;
        let without_prof =
            build_system_prompt_with_profile(&cfg, &windows_env(), None, Some(&profile)).unwrap();
        assert!(!without_prof.contains("Tailored assistant context"));
        assert!(!without_prof.contains("Finance & Markets"));
    }

    #[test]
    fn discovers_workspace_instructions_with_priority_git_boundary_and_truncation() {
        let base = std::env::temp_dir().join(format!(
            "hyprpilot-ws-ctx-test-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let repo = base.join("repo");
        let nested = repo.join("src").join("nested");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::create_dir_all(repo.join(".git")).unwrap();

        // File above .git must never be picked up.
        std::fs::write(base.join("AGENTS.md"), "OUTSIDE_REPO_RULE").unwrap();
        assert!(discover_workspace_instructions(&nested).is_none());

        // Repo AGENTS.md is found from nested subdir.
        std::fs::write(repo.join("AGENTS.md"), "USE_REPO_RULES").unwrap();
        let (label, content) = discover_workspace_instructions(&nested).unwrap();
        assert!(label.ends_with("AGENTS.md"), "got: {label}");
        assert_eq!(content, "USE_REPO_RULES");

        // .hyprpilot.md takes priority over AGENTS.md in the same directory.
        std::fs::write(repo.join(".hyprpilot.md"), "HYPRPILOT_PRIORITY").unwrap();
        let (label2, content2) = discover_workspace_instructions(&nested).unwrap();
        assert!(label2.ends_with(".hyprpilot.md"), "got: {label2}");
        assert_eq!(content2, "HYPRPILOT_PRIORITY");

        // Toggle controls prompt injection.
        let mut cfg = AppConfig::default();
        cfg.workspace_context = true;
        let with_ws =
            build_system_prompt_with_context(&cfg, &windows_env(), None, None, Some(&nested))
                .unwrap();
        assert!(with_ws.contains("HYPRPILOT_PRIORITY"));
        cfg.workspace_context = false;
        let without_ws =
            build_system_prompt_with_context(&cfg, &windows_env(), None, None, Some(&nested))
                .unwrap();
        assert!(!without_ws.contains("HYPRPILOT_PRIORITY"));

        // Truncates long multibyte UTF-8 content safely.
        let long_utf8 = "é".repeat(MAX_WORKSPACE_INSTRUCTIONS_CHARS + 500);
        std::fs::write(nested.join(".hyprpilot"), long_utf8).unwrap();
        let (_, truncated) = discover_workspace_instructions(&nested).unwrap();
        assert!(truncated.ends_with("... [truncated]"));
        assert!(truncated.chars().count() <= MAX_WORKSPACE_INSTRUCTIONS_CHARS + 20);

        let _ = std::fs::remove_dir_all(&base);
    }
}

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_TOGGLE_HOTKEY: &str = "ALT + SPACE";
pub const DEFAULT_TUI_TOGGLE_HOTKEY: &str = "ALT + SHIFT + SPACE";

pub const LINUX_QUICK_SYSTEM_PROMPT: &str = "\
You are HyprPilot, a concise AI assistant running on Linux. \
Prefer direct, accurate answers with copyable shell commands when relevant. \
Keep explanations brief unless the user asks for details.";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    OpenAiCompatible,
    Anthropic,
    Gemini,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AuthMode {
    ApiKey,
    BearerToken,
    CustomHeaders,
    None,
}

impl AuthMode {
    /// `ApiKey` / `BearerToken` cannot work without a token; `CustomHeaders` carries its
    /// credentials in `extra_headers` and `None` needs none.
    pub fn requires_token(&self) -> bool {
        matches!(self, AuthMode::ApiKey | AuthMode::BearerToken)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderProfile {
    pub id: String,
    pub name: String,
    pub kind: ProviderKind,
    pub auth_mode: AuthMode,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub available_models: Vec<String>,
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub extra_headers: BTreeMap<String, String>,
    /// Output token cap sent to providers that require one (Anthropic). `None` uses the
    /// built-in default ([`DEFAULT_MAX_OUTPUT_TOKENS`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,
}

/// Default output cap for providers that require `max_tokens` (Anthropic).
pub const DEFAULT_MAX_OUTPUT_TOKENS: u32 = 8192;

impl ProviderProfile {
    /// Returns `true` when this provider is ready to send requests (either it does not require
    /// an API key, such as Ollama, or a non-empty token is configured).
    pub fn is_configured(&self) -> bool {
        !self.auth_mode.requires_token() || !self.token.trim().is_empty()
    }

    pub fn is_loopback_endpoint(&self) -> bool {
        let Ok(url) = reqwest::Url::parse(self.base_url.trim()) else {
            return false;
        };
        matches!(url.scheme(), "http" | "https")
            && url.host_str().is_some_and(|host| {
                host.eq_ignore_ascii_case("localhost")
                    || host
                        .parse::<std::net::IpAddr>()
                        .is_ok_and(|address| address.is_loopback())
            })
    }

    /// Returns a safely masked preview of the stored API key for UI display.
    pub fn masked_token(&self) -> String {
        let t = self.token.trim();
        if t.is_empty() {
            return String::new();
        }
        let chars: Vec<char> = t.chars().collect();
        if chars.len() <= 8 {
            return "••••".to_string();
        }
        let head: String = chars[..4].iter().collect();
        let tail: String = chars[chars.len() - 4..].iter().collect();
        format!("{head}••••{tail}")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortalEntry {
    pub id: String,
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct TuiKeybinds {
    pub toggle_preview: String,
    pub swap_side: String,
    pub copy_section: String,
    pub search: String,
    pub command: String,
    pub help: String,
    pub focus_left: String,
    pub focus_right: String,
    pub new_chat: String,
}

impl Default for TuiKeybinds {
    fn default() -> Self {
        Self {
            toggle_preview: "p".into(),
            swap_side: "s".into(),
            copy_section: "y".into(),
            search: "/".into(),
            command: ":".into(),
            help: "?".into(),
            focus_left: "h".into(),
            focus_right: "l".into(),
            new_chat: "Ctrl+n".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub toggle_hotkey: String,
    pub tui_toggle_hotkey: String,
    pub default_view: String,
    pub active_provider_id: String,
    pub active_portal_id: String,
    pub linux_quick_mode: bool,
    pub agent_mode: bool,
    pub web_search_enabled: bool,
    pub auto_failover: bool,
    pub failover_provider_order: Vec<String>,
    pub smart_context: bool,
    pub workspace_context: bool,
    pub adaptive_profile: bool,
    pub hide_on_escape: bool,
    pub theme_mode: String,
    pub gui_zoom_percent: u16,
    pub route_agent_tasks_to_local: bool,
    pub local_agent_provider_id: String,
    pub use_ocria_for_attachments: bool,
    pub use_os_keyring: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mcp_servers: Vec<crate::mcp::McpServerConfig>,
    pub tui_preview_side: String,
    pub tui_pane_ratios: [u16; 3],
    pub tui_keybinds: TuiKeybinds,
    pub custom_system_prompt: String,
    pub telemetry_enabled: bool,
    pub telemetry_install_id: String,
    pub telemetry_endpoint: String,
    pub sync_enabled: bool,
    pub sync_endpoint: String,
    pub sync_username: String,
    pub sync_user_id: String,
    pub sync_kdf_salt_b64: String,
    pub sync_access_token: String,
    pub sync_key_b64: String,
    pub sync_cursor: i64,
    pub providers: Vec<ProviderProfile>,
    pub portals: Vec<PortalEntry>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            toggle_hotkey: DEFAULT_TOGGLE_HOTKEY.to_string(),
            tui_toggle_hotkey: DEFAULT_TUI_TOGGLE_HOTKEY.to_string(),
            default_view: "native".to_string(),
            active_provider_id: "openai".to_string(),
            active_portal_id: "chatgpt".to_string(),
            linux_quick_mode: true,
            agent_mode: false,
            web_search_enabled: true,
            auto_failover: false,
            failover_provider_order: Vec::new(),
            smart_context: true,
            workspace_context: true,
            adaptive_profile: true,
            hide_on_escape: false,
            theme_mode: "system".to_string(),
            gui_zoom_percent: 100,
            route_agent_tasks_to_local: false,
            local_agent_provider_id: "ollama".to_string(),
            use_ocria_for_attachments: false,
            use_os_keyring: false,
            mcp_servers: Vec::new(),
            tui_preview_side: "right".to_string(),
            tui_pane_ratios: [20, 60, 20],
            tui_keybinds: TuiKeybinds::default(),
            custom_system_prompt: String::new(),
            telemetry_enabled: true,
            telemetry_install_id: String::new(),
            telemetry_endpoint: crate::telemetry::DEFAULT_TELEMETRY_ENDPOINT.to_string(),
            sync_enabled: false,
            sync_endpoint: crate::telemetry::DEFAULT_TELEMETRY_ENDPOINT.to_string(),
            sync_username: String::new(),
            sync_user_id: String::new(),
            sync_kdf_salt_b64: String::new(),
            sync_access_token: String::new(),
            sync_key_b64: String::new(),
            sync_cursor: 0,
            providers: default_providers(),
            portals: default_portals(),
        }
    }
}

/// Fallback model IDs, used for the seeded providers and for a provider whose `model` is blank.
/// "Fetch models" in Settings replaces them with the provider's live list.
pub const DEFAULT_ANTHROPIC_MODEL: &str = "claude-haiku-4-5";
pub const DEFAULT_GEMINI_MODEL: &str = "gemini-2.5-flash";
pub const DEFAULT_OPENAI_MODEL: &str = "gpt-4o-mini";

pub fn default_providers() -> Vec<ProviderProfile> {
    let mk = |id: &str,
              name: &str,
              kind: ProviderKind,
              auth_mode: AuthMode,
              base_url: &str,
              model: &str| ProviderProfile {
        id: id.into(),
        name: name.into(),
        kind,
        auth_mode,
        base_url: base_url.into(),
        model: model.into(),
        available_models: Vec::new(),
        token: String::new(),
        extra_headers: BTreeMap::new(),
        max_output_tokens: None,
    };
    vec![
        mk(
            "openai",
            "OpenAI",
            ProviderKind::OpenAiCompatible,
            AuthMode::ApiKey,
            "https://api.openai.com/v1",
            DEFAULT_OPENAI_MODEL,
        ),
        mk(
            "anthropic",
            "Claude (Anthropic)",
            ProviderKind::Anthropic,
            AuthMode::ApiKey,
            "https://api.anthropic.com/v1",
            DEFAULT_ANTHROPIC_MODEL,
        ),
        mk(
            "gemini",
            "Google Gemini",
            ProviderKind::Gemini,
            AuthMode::ApiKey,
            "https://generativelanguage.googleapis.com/v1beta",
            DEFAULT_GEMINI_MODEL,
        ),
        mk(
            "deepseek",
            "DeepSeek",
            ProviderKind::OpenAiCompatible,
            AuthMode::ApiKey,
            "https://api.deepseek.com/v1",
            "deepseek-chat",
        ),
        mk(
            "groq",
            "Groq",
            ProviderKind::OpenAiCompatible,
            AuthMode::ApiKey,
            "https://api.groq.com/openai/v1",
            "llama-3.1-8b-instant",
        ),
        mk(
            "openrouter",
            "OpenRouter",
            ProviderKind::OpenAiCompatible,
            AuthMode::ApiKey,
            "https://openrouter.ai/api/v1",
            "openrouter/free",
        ),
        mk(
            "ollama",
            "Ollama (Local)",
            ProviderKind::OpenAiCompatible,
            AuthMode::None,
            "http://127.0.0.1:11434/v1",
            "llama3.2",
        ),
        mk(
            "custom_bearer",
            "Custom Bearer / Token Endpoint",
            ProviderKind::OpenAiCompatible,
            AuthMode::BearerToken,
            "https://api.openai.com/v1",
            DEFAULT_OPENAI_MODEL,
        ),
    ]
}

pub fn default_portals() -> Vec<PortalEntry> {
    vec![
        PortalEntry {
            id: "chatgpt".into(),
            name: "ChatGPT".into(),
            url: "https://chatgpt.com".into(),
        },
        PortalEntry {
            id: "claude".into(),
            name: "Claude".into(),
            url: "https://claude.ai".into(),
        },
        PortalEntry {
            id: "copilot".into(),
            name: "Copilot".into(),
            url: "https://copilot.microsoft.com".into(),
        },
        PortalEntry {
            id: "gemini".into(),
            name: "Gemini".into(),
            url: "https://gemini.google.com".into(),
        },
        PortalEntry {
            id: "deepseek".into(),
            name: "DeepSeek".into(),
            url: "https://chat.deepseek.com".into(),
        },
    ]
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("hyprpilot")
}

pub fn data_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("hyprpilot")
}

pub fn state_dir() -> PathBuf {
    dirs::state_dir().unwrap_or_else(data_dir).join("hyprpilot")
}

/// Returns the OS-appropriate default directory for `hyprpilotd` rotating logs.
pub fn daemon_log_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        dirs::home_dir()
            .unwrap_or_else(state_dir)
            .join("Library")
            .join("Logs")
            .join("HyprPilot")
    }
    #[cfg(target_os = "windows")]
    {
        dirs::data_local_dir()
            .unwrap_or_else(state_dir)
            .join("HyprPilot")
            .join("Logs")
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        state_dir().join("logs")
    }
}

pub fn socket_path() -> PathBuf {
    dirs::runtime_dir()
        .unwrap_or_else(state_dir)
        .join("hyprpilot.sock")
}

pub fn tui_socket_path() -> PathBuf {
    dirs::runtime_dir()
        .unwrap_or_else(state_dir)
        .join("hyprpilot-tui.sock")
}

pub fn daemon_socket_path() -> PathBuf {
    dirs::runtime_dir()
        .unwrap_or_else(state_dir)
        .join("hyprpilotd.sock")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.toml")
}

pub fn tui_config_path() -> PathBuf {
    config_dir().join("tui.toml")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TuiConfig {
    pub preview_side: String,
    pub auto_preview_md: bool,
    pub zen_mode: bool,
    pub pane_ratios: [u16; 3],
    pub start_mode: String,
    pub show_tips: bool,
    pub keybinds: TuiKeybinds,
    /// Named layout presets (`:layout save <name>` / `:layout load <name>`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub layouts: BTreeMap<String, LayoutPreset>,
}

/// A saved TUI arrangement: pane split, preview side and Zen mode.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LayoutPreset {
    pub pane_ratios: [u16; 3],
    pub preview_side: String,
    pub zen_mode: bool,
}

impl TuiConfig {
    /// Lower-cased, trimmed preset name; `None` when empty or not `[a-z0-9_-]`.
    pub fn normalize_layout_name(name: &str) -> Option<String> {
        let n = name.trim().to_ascii_lowercase();
        (!n.is_empty()
            && n.len() <= 32
            && n.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .then_some(n)
    }

    pub fn current_layout(&self) -> LayoutPreset {
        LayoutPreset {
            pane_ratios: self.pane_ratios,
            preview_side: self.preview_side.clone(),
            zen_mode: self.zen_mode,
        }
    }

    pub fn apply_layout(&mut self, preset: &LayoutPreset) {
        let r = preset.pane_ratios;
        if r.iter().sum::<u16>() == 100 && r.iter().all(|&n| n >= 10) {
            self.pane_ratios = r;
        }
        self.preview_side = if preset.preview_side.eq_ignore_ascii_case("left") {
            "left".into()
        } else {
            "right".into()
        };
        self.zen_mode = preset.zen_mode;
    }
}

impl Default for TuiConfig {
    fn default() -> Self {
        Self {
            preview_side: "right".to_string(),
            auto_preview_md: true,
            zen_mode: true,
            pane_ratios: [20, 60, 20],
            start_mode: "insert".to_string(),
            show_tips: false,
            keybinds: TuiKeybinds::default(),
            layouts: BTreeMap::new(),
        }
    }
}

impl TuiConfig {
    pub fn load() -> Result<Self> {
        let path = tui_config_path();
        if !path.exists() {
            // Seed from existing AppConfig TUI fields if present so upgrades are seamless
            let mut cfg = Self::default();
            if let Ok(app_cfg) = AppConfig::load() {
                cfg.preview_side = app_cfg.tui_preview_side;
                cfg.pane_ratios = app_cfg.tui_pane_ratios;
                cfg.keybinds = app_cfg.tui_keybinds;
            }
            let _ = cfg.save();
            return Ok(cfg);
        }
        let raw = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let cfg: TuiConfig =
            toml::from_str(&raw).with_context(|| format!("failed to parse {}", path.display()))?;
        if !raw.contains("zen_mode") || !raw.contains("start_mode") || !raw.contains("show_tips") {
            let _ = cfg.save();
        }
        Ok(cfg)
    }

    /// Loads `tui.toml`, or falls back to defaults after backing up an unreadable file.
    ///
    /// See [`AppConfig::load_or_recover`] for why the broken file is preserved.
    pub fn load_or_recover() -> Self {
        match Self::load() {
            Ok(cfg) => cfg,
            Err(err) => {
                backup_unloadable_config(&tui_config_path(), &err);
                Self::default()
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = tui_config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let raw = toml::to_string_pretty(self)?;
        write_atomic_file(&path, &raw, false)
    }
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let path = config_path();
        if !path.exists() {
            let cfg = Self::default();
            cfg.save()?;
            return Ok(cfg);
        }
        let raw = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let mut cfg: AppConfig =
            toml::from_str(&raw).with_context(|| format!("failed to parse {}", path.display()))?;
        let mut dirty = false;
        if cfg.telemetry_enabled && !crate::telemetry::is_valid_uuid_v4(&cfg.telemetry_install_id) {
            cfg.ensure_telemetry_install_id();
            dirty = true;
        }
        if cfg.telemetry_endpoint.trim().is_empty() {
            cfg.telemetry_endpoint = crate::telemetry::DEFAULT_TELEMETRY_ENDPOINT.to_string();
            dirty = true;
        }
        if dirty && !cfg!(test) {
            let _ = cfg.save();
        }
        if cfg.providers.is_empty() {
            cfg.providers = default_providers();
        }
        if cfg.portals.is_empty() {
            cfg.portals = default_portals();
        }
        if cfg.toggle_hotkey.trim().is_empty() {
            cfg.toggle_hotkey = DEFAULT_TOGGLE_HOTKEY.to_string();
        }
        if cfg.tui_toggle_hotkey.trim().is_empty() {
            cfg.tui_toggle_hotkey = DEFAULT_TUI_TOGGLE_HOTKEY.to_string();
        }
        for p in &mut cfg.providers {
            if p.model.trim().is_empty() {
                p.model = match p.kind {
                    ProviderKind::Gemini => DEFAULT_GEMINI_MODEL.to_string(),
                    ProviderKind::Anthropic => DEFAULT_ANTHROPIC_MODEL.to_string(),
                    ProviderKind::OpenAiCompatible => DEFAULT_OPENAI_MODEL.to_string(),
                };
            }
        }
        if !cfg!(test) {
            let needs_hydration = cfg
                .providers
                .iter()
                .any(|p| crate::platform::keyring::is_keyring_sentinel(&p.token))
                || crate::platform::keyring::is_keyring_sentinel(&cfg.sync_key_b64)
                || crate::platform::keyring::is_keyring_sentinel(&cfg.sync_access_token);
            if needs_hydration {
                cfg.hydrate_secrets_with(crate::platform::keyring::load_secret);
            }
        }
        Ok(cfg)
    }

    /// Returns a copy of `self` with secrets moved to `store` and replaced by `@keyring`
    /// when `use_os_keyring` is enabled. Any secret whose `store` call fails stays intact
    /// in the returned copy so credentials are never lost.
    pub fn dehydrate_secrets_with<F>(&self, mut store: F) -> AppConfig
    where
        F: FnMut(&str, &str) -> Result<()>,
    {
        let mut out = self.clone();
        if !out.use_os_keyring {
            return out;
        }
        for p in &mut out.providers {
            let raw = p.token.trim();
            if !raw.is_empty() && !crate::platform::keyring::is_keyring_sentinel(raw) {
                let acct = format!("provider:{}", p.id);
                if store(&acct, raw).is_ok() {
                    p.token = crate::platform::keyring::KEYRING_SENTINEL.to_string();
                }
            }
        }
        let sync_key = out.sync_key_b64.trim().to_string();
        if !sync_key.is_empty() && !crate::platform::keyring::is_keyring_sentinel(&sync_key) {
            if store("sync:master_key", &sync_key).is_ok() {
                out.sync_key_b64 = crate::platform::keyring::KEYRING_SENTINEL.to_string();
            }
        }
        let sync_tok = out.sync_access_token.trim().to_string();
        if !sync_tok.is_empty() && !crate::platform::keyring::is_keyring_sentinel(&sync_tok) {
            if store("sync:access_token", &sync_tok).is_ok() {
                out.sync_access_token = crate::platform::keyring::KEYRING_SENTINEL.to_string();
            }
        }
        out
    }

    /// Restores any `@keyring` sentinel fields from `load`, clearing unresolved sentinels to `""`.
    pub fn hydrate_secrets_with<F>(&mut self, mut load: F)
    where
        F: FnMut(&str) -> Result<Option<String>>,
    {
        for p in &mut self.providers {
            if crate::platform::keyring::is_keyring_sentinel(&p.token) {
                let acct = format!("provider:{}", p.id);
                p.token = load(&acct).ok().flatten().unwrap_or_default();
            }
        }
        if crate::platform::keyring::is_keyring_sentinel(&self.sync_key_b64) {
            self.sync_key_b64 = load("sync:master_key").ok().flatten().unwrap_or_default();
        }
        if crate::platform::keyring::is_keyring_sentinel(&self.sync_access_token) {
            self.sync_access_token = load("sync:access_token")
                .ok()
                .flatten()
                .unwrap_or_default();
        }
    }

    /// Loads `config.toml`, or falls back to defaults after backing up an unreadable file.
    ///
    /// A plain `load().unwrap_or_default()` is dangerous: the next `save()` (model switch,
    /// portal switch, quick-mode toggle) would overwrite the user's providers and API tokens
    /// with defaults. This copies the broken file to `config.toml.broken-<unix-secs>` (mode
    /// `0o600`) first, so nothing is lost and the user can fix and restore it.
    pub fn load_or_recover() -> Self {
        match Self::load() {
            Ok(cfg) => cfg,
            Err(err) => {
                backup_unloadable_config(&config_path(), &err);
                Self::default()
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        let dir = config_dir();
        fs::create_dir_all(&dir)?;
        let path = config_path();
        let to_write = if self.use_os_keyring && !cfg!(test) {
            self.dehydrate_secrets_with(crate::platform::keyring::store_secret)
        } else {
            self.clone()
        };
        let body = toml::to_string_pretty(&to_write)?;
        write_private_file(&path, &body)
    }

    pub fn active_provider(&self) -> Option<&ProviderProfile> {
        self.providers
            .iter()
            .find(|p| p.id == self.active_provider_id)
            .or_else(|| self.providers.first())
    }

    pub fn effective_system_prompt(&self) -> Option<String> {
        crate::context::build_system_prompt(self, crate::context::detect_environment(), None)
    }

    /// Ensures `telemetry_install_id` holds a valid random UUIDv4 and returns it.
    pub fn ensure_telemetry_install_id(&mut self) -> &str {
        if !crate::telemetry::is_valid_uuid_v4(&self.telemetry_install_id) {
            self.telemetry_install_id = crate::telemetry::generate_uuid_v4();
        }
        &self.telemetry_install_id
    }
}

/// Copies a config file that failed to load to `<name>.broken-<unix-secs>` before defaults
/// are used, so a later save cannot destroy the only copy of the user's settings.
fn backup_unloadable_config(path: &Path, err: &anyhow::Error) {
    if !path.exists() {
        eprintln!("hyprpilot: could not load {}: {err:#}", path.display());
        return;
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut backup = path.as_os_str().to_owned();
    backup.push(format!(".broken-{stamp}"));
    let backup = PathBuf::from(backup);
    if backup.exists() {
        // Another HyprPilot process already preserved this broken file within the same second.
        return;
    }
    match fs::copy(path, &backup) {
        Ok(_) => {
            crate::platform::fs::set_private_file_perms(&backup);
            eprintln!(
                "hyprpilot: could not load {} ({err:#}); using defaults. \
                 The original was preserved at {}",
                path.display(),
                backup.display()
            );
        }
        Err(copy_err) => eprintln!(
            "hyprpilot: could not load {} ({err:#}) and failed to back it up: {copy_err}",
            path.display()
        ),
    }
}

fn write_atomic_file(path: &Path, contents: &str, private: bool) -> Result<()> {
    use std::io::Write;
    let parent = path
        .parent()
        .context("config path has no parent directory")?;
    fs::create_dir_all(parent)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_name = format!(
        ".{}.tmp.{}.{}",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("cfg"),
        std::process::id(),
        stamp
    );
    let tmp_path = parent.join(tmp_name);
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        if private {
            opts.mode(0o600);
        } else {
            opts.mode(0o644);
        }
    }
    let mut file = opts
        .open(&tmp_path)
        .with_context(|| format!("failed to create temp file {}", tmp_path.display()))?;
    file.write_all(contents.as_bytes())?;
    let _ = file.sync_all();
    drop(file);
    if private {
        crate::platform::fs::set_private_file_perms(&tmp_path);
    }
    fs::rename(&tmp_path, path)
        .with_context(|| format!("failed to atomically replace {}", path.display()))?;
    Ok(())
}

pub fn write_private_file(path: &Path, contents: &str) -> Result<()> {
    write_atomic_file(path, contents, true)
}

/// Normalizes a user hotkey like "Alt + Space" or "SUPER+SHIFT+A" into
/// (ML4W Lua format, standard Hyprland conf format).
pub fn format_hyprland_hotkey(raw: &str) -> (String, String) {
    let cleaned = raw.trim();
    let parts: Vec<String> = cleaned
        .split(|c: char| c == '+' || c == ',' || c.is_whitespace())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_uppercase())
        .collect();

    if parts.is_empty() {
        return ("ALT + SPACE".to_string(), "ALT, SPACE".to_string());
    }
    if parts.len() == 1 {
        let key = &parts[0];
        return (key.clone(), format!(", {key}"));
    }

    let lua_fmt = parts.join(" + ");
    let (mods, key) = parts.split_at(parts.len() - 1);
    let conf_fmt = format!("{}, {}", mods.join(" "), key[0]);
    (lua_fmt, conf_fmt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_presets_validate_names_and_ratios() {
        assert_eq!(
            TuiConfig::normalize_layout_name(" Focus_1 ").as_deref(),
            Some("focus_1")
        );
        assert_eq!(TuiConfig::normalize_layout_name("bad name"), None);
        assert_eq!(TuiConfig::normalize_layout_name(""), None);
        let mut cfg = TuiConfig::default();
        let saved = cfg.current_layout();
        cfg.apply_layout(&LayoutPreset {
            pane_ratios: [5, 90, 5],
            preview_side: "LEFT".into(),
            zen_mode: false,
        });
        assert_eq!(
            cfg.pane_ratios, saved.pane_ratios,
            "invalid ratios are ignored"
        );
        assert_eq!(cfg.preview_side, "left");
        assert!(!cfg.zen_mode);
        let raw = toml::to_string_pretty(&cfg).unwrap();
        assert!(
            !raw.contains("layouts"),
            "empty preset table is not written"
        );
    }

    #[test]
    fn hotkey_formatting_handles_common_variants() {
        assert_eq!(
            format_hyprland_hotkey("alt + space"),
            ("ALT + SPACE".to_string(), "ALT, SPACE".to_string())
        );
        assert_eq!(
            format_hyprland_hotkey("SUPER SHIFT A"),
            (
                "SUPER + SHIFT + A".to_string(),
                "SUPER SHIFT, A".to_string()
            )
        );
        assert_eq!(
            format_hyprland_hotkey("Ctrl,Return"),
            ("CTRL + RETURN".to_string(), "CTRL, RETURN".to_string())
        );
        assert_eq!(
            format_hyprland_hotkey(""),
            ("ALT + SPACE".to_string(), "ALT, SPACE".to_string())
        );
    }

    #[test]
    fn older_app_config_defaults_gui_zoom_to_one_hundred_percent() {
        let cfg: AppConfig = toml::from_str("").unwrap();
        assert_eq!(cfg.gui_zoom_percent, 100);
        assert!(!cfg.route_agent_tasks_to_local);
        assert_eq!(cfg.local_agent_provider_id, "ollama");
        assert!(!cfg.use_ocria_for_attachments);
    }

    #[test]
    fn local_provider_endpoint_must_be_loopback() {
        let mut provider = default_providers()
            .into_iter()
            .find(|p| p.id == "ollama")
            .unwrap();
        assert!(provider.is_loopback_endpoint());
        provider.base_url = "http://192.168.1.12:11434/v1".into();
        assert!(!provider.is_loopback_endpoint());
        provider.base_url = "not a URL".into();
        assert!(!provider.is_loopback_endpoint());
    }

    #[test]
    fn unloadable_config_is_backed_up_privately_before_defaults_are_used() {
        let dir =
            std::env::temp_dir().join(format!("hyprpilot-cfg-backup-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        let broken = "active_provider_id = \"mine\"\n[[providers]\nid = oops";
        fs::write(&path, broken).unwrap();

        backup_unloadable_config(&path, &anyhow::anyhow!("parse failure"));

        let backups: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("config.toml.broken-")
            })
            .collect();
        assert_eq!(backups.len(), 1, "exactly one backup should be written");
        let backup_path = backups[0].path();
        assert_eq!(fs::read_to_string(&backup_path).unwrap(), broken);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&backup_path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        // The original is left untouched for the caller.
        assert_eq!(fs::read_to_string(&path).unwrap(), broken);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn keyring_dehydrate_and_hydrate_preserve_secrets_safely() {
        use std::collections::HashMap;

        let mut cfg = AppConfig::default();
        cfg.use_os_keyring = false;
        cfg.providers[0].token = "sk-openai-secret".into();
        cfg.providers[1].token = "sk-anthropic-secret".into();
        cfg.sync_key_b64 = "sync-key-b64".into();
        cfg.sync_access_token = "sync-tok-123".into();

        // Disabled keyring leaves tokens untouched.
        let untouched = cfg.dehydrate_secrets_with(|_, _| Ok(()));
        assert_eq!(untouched.providers[0].token, "sk-openai-secret");

        // Enabled keyring moves secrets, keeping plaintext when store() fails.
        cfg.use_os_keyring = true;
        let mut vault: HashMap<String, String> = HashMap::new();
        let mut dehydrated = cfg.dehydrate_secrets_with(|acct, val| {
            if acct == "provider:anthropic" {
                anyhow::bail!("keyring unavailable");
            }
            vault.insert(acct.to_string(), val.to_string());
            Ok(())
        });
        assert_eq!(dehydrated.providers[0].token, "@keyring");
        assert_eq!(dehydrated.providers[1].token, "sk-anthropic-secret");
        assert_eq!(dehydrated.sync_key_b64, "@keyring");
        assert_eq!(dehydrated.sync_access_token, "@keyring");

        // Missing entry clears sentinel to "" instead of leaking "@keyring".
        vault.remove("sync:access_token");
        dehydrated.hydrate_secrets_with(|acct| Ok(vault.get(acct).cloned()));
        assert_eq!(dehydrated.providers[0].token, "sk-openai-secret");
        assert_eq!(dehydrated.providers[1].token, "sk-anthropic-secret");
        assert_eq!(dehydrated.sync_key_b64, "sync-key-b64");
        assert_eq!(dehydrated.sync_access_token, "");
    }
}

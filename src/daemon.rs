//! Shared multi-chat session daemon (`hyprpilotd`) and client connector.
//!
//! Owns [`HistoryDb`], [`AppConfig`], [`TuiConfig`], per-client viewports, and concurrent
//! per-conversation Tokio streaming tasks. See [`crate::manual::daemon_and_ipc`] for wire schemas
//! and sequence diagrams.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::sync::{mpsc, oneshot};

use crate::ai::models::fetch_available_models;
use crate::ai::{
    AiMessage, ResponseStats, StreamEvent, ToolStreamPolicy, build_http_client,
    stream_chat_with_tools,
};
use crate::platform::ipc::{LocalListener, LocalStream};
use crate::storage::config::{AppConfig, TuiConfig, TuiKeybinds, daemon_socket_path};
use crate::storage::db::{ChatMessage, ConversationSummary, HistoryDb, derive_title_from_prompt};

pub const BUILD_ID: &str = env!("HYPRPILOT_BUILD_ID");

/// How often `hyprpilotd` ships queued anonymous telemetry (in addition to the flush after each reply).
pub const TELEMETRY_FLUSH_INTERVAL_SECS: u64 = 120;
const AGENT_PROMPT_TIMEOUT_SECS: u64 = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientKind {
    Gui,
    Tui,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireMessage {
    pub role: String,
    pub content: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub stats: Option<ResponseStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireConversation {
    pub id: i64,
    pub title: String,
    pub model: String,
    /// Last activity time (RFC 3339, UTC) used to group chats by recency in the sidebar.
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub is_branch: bool,
}

impl From<ConversationSummary> for WireConversation {
    fn from(c: ConversationSummary) -> Self {
        let is_branch = c.parent_conversation_id.is_some() || c.title.ends_with(" (branch)");
        Self {
            id: c.id,
            title: c.title,
            model: c.model,
            updated_at: c.updated_at,
            pinned: c.pinned,
            is_branch,
        }
    }
}

/// Converts stored messages into wire messages, decoding per-response stats.
pub fn wire_messages_from_db(msgs: Vec<ChatMessage>) -> Vec<WireMessage> {
    msgs.into_iter()
        .map(|m| {
            let stats = m
                .stats_json
                .as_deref()
                .and_then(|s| serde_json::from_str::<ResponseStats>(s).ok());
            WireMessage {
                role: m.role,
                content: m.content,
                model: m.model,
                stats,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveStreamSummary {
    pub conversation_id: i64,
    pub title: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalState {
    pub active_provider_id: String,
    pub provider_name: String,
    pub provider_kind: String,
    pub provider_auth: String,
    pub provider_base_url: String,
    pub model: String,
    pub linux_quick_mode: bool,
    #[serde(default)]
    pub agent_mode: bool,
    #[serde(default = "default_true_flag")]
    pub web_search_enabled: bool,
    #[serde(default)]
    pub auto_failover: bool,
    #[serde(default)]
    pub failover_provider_order: Vec<String>,
    #[serde(default = "default_true_flag")]
    pub smart_context: bool,
    #[serde(default = "default_true_flag")]
    pub workspace_context: bool,
    #[serde(default = "default_true_flag")]
    pub adaptive_profile: bool,
    #[serde(default)]
    pub user_profile_summary: String,
    #[serde(default)]
    pub user_profile_notes: String,
    #[serde(default)]
    pub use_os_keyring: bool,
    #[serde(default)]
    pub mcp_servers_count: usize,
    #[serde(default)]
    pub mcp_tools_count: usize,
    #[serde(default)]
    pub pending_agent_prompt: Option<crate::agent::AgentPromptRequest>,
    pub providers: Vec<(String, String, String)>,
    pub models: Vec<String>,
    pub tui_config: TuiConfig,
    pub history: Vec<WireConversation>,
    #[serde(default)]
    pub active_streams: Vec<ActiveStreamSummary>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationView {
    pub conversation_id: Option<i64>,
    pub title: String,
    pub messages: Vec<WireMessage>,
    pub streaming: bool,
    pub streaming_model: Option<String>,
    pub streaming_reply: String,
    #[serde(default)]
    pub tool_trace: Vec<crate::agent::ToolTraceNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum DaemonCmd {
    Handshake {
        build_id: String,
        client_kind: ClientKind,
    },
    GetState,
    SelectConversation {
        conversation_id: Option<i64>,
    },
    SendPrompt {
        conversation_id: Option<i64>,
        prompt: String,
        #[serde(default)]
        cwd: Option<String>,
    },
    RegenerateLast {
        conversation_id: i64,
    },
    StopStream {
        conversation_id: i64,
    },
    /// Edit an earlier prompt: copy the first `keep_messages` messages of `conversation_id`
    /// into a new branch chat, switch the sender to it, and send `prompt` there.
    BranchFrom {
        conversation_id: i64,
        keep_messages: usize,
        prompt: String,
        #[serde(default)]
        cwd: Option<String>,
    },
    DeleteConversation {
        conversation_id: i64,
    },
    SearchConversations {
        query: String,
        #[serde(default = "default_search_limit")]
        limit: usize,
        #[serde(default)]
        offset: usize,
    },
    RenameConversation {
        conversation_id: i64,
        title: String,
    },
    SetConversationPinned {
        conversation_id: i64,
        pinned: bool,
    },
    SelectProvider {
        id: String,
    },
    SelectModel {
        model: String,
    },
    FetchModels,
    ToggleLinuxQuick,
    SetLinuxQuick {
        enabled: bool,
    },
    ToggleAgentMode,
    SetAgentMode {
        enabled: bool,
    },
    ToggleWebSearch,
    SetWebSearch {
        enabled: bool,
    },
    ToggleAutoFailover,
    SetAutoFailover {
        enabled: bool,
    },
    SetFailoverOrder {
        provider_ids: Vec<String>,
    },
    SetWorkspaceContext {
        enabled: bool,
    },
    SetAdaptiveProfile {
        enabled: bool,
    },
    UpdateUserProfileNotes {
        notes: String,
    },
    SetUseOsKeyring {
        enabled: bool,
    },
    RefreshMcpTools,
    ToggleMcpServer {
        id: String,
    },
    AddMcpServer {
        server: crate::mcp::McpServerConfig,
    },
    RemoveMcpServer {
        id: String,
    },
    RefreshUserProfile,
    ClearUserProfile,
    RespondAgentPrompt {
        request_id: u64,
        approved: bool,
        #[serde(default)]
        secret: Option<String>,
    },
    SetActivePortal {
        id: String,
    },
    FetchModelsForProvider {
        id: String,
    },
    SetPreviewSide {
        side: String,
    },
    SetPaneRatios {
        ratios: [u16; 3],
    },
    UpdateKeybind {
        action: String,
        key: String,
    },
    ResetKeybinds,
    /// Save the current TUI pane split / preview side / Zen mode as a named preset.
    SaveLayout {
        name: String,
    },
    LoadLayout {
        name: String,
    },
    DeleteLayout {
        name: String,
    },
    ToggleAutoPreview,
    ToggleZenMode,
    ToggleStartMode,
    ToggleShowTips,
    ReloadConfig,
    RecordTelemetry {
        event: String,
        #[serde(default)]
        props: BTreeMap<String, String>,
    },
    FlushTelemetry,
    SyncNow,
    /// Ask the daemon to exit. Without `force` (what build-mismatch clients, including
    /// pre-`v0.5.1` ones, send) it is honored only when no other client is connected and
    /// nothing is streaming, or the daemon binary was replaced on disk; otherwise it is
    /// ignored so a stale client cannot kill a daemon other windows are using.
    QuitDaemon {
        #[serde(default)]
        force: bool,
    },
}

impl DaemonCmd {
    /// Commands that change `config.toml` / `tui.toml` (prompt starts reload on their own).
    fn mutates_config(&self) -> bool {
        matches!(
            self,
            DaemonCmd::SelectProvider { .. }
                | DaemonCmd::SelectModel { .. }
                | DaemonCmd::ToggleLinuxQuick
                | DaemonCmd::SetLinuxQuick { .. }
                | DaemonCmd::ToggleAgentMode
                | DaemonCmd::SetAgentMode { .. }
                | DaemonCmd::ToggleWebSearch
                | DaemonCmd::SetWebSearch { .. }
                | DaemonCmd::ToggleAutoFailover
                | DaemonCmd::SetAutoFailover { .. }
                | DaemonCmd::SetFailoverOrder { .. }
                | DaemonCmd::SetWorkspaceContext { .. }
                | DaemonCmd::SetAdaptiveProfile { .. }
                | DaemonCmd::SetUseOsKeyring { .. }
                | DaemonCmd::ToggleMcpServer { .. }
                | DaemonCmd::AddMcpServer { .. }
                | DaemonCmd::RemoveMcpServer { .. }
                | DaemonCmd::SetActivePortal { .. }
                | DaemonCmd::SetPreviewSide { .. }
                | DaemonCmd::SetPaneRatios { .. }
                | DaemonCmd::UpdateKeybind { .. }
                | DaemonCmd::ResetKeybinds
                | DaemonCmd::SaveLayout { .. }
                | DaemonCmd::LoadLayout { .. }
                | DaemonCmd::DeleteLayout { .. }
                | DaemonCmd::ToggleAutoPreview
                | DaemonCmd::ToggleZenMode
                | DaemonCmd::ToggleStartMode
                | DaemonCmd::ToggleShowTips
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "ev", rename_all = "snake_case")]
pub enum DaemonEvent {
    Hello {
        build_id: String,
        /// Whether a client from a different build may replace this daemon: it is idle (no
        /// other clients, no streams) or its own binary was upgraded on disk. Daemons older than
        /// this field always allowed replacement, hence the `true` default.
        #[serde(default = "default_true")]
        replaceable: bool,
    },
    GlobalSnapshot(GlobalState),
    ConversationSync(ConversationView),
    StreamStarted {
        conversation_id: i64,
        title: String,
        model: String,
        user_prompt: String,
        regenerate: bool,
        auto_follow_idle: bool,
    },
    StreamDelta {
        conversation_id: i64,
        chunk: String,
    },
    StreamProviderSwitched {
        conversation_id: i64,
        provider_id: String,
        provider_name: String,
        model: String,
    },
    ToolTraceUpdated {
        conversation_id: i64,
        node: crate::agent::ToolTraceNode,
    },
    StreamFinished {
        conversation_id: i64,
        model: String,
        final_text: String,
        #[serde(default)]
        stats: Option<ResponseStats>,
        #[serde(default)]
        error: Option<String>,
    },
    ProfileUpdated {
        message: String,
        summary: String,
    },
    SearchResults {
        query: String,
        results: Vec<WireConversation>,
        has_more: bool,
        offset: usize,
    },
    Shutdown,
    Disconnected,
}

struct ActiveStream {
    conversation_id: i64,
    title: String,
    model: String,
    accumulated_reply: String,
    tool_trace: Vec<crate::agent::ToolTraceNode>,
    is_regenerate: bool,
    abort_tx: Option<oneshot::Sender<()>>,
}

struct ClientSlot {
    id: u64,
    tx: mpsc::UnboundedSender<DaemonEvent>,
    viewed_conversation_id: Option<i64>,
    kind: Option<ClientKind>,
}

struct DaemonCore {
    config: AppConfig,
    tui_config: TuiConfig,
    db: Option<HistoryDb>,
    active_streams: HashMap<i64, ActiveStream>,
    status: String,
    clients: Vec<ClientSlot>,
    next_client_id: u64,
    next_agent_prompt_id: u64,
    last_tui_conversation_id: Option<i64>,
    pending_agent_prompts: Vec<(
        crate::agent::AgentPromptRequest,
        oneshot::Sender<(bool, Option<String>)>,
    )>,
    /// Read/write the real config files (false in unit tests).
    persist_config: bool,
    last_client_kind: Option<ClientKind>,
    telemetry: Arc<crate::telemetry::TelemetryClient>,
    user_profile: Option<crate::profile::UserProfile>,
    last_stream_finished_at: Option<std::time::Instant>,
    profile_refresh_in_flight: bool,
    provider_cooldowns: HashMap<String, std::time::Instant>,
    conversation_cwds: HashMap<i64, String>,
    mcp_tools: Vec<crate::mcp::McpToolInfo>,
    mcp_refresh_in_flight: bool,
}

impl DaemonCore {
    fn record_provider_cooldown(&mut self, provider_id: &str, retry_after_secs: Option<u64>) {
        let secs = retry_after_secs.unwrap_or(60).clamp(15, 300);
        self.provider_cooldowns.insert(
            provider_id.to_string(),
            std::time::Instant::now() + Duration::from_secs(secs),
        );
    }

    fn active_cooldown_ids(&mut self) -> std::collections::HashSet<String> {
        let now = std::time::Instant::now();
        self.provider_cooldowns.retain(|_, until| *until > now);
        self.provider_cooldowns.keys().cloned().collect()
    }
    fn update_tool_trace(&mut self, conversation_id: i64, node: crate::agent::ToolTraceNode) {
        let Some(stream) = self.active_streams.get_mut(&conversation_id) else {
            return;
        };
        if let Some(existing) = stream.tool_trace.iter_mut().find(|n| n.step == node.step) {
            *existing = node.clone();
        } else {
            stream.tool_trace.push(node.clone());
        }
        self.broadcast(DaemonEvent::ToolTraceUpdated {
            conversation_id,
            node,
        });
    }

    /// Re-reads `config.toml` and `tui.toml`; a file that fails to load keeps the in-memory copy.
    fn refresh_configs_from_disk(&mut self) {
        if !self.persist_config {
            return;
        }
        if let Ok(fresh) = AppConfig::load() {
            self.config = fresh;
        }
        if let Ok(fresh) = TuiConfig::load() {
            self.tui_config = fresh;
        }
        self.user_profile = crate::profile::UserProfile::load_if_present();
    }

    fn save_app_config(&self) {
        if self.persist_config {
            let _ = self.config.save();
        }
    }

    fn save_tui_config(&self) {
        if self.persist_config {
            let _ = self.tui_config.save();
        }
    }

    fn new(config: AppConfig, tui_config: TuiConfig, db: Option<HistoryDb>) -> Self {
        let persist_config = !cfg!(test);
        let mut config = config;
        if config.telemetry_enabled
            && !crate::telemetry::is_valid_uuid_v4(&config.telemetry_install_id)
        {
            config.ensure_telemetry_install_id();
            if persist_config {
                let _ = config.save();
            }
        }
        let status = if db.is_none() {
            "Warning: failed to open history database — chats will not persist".to_string()
        } else {
            "Ready — ask anything or press Ctrl+P / Ctrl+M".to_string()
        };
        Self {
            config,
            tui_config,
            db,
            active_streams: HashMap::new(),
            status,
            clients: Vec::new(),
            next_client_id: 1,
            next_agent_prompt_id: 1,
            last_tui_conversation_id: None,
            pending_agent_prompts: Vec::new(),
            // Unit tests drive a DaemonCore directly and must never touch the user's files.
            persist_config,
            last_client_kind: None,
            telemetry: Arc::new(crate::telemetry::TelemetryClient::new()),
            user_profile: if persist_config {
                crate::profile::UserProfile::load_if_present()
            } else {
                None
            },
            last_stream_finished_at: None,
            profile_refresh_in_flight: false,
            provider_cooldowns: HashMap::new(),
            conversation_cwds: HashMap::new(),
            mcp_tools: Vec::new(),
            mcp_refresh_in_flight: false,
        }
    }

    fn record_telemetry(&self, event: &str, props: BTreeMap<String, String>) {
        if self.config.telemetry_enabled {
            self.telemetry.record(true, event, props);
        }
    }

    fn telemetry_flush_target(
        &self,
    ) -> Option<(
        Arc<crate::telemetry::TelemetryClient>,
        String,
        String,
        &'static str,
    )> {
        if !self.config.telemetry_enabled {
            return None;
        }
        let endpoint = crate::telemetry::resolve_endpoint(&self.config.telemetry_endpoint)?;
        if !crate::telemetry::is_valid_uuid_v4(&self.config.telemetry_install_id) {
            return None;
        }
        let frontend = match self.last_client_kind {
            Some(ClientKind::Gui) => "gui",
            Some(ClientKind::Tui) => "tui",
            None => "daemon",
        };
        Some((
            Arc::clone(&self.telemetry),
            endpoint,
            self.config.telemetry_install_id.clone(),
            frontend,
        ))
    }

    fn global_state(&self) -> GlobalState {
        let (
            provider_id,
            provider_name,
            provider_kind,
            provider_auth,
            provider_base_url,
            model,
            models,
        ) = match self.config.active_provider() {
            Some(p) => {
                let mut list = p.available_models.clone();
                if list.is_empty() && !p.model.trim().is_empty() {
                    list.push(p.model.trim().to_string());
                } else if !p.model.trim().is_empty() && !list.iter().any(|m| m == p.model.trim()) {
                    list.insert(0, p.model.trim().to_string());
                }
                (
                    p.id.clone(),
                    p.name.clone(),
                    format!("{:?}", p.kind),
                    format!("{:?}", p.auth_mode),
                    p.base_url.clone(),
                    p.model.clone(),
                    list,
                )
            }
            None => (
                String::new(),
                "None".to_string(),
                "-".to_string(),
                "-".to_string(),
                "-".to_string(),
                "-".to_string(),
                Vec::new(),
            ),
        };
        let providers = self
            .config
            .providers
            .iter()
            .map(|p| (p.id.clone(), p.name.clone(), p.model.clone()))
            .collect();
        let history = self
            .db
            .as_ref()
            .and_then(|db| db.list_conversations("").ok())
            .unwrap_or_default()
            .into_iter()
            .map(WireConversation::from)
            .collect();
        let active_streams = self
            .active_streams
            .values()
            .map(|s| ActiveStreamSummary {
                conversation_id: s.conversation_id,
                title: s.title.clone(),
                model: s.model.clone(),
            })
            .collect();

        GlobalState {
            active_provider_id: provider_id,
            provider_name,
            provider_kind,
            provider_auth,
            provider_base_url,
            model,
            linux_quick_mode: self.config.linux_quick_mode,
            agent_mode: self.config.agent_mode,
            web_search_enabled: self.config.web_search_enabled,
            auto_failover: self.config.auto_failover,
            failover_provider_order: self.config.failover_provider_order.clone(),
            smart_context: self.config.smart_context,
            workspace_context: self.config.workspace_context,
            adaptive_profile: self.config.adaptive_profile,
            user_profile_summary: self
                .user_profile
                .as_ref()
                .map(|p| p.preview_line())
                .unwrap_or_default(),
            user_profile_notes: self
                .user_profile
                .as_ref()
                .map(|p| p.user_notes.clone())
                .unwrap_or_default(),
            use_os_keyring: self.config.use_os_keyring,
            mcp_servers_count: self.config.mcp_servers.len(),
            mcp_tools_count: self.mcp_tools.len(),
            pending_agent_prompt: self
                .pending_agent_prompts
                .first()
                .map(|(req, _)| req.clone()),
            providers,
            models,
            tui_config: self.tui_config.clone(),
            history,
            active_streams,
            status: self.status.clone(),
        }
    }

    fn conversation_view(&self, conversation_id: Option<i64>) -> ConversationView {
        let Some(cid) = conversation_id else {
            return ConversationView {
                conversation_id: None,
                title: "New chat".to_string(),
                messages: Vec::new(),
                streaming: false,
                streaming_model: None,
                streaming_reply: String::new(),
                tool_trace: Vec::new(),
            };
        };

        let title = self
            .active_streams
            .get(&cid)
            .map(|s| s.title.clone())
            .or_else(|| {
                self.db
                    .as_ref()
                    .and_then(|db| db.get_conversation(cid).ok().flatten())
                    .map(|c| c.title)
            })
            .unwrap_or_else(|| "Chat".to_string());

        let db_msgs = self
            .db
            .as_ref()
            .and_then(|db| db.get_messages(cid).ok())
            .unwrap_or_default();
        let messages = wire_messages_from_db(db_msgs);

        if let Some(stream) = self.active_streams.get(&cid) {
            ConversationView {
                conversation_id: Some(cid),
                title,
                messages,
                streaming: true,
                streaming_model: Some(stream.model.clone()),
                streaming_reply: stream.accumulated_reply.clone(),
                tool_trace: stream.tool_trace.clone(),
            }
        } else {
            ConversationView {
                conversation_id: Some(cid),
                title,
                messages,
                streaming: false,
                streaming_model: None,
                streaming_reply: String::new(),
                tool_trace: Vec::new(),
            }
        }
    }

    fn broadcast(&mut self, ev: DaemonEvent) {
        self.clients.retain(|c| c.tx.send(ev.clone()).is_ok());
    }

    fn broadcast_global(&mut self) {
        let gs = self.global_state();
        self.broadcast(DaemonEvent::GlobalSnapshot(gs));
    }

    fn send_to_client(&mut self, client_id: u64, ev: DaemonEvent) {
        let mut drop_client = false;
        if let Some(c) = self.clients.iter().find(|c| c.id == client_id) {
            if c.tx.send(ev).is_err() {
                drop_client = true;
            }
        }
        if drop_client {
            self.clients.retain(|c| c.id != client_id);
        }
    }

    fn set_client_view(&mut self, client_id: u64, conversation_id: Option<i64>) {
        let is_tui = if let Some(c) = self.clients.iter_mut().find(|c| c.id == client_id) {
            c.viewed_conversation_id = conversation_id;
            c.kind == Some(ClientKind::Tui)
        } else {
            false
        };
        if is_tui {
            self.last_tui_conversation_id = conversation_id;
        }
    }

    fn restore_client_view(&mut self, client_id: u64, kind: ClientKind) -> Option<i64> {
        let last_tui_conversation_id = self.last_tui_conversation_id;
        let c = self.clients.iter_mut().find(|c| c.id == client_id)?;
        c.kind = Some(kind);
        if kind == ClientKind::Tui && c.viewed_conversation_id.is_none() {
            c.viewed_conversation_id = last_tui_conversation_id;
        }
        let viewed = c.viewed_conversation_id;
        if kind == ClientKind::Tui && viewed.is_some() {
            self.last_tui_conversation_id = viewed;
        }
        viewed
    }
}

struct LockFileGuard {
    lock_path: PathBuf,
    sock_path: Option<PathBuf>,
}

impl Drop for LockFileGuard {
    fn drop(&mut self) {
        if let Some(ref s) = self.sock_path {
            let _ = fs::remove_file(s);
        }
        let _ = fs::remove_file(&self.lock_path);
    }
}

fn pid_is_alive(pid: u32) -> bool {
    #[cfg(target_os = "linux")]
    {
        Path::new(&format!("/proc/{pid}")).exists()
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }
    #[cfg(windows)]
    {
        Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .is_ok_and(|o| {
                let s = String::from_utf8_lossy(&o.stdout);
                s.contains(&pid.to_string())
            })
    }
}

fn try_acquire_pid_lock(lock_path: &Path) -> Result<bool> {
    if let Some(parent) = lock_path.parent() {
        fs::create_dir_all(parent)?;
    }
    for _ in 0..3 {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        match opts.open(lock_path) {
            Ok(mut f) => {
                let _ = write!(f, "{}", std::process::id());
                return Ok(true);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let stale = fs::read_to_string(lock_path)
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok())
                    .is_some_and(|pid| !pid_is_alive(pid));
                if stale {
                    let _ = fs::remove_file(lock_path);
                    continue;
                }
                return Ok(false);
            }
            Err(e) => return Err(e.into()),
        }
    }
    Ok(false)
}

fn ensure_private_dir(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    crate::platform::fs::set_private_dir_perms(dir);
    Ok(())
}

/// Whether an unforced [`DaemonCmd::QuitDaemon`] from `requester` may stop the daemon.
fn quit_allowed(core: &DaemonCore, requester: u64) -> bool {
    let others_connected = core.clients.iter().any(|c| c.id != requester);
    (!others_connected && core.active_streams.is_empty()) || daemon_binary_replaced()
}

fn trigger_daemon_shutdown(core: &Arc<Mutex<DaemonCore>>, shutdown: &Arc<AtomicBool>, sock: &Path) {
    if shutdown.swap(true, Ordering::SeqCst) {
        return;
    }
    {
        let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
        let conv_ids: Vec<i64> = guard.active_streams.keys().copied().collect();
        for cid in conv_ids {
            if let Some(stream) = guard.active_streams.get_mut(&cid) {
                if let Some(tx) = stream.abort_tx.take() {
                    let _ = tx.send(());
                }
            }
        }
        guard.broadcast(DaemonEvent::Shutdown);
        if let Some(ref db) = guard.db {
            db.checkpoint_wal();
        }
    }
    thread::sleep(Duration::from_millis(60));
    // Wake blocking listener.accept() immediately
    let _ = LocalStream::connect(sock);
}

pub fn run_daemon() -> Result<()> {
    crate::platform::process::isolate_daemon_process();
    let log_dir = crate::storage::config::daemon_log_dir();
    crate::logging::init_daemon_logger(log_dir.clone());

    let sock = daemon_socket_path();
    if let Some(parent) = sock.parent() {
        ensure_private_dir(parent)?;
    }
    let daemon_lock = sock.with_extension("daemon.lock");
    if !try_acquire_pid_lock(&daemon_lock)? {
        // Another live hyprpilotd owns the socket already; do not hijack it.
        return Ok(());
    }
    let _guard = LockFileGuard {
        lock_path: daemon_lock,
        sock_path: Some(sock.clone()),
    };
    crate::logging::log_info(
        "daemon",
        &format!(
            "hyprpilotd started (build={BUILD_ID}, log_dir={})",
            log_dir.display()
        ),
    );
    eprintln!(
        "[{}] hyprpilotd started (build {})",
        chrono::Utc::now().to_rfc3339(),
        BUILD_ID
    );

    let listener = LocalListener::bind(&sock)
        .with_context(|| format!("failed to bind shared daemon socket {}", sock.display()))?;

    daemon_binary_replaced(); // record this binary's identity at startup
    let config = AppConfig::load_or_recover();
    let tui_config = TuiConfig::load_or_recover();
    let db = HistoryDb::open_default().ok();
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?,
    );
    let http = build_http_client();

    let core = Arc::new(Mutex::new(DaemonCore::new(config, tui_config, db)));
    let shutdown = Arc::new(AtomicBool::new(false));
    maybe_trigger_daemon_fetch(&core, &runtime, &http);
    if core
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .config
        .mcp_servers
        .iter()
        .any(|s| s.enabled)
    {
        spawn_mcp_discovery(&core, &runtime, &http);
    }

    {
        let guard = core.lock().unwrap_or_else(|e| e.into_inner());
        if guard.config.telemetry_enabled {
            let mut props = BTreeMap::new();
            if let Some(p) = guard.config.active_provider() {
                props.insert("provider_kind".into(), format!("{:?}", p.kind));
                props.insert("model".into(), p.model.clone());
            }
            props.insert(
                "web_search".into(),
                guard.config.web_search_enabled.to_string(),
            );
            props.insert("agent_mode".into(), guard.config.agent_mode.to_string());
            guard.record_telemetry("session_start", props);
        }
    }

    // Best-effort initial flush (20s after boot) and periodic 2-minute flush for opt-out telemetry
    {
        let core_tel = Arc::clone(&core);
        let http_tel = http.clone();
        let shut_tel = Arc::clone(&shutdown);
        runtime.spawn(async move {
            tokio::time::sleep(Duration::from_secs(20)).await;
            loop {
                if shut_tel.load(Ordering::SeqCst) {
                    break;
                }
                let target = core_tel
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .telemetry_flush_target();
                if let Some((tel, ep, id, fe)) = target {
                    let _ = tel.flush(&http_tel, &ep, &id, fe).await;
                }
                tokio::time::sleep(Duration::from_secs(TELEMETRY_FLUSH_INTERVAL_SECS)).await;
            }
        });
    }

    // Periodic 6-hour log rotation, GZIP compression, and 30-day pruning
    {
        let shut_log = Arc::clone(&shutdown);
        runtime.spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(6 * 3600)).await;
                if shut_log.load(Ordering::SeqCst) {
                    break;
                }
                crate::logging::run_log_maintenance_now();
            }
        });
    }

    // Background idle adaptive user profile refresh (checks every 60s when idle)
    {
        let core_prof = Arc::clone(&core);
        let rt_prof = Arc::clone(&runtime);
        let http_prof = http.clone();
        let shut_prof = Arc::clone(&shutdown);
        runtime.spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(60)).await;
                if shut_prof.load(Ordering::SeqCst) {
                    break;
                }
                {
                    let mut g = core_prof.lock().unwrap_or_else(|e| e.into_inner());
                    g.refresh_configs_from_disk();
                }
                spawn_user_profile_refresh(&core_prof, &rt_prof, &http_prof, false);
            }
        });
    }

    // Periodic 10-minute Phase 2 E2EE cross-device sync (only when user is signed in)
    {
        let core_sync = Arc::clone(&core);
        let shut_sync = Arc::clone(&shutdown);
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(600));
                if shut_sync.load(Ordering::SeqCst) {
                    break;
                }
                let mut cfg_opt = {
                    let mut g = core_sync.lock().unwrap_or_else(|e| e.into_inner());
                    g.refresh_configs_from_disk();
                    if g.persist_config
                        && g.config.sync_enabled
                        && !g.config.sync_access_token.is_empty()
                    {
                        Some(g.config.clone())
                    } else {
                        None
                    }
                };
                if let Some(ref mut cfg) = cfg_opt {
                    if let Ok(db) = HistoryDb::open_default() {
                        if let Ok(rep) = crate::sync::sync_now_blocking(&db, cfg) {
                            let mut g = core_sync.lock().unwrap_or_else(|e| e.into_inner());
                            g.refresh_configs_from_disk();
                            if rep.pulled > 0 {
                                g.broadcast_global();
                            }
                        }
                    }
                }
            }
        });
    }

    // Handle SIGTERM / SIGINT cleanly so socket & WAL checkpoint on logout/kill
    #[cfg(unix)]
    {
        let core_sig = Arc::clone(&core);
        let shut_sig = Arc::clone(&shutdown);
        let sock_sig = sock.clone();
        runtime.spawn(async move {
            use tokio::signal::unix::{SignalKind, signal};
            let mut sigterm = signal(SignalKind::terminate()).ok();
            let mut sigint = signal(SignalKind::interrupt()).ok();
            tokio::select! {
                _ = async {
                    if let Some(ref mut s) = sigterm {
                        s.recv().await;
                    } else {
                        std::future::pending::<()>().await;
                    }
                } => {}
                _ = async {
                    if let Some(ref mut s) = sigint {
                        s.recv().await;
                    } else {
                        std::future::pending::<()>().await;
                    }
                } => {}
            }
            trigger_daemon_shutdown(&core_sig, &shut_sig, &sock_sig);
        });
    }

    #[cfg(not(unix))]
    {
        let core_sig = Arc::clone(&core);
        let shut_sig = Arc::clone(&shutdown);
        let sock_sig = sock.clone();
        runtime.spawn(async move {
            let _ = tokio::signal::ctrl_c().await;
            trigger_daemon_shutdown(&core_sig, &shut_sig, &sock_sig);
        });
    }

    while let Ok(stream) = listener.accept() {
        if shutdown.load(Ordering::SeqCst) {
            break;
        }
        let st = Arc::clone(&core);
        let rt = Arc::clone(&runtime);
        let client_http = http.clone();
        let sock_clone = sock.clone();
        let shut_clone = Arc::clone(&shutdown);
        thread::spawn(move || {
            let Ok(write_stream) = stream.try_clone() else {
                return;
            };
            let (tx, mut rx) = mpsc::unbounded_channel::<DaemonEvent>();
            let client_id = {
                let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                let cid = guard.next_client_id;
                guard.next_client_id += 1;
                // If exactly 1 active stream is already running, auto-attach newly connected client
                let auto_view = if guard.active_streams.len() == 1 {
                    guard.active_streams.keys().next().copied()
                } else {
                    None
                };
                let replaceable = (guard.clients.is_empty() && guard.active_streams.is_empty())
                    || daemon_binary_replaced();
                guard.clients.push(ClientSlot {
                    id: cid,
                    tx: tx.clone(),
                    viewed_conversation_id: auto_view,
                    kind: None,
                });
                // Lockstep handshake: send ONLY Hello until client replies with DaemonCmd::Handshake
                let _ = tx.send(DaemonEvent::Hello {
                    build_id: BUILD_ID.to_string(),
                    replaceable,
                });
                cid
            };

            let writer_handle = thread::spawn(move || {
                let mut w = write_stream;
                let _ = w.set_write_timeout(Some(Duration::from_secs(5)));
                while let Some(ev) = rx.blocking_recv() {
                    let is_shutdown = matches!(ev, DaemonEvent::Shutdown);
                    let Ok(mut line) = serde_json::to_string(&ev) else {
                        continue;
                    };
                    line.push('\n');
                    if let Err(err) = w.write_all(line.as_bytes()) {
                        crate::logging::log_warn(
                            "ipc",
                            &format!("client {client_id} write failed/timed out: {err}"),
                        );
                        break;
                    }
                    let _ = w.flush();
                    if is_shutdown {
                        break;
                    }
                }
            });

            let mut reader = BufReader::new(stream);
            let mut buf = String::new();
            while !shut_clone.load(Ordering::SeqCst) && reader.read_line(&mut buf).is_ok() {
                if buf.is_empty() {
                    break;
                }
                let trimmed = buf.trim();
                if let Ok(cmd) = serde_json::from_str::<DaemonCmd>(trimmed) {
                    if let DaemonCmd::QuitDaemon { force } = cmd {
                        let allowed = force || {
                            let guard = st.lock().unwrap_or_else(|e| e.into_inner());
                            quit_allowed(&guard, client_id)
                        };
                        if allowed {
                            trigger_daemon_shutdown(&st, &shut_clone, &sock_clone);
                            break;
                        }
                        buf.clear();
                        continue;
                    }
                    handle_daemon_cmd(&st, &rt, &client_http, client_id, cmd);
                }
                buf.clear();
            }
            {
                let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                guard.clients.retain(|c| c.id != client_id);
            }
            crate::logging::log_info("ipc", &format!("client {client_id} disconnected"));
            drop(writer_handle);
        });
    }

    let flush_target = {
        let guard = core.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref db) = guard.db {
            db.checkpoint_wal();
        }
        guard.telemetry_flush_target()
    };
    if let Some((tel, ep, id, fe)) = flush_target {
        let _ = runtime.block_on(async {
            tokio::time::timeout(Duration::from_secs(2), tel.flush(&http, &ep, &id, fe)).await
        });
    }
    crate::logging::log_info("daemon", "hyprpilotd stopped cleanly");
    Ok(())
}

fn maybe_trigger_daemon_fetch(
    core: &Arc<Mutex<DaemonCore>>,
    runtime: &Arc<Runtime>,
    http: &reqwest::Client,
) {
    let provider_opt = {
        let guard = core.lock().unwrap_or_else(|e| e.into_inner());
        guard
            .config
            .active_provider()
            .filter(|p| {
                p.available_models.is_empty()
                    && (!p.token.trim().is_empty() || !p.auth_mode.requires_token())
            })
            .cloned()
    };
    if let Some(provider) = provider_opt {
        spawn_daemon_fetch(core, runtime, http, provider);
    }
}

fn spawn_daemon_fetch(
    core: &Arc<Mutex<DaemonCore>>,
    runtime: &Arc<Runtime>,
    http: &reqwest::Client,
    provider: crate::storage::config::ProviderProfile,
) {
    let target_id = provider.id.clone();
    let prov_name = provider.name.clone();
    {
        let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
        guard.status = format!("Fetching models for {prov_name}...");
        guard.broadcast_global();
    }
    let st = Arc::clone(core);
    let client = http.clone();
    runtime.spawn(async move {
        let res = fetch_available_models(&client, &provider).await;
        let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
        guard.refresh_configs_from_disk();
        match res {
            Ok(fetched) => {
                let count = fetched.models.len();
                let chosen = fetched.recommended.clone().unwrap_or_default();
                let mut active_model = String::new();
                if let Some(p) = guard
                    .config
                    .providers
                    .iter_mut()
                    .find(|p| p.id == target_id)
                {
                    p.available_models = fetched.models;
                    // Only pick recommended automatically when current model is unset or no longer valid
                    let current_ok = !p.model.trim().is_empty()
                        && (p.available_models.is_empty()
                            || p.available_models.iter().any(|m| m == &p.model));
                    if !current_ok && !chosen.is_empty() {
                        p.model = chosen;
                    }
                    active_model = p.model.clone();
                }
                guard.save_app_config();
                guard.status = if count == 0 {
                    format!("No models returned for {prov_name}")
                } else if active_model.is_empty() {
                    format!("Fetched {count} models for {prov_name}")
                } else {
                    format!("Fetched {count} models • {active_model}")
                };
            }
            Err(e) => {
                guard.status = format!("Model fetch failed: {e:#}");
            }
        }
        guard.broadcast_global();
    });
}

fn handle_daemon_cmd(
    core: &Arc<Mutex<DaemonCore>>,
    runtime: &Arc<Runtime>,
    http: &reqwest::Client,
    client_id: u64,
    cmd: DaemonCmd,
) {
    if cmd.mutates_config() {
        // Clients (GUI Settings, TUI) also write the config files. Re-read them first so this
        // change is applied on top of the latest on-disk state instead of a stale snapshot.
        core.lock()
            .unwrap_or_else(|e| e.into_inner())
            .refresh_configs_from_disk();
    }
    match cmd {
        DaemonCmd::Handshake { client_kind, .. } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.last_client_kind = Some(client_kind);
            let gs = guard.global_state();
            let viewed = guard.restore_client_view(client_id, client_kind);
            let cv = guard.conversation_view(viewed);
            crate::logging::log_info(
                "ipc",
                &format!("client {client_id} handshake kind={client_kind:?} viewed={viewed:?}"),
            );
            guard.send_to_client(client_id, DaemonEvent::GlobalSnapshot(gs));
            guard.send_to_client(client_id, DaemonEvent::ConversationSync(cv));
        }
        DaemonCmd::GetState => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            let gs = guard.global_state();
            let viewed = guard
                .clients
                .iter()
                .find(|c| c.id == client_id)
                .and_then(|c| c.viewed_conversation_id);
            let cv = guard.conversation_view(viewed);
            guard.send_to_client(client_id, DaemonEvent::GlobalSnapshot(gs));
            guard.send_to_client(client_id, DaemonEvent::ConversationSync(cv));
        }
        DaemonCmd::SelectConversation { conversation_id } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.set_client_view(client_id, conversation_id);
            let cv = guard.conversation_view(conversation_id);
            guard.send_to_client(client_id, DaemonEvent::ConversationSync(cv));
        }
        DaemonCmd::SendPrompt {
            conversation_id,
            prompt,
            cwd,
        } => {
            start_prompt_in_daemon(core, runtime, http, client_id, conversation_id, prompt, cwd);
        }
        DaemonCmd::RegenerateLast { conversation_id } => {
            regenerate_in_daemon(core, runtime, http, client_id, conversation_id);
        }
        DaemonCmd::BranchFrom {
            conversation_id,
            keep_messages,
            prompt,
            cwd,
        } => {
            if prompt.trim().is_empty() {
                return;
            }
            let branched = {
                let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
                let res = guard.db.as_ref().map(|db| {
                    let base = db
                        .get_conversation(conversation_id)
                        .ok()
                        .flatten()
                        .map(|c| c.title)
                        .unwrap_or_else(|| "Chat".into());
                    let base = base.trim_end_matches(" (branch)").to_string();
                    db.branch_conversation(
                        conversation_id,
                        keep_messages,
                        &format!("{base} (branch)"),
                    )
                });
                match res {
                    Some(Ok(new_id)) => {
                        guard.set_client_view(client_id, Some(new_id));
                        let cv = guard.conversation_view(Some(new_id));
                        guard.send_to_client(client_id, DaemonEvent::ConversationSync(cv));
                        guard.status = "Branched — sending edited prompt".to_string();
                        guard.broadcast_global();
                        Some(new_id)
                    }
                    Some(Err(e)) => {
                        guard.status = format!("Could not branch chat: {e}");
                        guard.broadcast_global();
                        None
                    }
                    None => {
                        guard.status = "History database unavailable".to_string();
                        guard.broadcast_global();
                        None
                    }
                }
            };
            if let Some(new_id) = branched {
                start_prompt_in_daemon(core, runtime, http, client_id, Some(new_id), prompt, cwd);
            }
        }
        DaemonCmd::StopStream { conversation_id } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(stream) = guard.active_streams.get_mut(&conversation_id) {
                if let Some(tx) = stream.abort_tx.take() {
                    let _ = tx.send(());
                }
            }
        }
        DaemonCmd::DeleteConversation { conversation_id } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(mut stream) = guard.active_streams.remove(&conversation_id) {
                if let Some(tx) = stream.abort_tx.take() {
                    let _ = tx.send(());
                }
            }
            if guard.last_tui_conversation_id == Some(conversation_id) {
                guard.last_tui_conversation_id = None;
            }
            guard.conversation_cwds.remove(&conversation_id);
            if let Some(db) = &guard.db {
                let _ = db.delete_conversation(conversation_id);
            }
            let affected: Vec<u64> = guard
                .clients
                .iter()
                .filter(|c| c.viewed_conversation_id == Some(conversation_id))
                .map(|c| c.id)
                .collect();
            for cid in affected {
                guard.set_client_view(cid, None);
                let empty_view = guard.conversation_view(None);
                guard.send_to_client(cid, DaemonEvent::ConversationSync(empty_view));
            }
            guard.broadcast_global();
        }
        DaemonCmd::SearchConversations {
            query,
            limit,
            offset,
        } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            let page_limit = if limit == 0 { 100 } else { limit.clamp(1, 200) };
            let (rows, has_more) = guard
                .db
                .as_ref()
                .and_then(|db| db.list_conversations_paged(&query, page_limit, offset).ok())
                .unwrap_or_default();
            let results = rows.into_iter().map(WireConversation::from).collect();
            guard.send_to_client(
                client_id,
                DaemonEvent::SearchResults {
                    query,
                    results,
                    has_more,
                    offset,
                },
            );
        }
        DaemonCmd::RenameConversation {
            conversation_id,
            title,
        } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            let clean = title.trim().to_string();
            if !clean.is_empty() {
                if let Some(db) = &guard.db {
                    let _ = db.rename_conversation(conversation_id, &clean);
                }
                if let Some(stream) = guard.active_streams.get_mut(&conversation_id) {
                    stream.title = clean;
                }
                let affected: Vec<u64> = guard
                    .clients
                    .iter()
                    .filter(|c| c.viewed_conversation_id == Some(conversation_id))
                    .map(|c| c.id)
                    .collect();
                for cid in affected {
                    let view = guard.conversation_view(Some(conversation_id));
                    guard.send_to_client(cid, DaemonEvent::ConversationSync(view));
                }
                guard.broadcast_global();
            }
        }
        DaemonCmd::SetConversationPinned {
            conversation_id,
            pinned,
        } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(db) = &guard.db {
                let _ = db.set_conversation_pinned(conversation_id, pinned);
            }
            guard.broadcast_global();
        }
        DaemonCmd::SelectProvider { id } => {
            let should_fetch = {
                let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(p) = guard.config.providers.iter().find(|p| p.id == id).cloned() {
                    guard.config.active_provider_id = p.id.clone();
                    guard.save_app_config();
                    guard.status = format!("Switched to {} ({})", p.name, p.model);
                    guard.broadcast_global();
                    p.available_models.is_empty()
                        && (!p.token.trim().is_empty() || !p.auth_mode.requires_token())
                } else {
                    false
                }
            };
            if should_fetch {
                maybe_trigger_daemon_fetch(core, runtime, http);
            }
        }
        DaemonCmd::SelectModel { model } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            let active_id = guard.config.active_provider_id.clone();
            if let Some(p) = guard
                .config
                .providers
                .iter_mut()
                .find(|p| p.id == active_id)
            {
                p.model = model.clone();
            }
            guard.save_app_config();
            guard.status = format!("Selected model: {model}");
            guard.broadcast_global();
        }
        DaemonCmd::FetchModels => {
            let prov = {
                let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
                guard.refresh_configs_from_disk();
                guard.config.active_provider().cloned()
            };
            if let Some(p) = prov {
                spawn_daemon_fetch(core, runtime, http, p);
            }
        }
        DaemonCmd::FetchModelsForProvider { id } => {
            let prov = {
                let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
                guard.refresh_configs_from_disk();
                guard.config.providers.iter().find(|p| p.id == id).cloned()
            };
            if let Some(p) = prov {
                spawn_daemon_fetch(core, runtime, http, p);
            }
        }
        DaemonCmd::ToggleLinuxQuick => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.config.linux_quick_mode = !guard.config.linux_quick_mode;
            guard.save_app_config();
            guard.status = format!(
                "Linux Quick Mode: {}",
                if guard.config.linux_quick_mode {
                    "ON"
                } else {
                    "OFF"
                }
            );
            guard.broadcast_global();
        }
        DaemonCmd::SetLinuxQuick { enabled } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.config.linux_quick_mode = enabled;
            guard.save_app_config();
            guard.broadcast_global();
        }
        DaemonCmd::ToggleAgentMode => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.config.agent_mode = !guard.config.agent_mode;
            guard.save_app_config();
            guard.status = if guard.config.agent_mode {
                "System Agent Mode: ON (read & new-file tools auto-run; modify/delete asks permission)"
                    .to_string()
            } else {
                "System Agent Mode: OFF".to_string()
            };
            guard.broadcast_global();
        }
        DaemonCmd::SetAgentMode { enabled } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.config.agent_mode = enabled;
            guard.save_app_config();
            guard.status = if enabled {
                "System Agent Mode: ON".to_string()
            } else {
                "System Agent Mode: OFF".to_string()
            };
            guard.broadcast_global();
        }
        DaemonCmd::ToggleWebSearch => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.config.web_search_enabled = !guard.config.web_search_enabled;
            guard.save_app_config();
            guard.status = if guard.config.web_search_enabled {
                "Live Web Browsing: ON".to_string()
            } else {
                "Live Web Browsing: OFF".to_string()
            };
            guard.broadcast_global();
        }
        DaemonCmd::SetWebSearch { enabled } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.config.web_search_enabled = enabled;
            guard.save_app_config();
            guard.status = if enabled {
                "Live Web Browsing: ON".to_string()
            } else {
                "Live Web Browsing: OFF".to_string()
            };
            guard.broadcast_global();
        }
        DaemonCmd::ToggleAutoFailover => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.config.auto_failover = !guard.config.auto_failover;
            guard.save_app_config();
            guard.status = if guard.config.auto_failover {
                "Auto-Failover Mode ON (retry same model once, then switch provider on token limits)"
                    .to_string()
            } else {
                "Auto-Failover Mode OFF".to_string()
            };
            guard.broadcast_global();
        }
        DaemonCmd::SetAutoFailover { enabled } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.config.auto_failover = enabled;
            guard.save_app_config();
            guard.status = if enabled {
                "Auto-Failover Mode ON (retry same model once, then switch provider on token limits)"
                    .to_string()
            } else {
                "Auto-Failover Mode OFF".to_string()
            };
            guard.broadcast_global();
        }
        DaemonCmd::SetFailoverOrder { provider_ids } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            let mut normalized = Vec::new();
            for raw in provider_ids {
                let id = raw.trim();
                if id.is_empty() {
                    continue;
                }
                if guard.config.providers.iter().any(|p| p.id == id)
                    && !normalized.iter().any(|x: &String| x == id)
                {
                    normalized.push(id.to_string());
                }
            }
            guard.config.failover_provider_order = normalized.clone();
            guard.save_app_config();
            guard.status = if normalized.is_empty() {
                "Auto-Failover priority order reset to default".to_string()
            } else {
                format!("Auto-Failover priority order: {}", normalized.join(" → "))
            };
            guard.broadcast_global();
        }
        DaemonCmd::SetWorkspaceContext { enabled } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.config.workspace_context = enabled;
            guard.save_app_config();
            guard.status = if enabled {
                "Workspace instructions context: ON".to_string()
            } else {
                "Workspace instructions context: OFF".to_string()
            };
            guard.broadcast_global();
        }
        DaemonCmd::SetAdaptiveProfile { enabled } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.config.adaptive_profile = enabled;
            guard.save_app_config();
            guard.status = if enabled {
                "Adaptive prompt context: ON".to_string()
            } else {
                "Adaptive prompt context: OFF".to_string()
            };
            guard.broadcast_global();
        }
        DaemonCmd::UpdateUserProfileNotes { notes } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            let mut profile = guard.user_profile.clone().unwrap_or_default();
            profile.set_user_notes(&notes);
            if guard.persist_config {
                let _ = profile.save();
            }
            let cleared = profile.user_notes.trim().is_empty();
            guard.user_profile = Some(profile);
            guard.status = if cleared {
                "Cleared custom profile notes".to_string()
            } else {
                "Saved custom profile notes".to_string()
            };
            guard.broadcast_global();
        }
        DaemonCmd::SetUseOsKeyring { enabled } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            if enabled && !crate::platform::keyring::is_available() && guard.persist_config {
                guard.status = format!(
                    "{} not detected — keeping keys in 0o600 config.toml",
                    crate::platform::keyring::backend_name()
                );
            } else {
                guard.config.use_os_keyring = enabled;
                guard.save_app_config();
                guard.status = if enabled {
                    format!(
                        "OS Keyring storage ON ({})",
                        crate::platform::keyring::backend_name()
                    )
                } else {
                    "OS Keyring storage OFF (using 0o600 config.toml)".to_string()
                };
            }
            guard.broadcast_global();
        }
        DaemonCmd::RefreshMcpTools => {
            spawn_mcp_discovery(core, runtime, http);
        }
        DaemonCmd::ToggleMcpServer { id } => {
            let should_refresh = {
                let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(srv) = guard.config.mcp_servers.iter_mut().find(|s| s.id == id) {
                    srv.enabled = !srv.enabled;
                    let on = srv.enabled;
                    let name = srv.display_name().to_string();
                    guard.save_app_config();
                    guard.status = format!("MCP server '{name}': {}", if on { "ON" } else { "OFF" });
                    guard.broadcast_global();
                    true
                } else {
                    guard.status = format!("MCP server '{id}' not found");
                    guard.broadcast_global();
                    false
                }
            };
            if should_refresh {
                spawn_mcp_discovery(core, runtime, http);
            }
        }
        DaemonCmd::AddMcpServer { server } => {
            let mut srv = server;
            srv.id = srv.id.trim().to_string();
            if srv.name.trim().is_empty() {
                srv.name = srv.id.clone();
            }
            if srv.id.is_empty() {
                let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
                guard.status = "MCP server ID cannot be empty".to_string();
                guard.broadcast_global();
            } else {
                let name = srv.display_name().to_string();
                {
                    let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(existing) =
                        guard.config.mcp_servers.iter_mut().find(|s| s.id == srv.id)
                    {
                        *existing = srv;
                    } else {
                        guard.config.mcp_servers.push(srv);
                    }
                    guard.save_app_config();
                    guard.status = format!("Saved MCP server '{name}' — discovering tools...");
                    guard.broadcast_global();
                }
                spawn_mcp_discovery(core, runtime, http);
            }
        }
        DaemonCmd::RemoveMcpServer { id } => {
            let removed = {
                let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
                let before = guard.config.mcp_servers.len();
                guard.config.mcp_servers.retain(|s| s.id != id);
                guard.mcp_tools.retain(|t| t.server_id != id);
                if guard.config.mcp_servers.len() != before {
                    guard.save_app_config();
                    guard.status = format!("Removed MCP server '{id}'");
                    guard.broadcast_global();
                    true
                } else {
                    guard.status = format!("MCP server '{id}' not found");
                    guard.broadcast_global();
                    false
                }
            };
            let _ = removed;
        }
        DaemonCmd::RefreshUserProfile => {
            spawn_user_profile_refresh(core, runtime, http, true);
        }
        DaemonCmd::ClearUserProfile => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            if guard.persist_config {
                let _ = crate::profile::UserProfile::clear();
            }
            guard.user_profile = None;
            guard.status = "Cleared adaptive prompt profile".to_string();
            guard.broadcast_global();
        }
        DaemonCmd::RespondAgentPrompt {
            request_id,
            approved,
            secret,
        } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(pos) = guard
                .pending_agent_prompts
                .iter()
                .position(|(req, _)| req.request_id == request_id)
            {
                let (_, tx) = guard.pending_agent_prompts.remove(pos);
                let _ = tx.send((approved, secret));
                guard.broadcast_global();
            }
        }
        DaemonCmd::SetActivePortal { id } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            if guard.config.portals.iter().any(|p| p.id == id) {
                guard.config.active_portal_id = id;
                guard.save_app_config();
                guard.broadcast_global();
            }
        }
        DaemonCmd::SetPreviewSide { side } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.tui_config.preview_side = if side.eq_ignore_ascii_case("left") {
                "left".to_string()
            } else {
                "right".to_string()
            };
            guard.save_tui_config();
            guard.status = format!("Preview side: {}", guard.tui_config.preview_side);
            guard.broadcast_global();
        }
        DaemonCmd::SetPaneRatios { ratios } => {
            if ratios.iter().sum::<u16>() == 100 && ratios.iter().all(|&n| n >= 10) {
                let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
                guard.tui_config.pane_ratios = ratios;
                guard.save_tui_config();
                guard.status = format!("Layout: {}/{}/{}", ratios[0], ratios[1], ratios[2]);
                guard.broadcast_global();
            }
        }
        DaemonCmd::UpdateKeybind { action, key } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            let kb = &mut guard.tui_config.keybinds;
            match action.as_str() {
                "toggle_preview" => kb.toggle_preview = key.clone(),
                "swap_side" => kb.swap_side = key.clone(),
                "copy_section" => kb.copy_section = key.clone(),
                "search" => kb.search = key.clone(),
                "command" => kb.command = key.clone(),
                "help" => kb.help = key.clone(),
                "focus_left" => kb.focus_left = key.clone(),
                "focus_right" => kb.focus_right = key.clone(),
                "new_chat" => kb.new_chat = key.clone(),
                _ => {}
            }
            guard.save_tui_config();
            guard.status = format!("Updated keybind {action} -> {key}");
            guard.broadcast_global();
        }
        DaemonCmd::SaveLayout { name } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.status = match TuiConfig::normalize_layout_name(&name) {
                Some(n) => {
                    let preset = guard.tui_config.current_layout();
                    guard.tui_config.layouts.insert(n.clone(), preset);
                    guard.save_tui_config();
                    format!("Saved layout '{n}'")
                }
                None => "Layout names use letters, digits, '-' or '_' (max 32)".to_string(),
            };
            guard.broadcast_global();
        }
        DaemonCmd::LoadLayout { name } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            let key = TuiConfig::normalize_layout_name(&name).unwrap_or_default();
            guard.status = match guard.tui_config.layouts.get(&key).cloned() {
                Some(preset) => {
                    guard.tui_config.apply_layout(&preset);
                    guard.save_tui_config();
                    format!("Loaded layout '{key}'")
                }
                None => format!("No saved layout named '{}'", name.trim()),
            };
            guard.broadcast_global();
        }
        DaemonCmd::DeleteLayout { name } => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            let key = TuiConfig::normalize_layout_name(&name).unwrap_or_default();
            guard.status = if guard.tui_config.layouts.remove(&key).is_some() {
                guard.save_tui_config();
                format!("Deleted layout '{key}'")
            } else {
                format!("No saved layout named '{}'", name.trim())
            };
            guard.broadcast_global();
        }
        DaemonCmd::ResetKeybinds => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.tui_config.keybinds = TuiKeybinds::default();
            guard.save_tui_config();
            guard.status = "Reset TUI keybinds to defaults".to_string();
            guard.broadcast_global();
        }
        DaemonCmd::ToggleAutoPreview => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.tui_config.auto_preview_md = !guard.tui_config.auto_preview_md;
            guard.save_tui_config();
            guard.status = format!(
                "Auto-preview MD artifacts: {}",
                if guard.tui_config.auto_preview_md {
                    "ON"
                } else {
                    "OFF"
                }
            );
            guard.broadcast_global();
        }
        DaemonCmd::ToggleZenMode => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.tui_config.zen_mode = !guard.tui_config.zen_mode;
            guard.save_tui_config();
            guard.status = format!(
                "Zen Mode (chat-only): {}",
                if guard.tui_config.zen_mode {
                    "ON"
                } else {
                    "OFF"
                }
            );
            guard.broadcast_global();
        }
        DaemonCmd::ToggleStartMode => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.tui_config.start_mode = if guard.tui_config.start_mode == "normal" {
                "insert".to_string()
            } else {
                "normal".to_string()
            };
            guard.save_tui_config();
            guard.status = format!("TUI start mode: {}", guard.tui_config.start_mode);
            guard.broadcast_global();
        }
        DaemonCmd::ToggleShowTips => {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.tui_config.show_tips = !guard.tui_config.show_tips;
            guard.save_tui_config();
            guard.status = format!(
                "Inspector Tips panel: {}",
                if guard.tui_config.show_tips {
                    "ON"
                } else {
                    "OFF"
                }
            );
            guard.broadcast_global();
        }
        DaemonCmd::ReloadConfig => {
            let has_mcp = {
                let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
                guard.refresh_configs_from_disk();
                guard.broadcast_global();
                !guard.config.mcp_servers.is_empty()
            };
            if has_mcp {
                spawn_mcp_discovery(core, runtime, http);
            }
        }
        DaemonCmd::RecordTelemetry { event, props } => {
            let guard = core.lock().unwrap_or_else(|e| e.into_inner());
            guard.record_telemetry(&event, props);
        }
        DaemonCmd::FlushTelemetry => {
            let target = core
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .telemetry_flush_target();
            if let Some((tel, ep, id, fe)) = target {
                let http_c = http.clone();
                runtime.spawn(async move {
                    let _ = tel.flush(&http_c, &ep, &id, fe).await;
                });
            }
        }
        DaemonCmd::SyncNow => {
            let core_c = Arc::clone(&core);
            std::thread::spawn(move || {
                let mut cfg = {
                    let mut g = core_c.lock().unwrap_or_else(|e| e.into_inner());
                    g.refresh_configs_from_disk();
                    g.config.clone()
                };
                if let Ok(db) = HistoryDb::open_default() {
                    let msg = match crate::sync::sync_now_blocking(&db, &mut cfg) {
                        Ok(rep) => format!(
                            "Cloud E2EE sync complete ({} pushed, {} pulled)",
                            rep.pushed, rep.pulled
                        ),
                        Err(e) => format!("Cloud sync error: {e}"),
                    };
                    let mut g = core_c.lock().unwrap_or_else(|e| e.into_inner());
                    g.refresh_configs_from_disk();
                    g.status = msg;
                    g.broadcast_global();
                }
            });
        }
        DaemonCmd::QuitDaemon { .. } => {}
    }
}

fn resolve_profile_llm_provider(
    config: &AppConfig,
) -> Option<crate::storage::config::ProviderProfile> {
    if config.route_agent_tasks_to_local {
        let local = config
            .providers
            .iter()
            .find(|p| p.id == config.local_agent_provider_id)?;
        if local.kind == crate::storage::config::ProviderKind::OpenAiCompatible
            && local.is_loopback_endpoint()
            && local.is_configured()
        {
            return Some(local.clone());
        }
        return None;
    }
    config
        .active_provider()
        .filter(|p| p.is_configured())
        .cloned()
}

fn spawn_mcp_discovery(
    core: &Arc<Mutex<DaemonCore>>,
    runtime: &Arc<Runtime>,
    http: &reqwest::Client,
) {
    let servers = {
        let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
        if guard.mcp_refresh_in_flight {
            return;
        }
        let srvs = guard.config.mcp_servers.clone();
        if srvs.iter().all(|s| !s.enabled) {
            guard.mcp_tools.clear();
            guard.broadcast_global();
            return;
        }
        guard.mcp_refresh_in_flight = true;
        srvs
    };
    let core_c = Arc::clone(core);
    let http_c = http.clone();
    runtime.spawn(async move {
        let (tools, warnings) = crate::mcp::discover_all_tools(&http_c, &servers).await;
        for w in &warnings {
            crate::logging::log_warn("mcp", w);
        }
        let count = tools.len();
        let mut guard = core_c.lock().unwrap_or_else(|e| e.into_inner());
        guard.mcp_refresh_in_flight = false;
        guard.mcp_tools = tools;
        guard.status = if warnings.is_empty() {
            format!("MCP ready ({count} tool(s) loaded)")
        } else {
            format!(
                "MCP ready ({count} tool(s), {} server warning(s))",
                warnings.len()
            )
        };
        guard.broadcast_global();
    });
}

fn spawn_user_profile_refresh(
    core: &Arc<Mutex<DaemonCore>>,
    runtime: &Arc<Runtime>,
    http: &reqwest::Client,
    force_now: bool,
) {
    let job = {
        let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
        if guard.profile_refresh_in_flight {
            return;
        }
        if !force_now {
            if !guard.config.adaptive_profile || !guard.active_streams.is_empty() {
                return;
            }
            let idle_ready = guard.last_stream_finished_at.is_some_and(|t| {
                t.elapsed() >= Duration::from_secs(crate::profile::PROFILE_IDLE_SECS)
            });
            if !idle_ready {
                return;
            }
        }
        let Some(db) = &guard.db else {
            return;
        };
        let after_id = guard
            .user_profile
            .as_ref()
            .map_or(0, |p| p.last_analyzed_message_id);
        let new_count = db.count_user_messages_since(after_id).unwrap_or(0);
        if !force_now {
            let now_unix = chrono::Utc::now().timestamp();
            if !crate::profile::should_auto_refresh(
                guard.user_profile.as_ref(),
                new_count,
                now_unix,
            ) {
                return;
            }
        }
        let prompts = db.recent_user_messages(40).unwrap_or_default();
        if prompts.is_empty() {
            if force_now {
                guard.status = "Chat a bit first to build your prompt profile".to_string();
                guard.broadcast_global();
            }
            return;
        }
        let existing = guard.user_profile.clone();
        let llm_provider = resolve_profile_llm_provider(&guard.config);
        let persist = guard.persist_config;
        guard.profile_refresh_in_flight = true;
        (prompts, existing, llm_provider, persist)
    };

    let (prompts, existing, llm_provider, persist) = job;
    let core_c = Arc::clone(core);
    let http_c = http.clone();
    runtime.spawn(async move {
        let env = crate::context::detect_environment();
        let mut profile =
            crate::profile::analyze_user_profile_locally(existing.as_ref(), env, &prompts);
        let sanitized: Vec<String> = prompts
            .iter()
            .map(|(_, text)| crate::profile::sanitize_prompt_for_profile(text))
            .filter(|s| !s.is_empty())
            .collect();
        if let Some(prov) = llm_provider {
            if let Some(refined) =
                crate::profile::refine_profile_with_llm(&http_c, &prov, &profile, &sanitized).await
            {
                profile.summary = refined;
            }
        }
        if persist {
            let _ = profile.save();
        }
        let preview = profile.preview_line();
        let mut guard = core_c.lock().unwrap_or_else(|e| e.into_inner());
        guard.profile_refresh_in_flight = false;
        guard.user_profile = Some(profile);
        guard.status = crate::profile::PROFILE_UPDATED_NOTICE.to_string();
        guard.broadcast(DaemonEvent::ProfileUpdated {
            message: crate::profile::PROFILE_UPDATED_NOTICE.to_string(),
            summary: preview,
        });
        guard.broadcast_global();
    });
}

fn resolve_prompt_provider(
    config: &AppConfig,
) -> Result<crate::storage::config::ProviderProfile, String> {
    if config.agent_mode && config.route_agent_tasks_to_local {
        let provider = config
            .providers
            .iter()
            .find(|provider| provider.id == config.local_agent_provider_id)
            .ok_or_else(|| {
                "Local Agent provider is missing; choose one in Settings → Assistant Behavior"
                    .to_string()
            })?;
        if provider.kind != crate::storage::config::ProviderKind::OpenAiCompatible
            || !provider.is_loopback_endpoint()
        {
            return Err(
                "Local Agent routing requires an OpenAI-compatible loopback endpoint; no cloud fallback was attempted"
                    .to_string(),
            );
        }
        if !provider.is_configured() {
            return Err(format!(
                "Local Agent provider '{}' is missing its configured credentials; no cloud fallback was attempted",
                provider.name
            ));
        }
        return Ok(provider.clone());
    }

    config
        .active_provider()
        .cloned()
        .ok_or_else(|| "No provider configured".to_string())
}

fn start_prompt_in_daemon(
    core: &Arc<Mutex<DaemonCore>>,
    runtime: &Arc<Runtime>,
    http: &reqwest::Client,
    sender_client_id: u64,
    requested_conv_id: Option<i64>,
    raw_prompt: String,
    cwd: Option<String>,
) {
    let prompt = raw_prompt.trim().to_string();
    if prompt.is_empty() {
        return;
    }

    let setup = {
        let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
        guard.refresh_configs_from_disk();
        if let Some(cid) = requested_conv_id {
            if guard.active_streams.contains_key(&cid) {
                let has_pending_prompt = guard
                    .pending_agent_prompts
                    .iter()
                    .any(|(req, _)| req.conversation_id == cid);
                guard.status = if has_pending_prompt {
                    "Respond to the pending agent prompt or press Stop before sending another message"
                        .to_string()
                } else {
                    "A response is already streaming in this chat — press Stop first".to_string()
                };
                guard.broadcast_global();
                return;
            }
        }
        let provider = match resolve_prompt_provider(&guard.config) {
            Ok(provider) => provider,
            Err(error) => {
                guard.status = error;
                guard.broadcast_global();
                return;
            }
        };
        if guard.config.telemetry_enabled {
            let mut props = BTreeMap::new();
            props.insert("provider_kind".into(), format!("{:?}", provider.kind));
            props.insert("model".into(), provider.model.clone());
            props.insert(
                "web_search".into(),
                guard.config.web_search_enabled.to_string(),
            );
            props.insert("agent_mode".into(), guard.config.agent_mode.to_string());
            guard.record_telemetry("chat_sent", props);
        }

        let mut conv_title = derive_title_from_prompt(&prompt);
        let conv_id = if let Some(cid) = requested_conv_id {
            let Some(db) = &guard.db else {
                guard.status = "History database unavailable".to_string();
                guard.broadcast_global();
                return;
            };
            match db.get_conversation(cid) {
                Ok(Some(existing)) => {
                    conv_title = existing.title;
                    let _ = db.update_conversation_meta(cid, None, &provider.id, &provider.model);
                    cid
                }
                _ => {
                    // Conversation was deleted from another client; reset sender cleanly
                    guard.set_client_view(sender_client_id, None);
                    let empty_view = guard.conversation_view(None);
                    guard.send_to_client(
                        sender_client_id,
                        DaemonEvent::ConversationSync(empty_view),
                    );
                    guard.status = "Chat was deleted — switched to New chat".to_string();
                    guard.broadcast_global();
                    return;
                }
            }
        } else if let Some(db) = &guard.db {
            match db.create_conversation(&conv_title, &provider.id, &provider.model) {
                Ok(cid) => cid,
                Err(e) => {
                    guard.status = format!("Failed to save conversation: {e}");
                    guard.broadcast_global();
                    return;
                }
            }
        } else {
            guard.status = "History database unavailable".to_string();
            guard.broadcast_global();
            return;
        };

        if let Some(db) = &guard.db {
            let _ = db.add_message_with_meta(conv_id, "user", &prompt, Some(&provider.model), None);
        }

        let history_msgs = history_for_model(
            guard
                .db
                .as_ref()
                .and_then(|db| db.get_messages(conv_id).ok())
                .unwrap_or_default(),
        );

        // Bind sender AND any idle ("New chat") peers so both TUI & GUI stream together!
        for c in &mut guard.clients {
            if c.id == sender_client_id || c.viewed_conversation_id.is_none() {
                c.viewed_conversation_id = Some(conv_id);
            }
        }
        if guard
            .clients
            .iter()
            .any(|c| c.kind == Some(ClientKind::Tui) && c.viewed_conversation_id == Some(conv_id))
        {
            guard.last_tui_conversation_id = Some(conv_id);
        }

        let (abort_tx, abort_rx) = oneshot::channel();
        guard.active_streams.insert(
            conv_id,
            ActiveStream {
                conversation_id: conv_id,
                title: conv_title.clone(),
                model: provider.model.clone(),
                accumulated_reply: String::new(),
                tool_trace: Vec::new(),
                is_regenerate: false,
                abort_tx: Some(abort_tx),
            },
        );
        let effective_cwd = if let Some(c) = cwd.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
        {
            guard.conversation_cwds.insert(conv_id, c.clone());
            Some(c)
        } else {
            guard.conversation_cwds.get(&conv_id).cloned()
        };
        guard.status = format!("Streaming from {} ({})...", provider.name, provider.model);
        let sys = crate::context::build_system_prompt_full(
            &guard.config,
            crate::context::detect_environment(),
            Some(&prompt),
            guard.user_profile.as_ref(),
            effective_cwd.as_deref().map(std::path::Path::new),
            &guard.mcp_tools,
        );
        guard.status = format!("Streaming with {} ({})...", provider.name, provider.model);
        guard.broadcast_global();
        guard.broadcast(DaemonEvent::StreamStarted {
            conversation_id: conv_id,
            title: conv_title,
            model: provider.model.clone(),
            user_prompt: prompt,
            regenerate: false,
            auto_follow_idle: true,
        });

        (provider, sys, history_msgs, conv_id, abort_rx)
    };

    spawn_stream_task(
        core, runtime, http, setup.0, setup.1, setup.2, setup.3, setup.4,
    );
}

fn regenerate_in_daemon(
    core: &Arc<Mutex<DaemonCore>>,
    runtime: &Arc<Runtime>,
    http: &reqwest::Client,
    sender_client_id: u64,
    conv_id: i64,
) {
    let setup =
        {
            let mut guard = core.lock().unwrap_or_else(|e| e.into_inner());
            if guard.active_streams.contains_key(&conv_id) {
                return;
            }
            guard.refresh_configs_from_disk();
            let provider = match resolve_prompt_provider(&guard.config) {
                Ok(provider) => provider,
                Err(error) => {
                    guard.status = error;
                    guard.broadcast_global();
                    return;
                }
            };
            let Some(db) = &guard.db else {
                return;
            };
            let Ok(Some(conv_summary)) = db.get_conversation(conv_id) else {
                return;
            };
            // Keep prior assistant reply safely in DB until the replacement stream succeeds
            let mut db_msgs = db.get_messages(conv_id).unwrap_or_default();
            if db_msgs.last().is_some_and(|m| m.role == "assistant") {
                db_msgs.pop();
            }
            let history_msgs = history_for_model(db_msgs);
            if history_msgs.is_empty() {
                return;
            }
            let last_user_prompt = history_msgs
                .iter()
                .rev()
                .find(|m| m.role == "user")
                .map(|m| m.content.as_str());
            let effective_cwd = guard.conversation_cwds.get(&conv_id).cloned();
            let sys = crate::context::build_system_prompt_full(
                &guard.config,
                crate::context::detect_environment(),
                last_user_prompt,
                guard.user_profile.as_ref(),
                effective_cwd.as_deref().map(std::path::Path::new),
                &guard.mcp_tools,
            );
            let title = conv_summary.title;

            for c in &mut guard.clients {
                if c.id == sender_client_id || c.viewed_conversation_id.is_none() {
                    c.viewed_conversation_id = Some(conv_id);
                }
            }
            if guard.clients.iter().any(|c| {
                c.kind == Some(ClientKind::Tui) && c.viewed_conversation_id == Some(conv_id)
            }) {
                guard.last_tui_conversation_id = Some(conv_id);
            }

            let (abort_tx, abort_rx) = oneshot::channel();
            guard.active_streams.insert(
                conv_id,
                ActiveStream {
                    conversation_id: conv_id,
                    title: title.clone(),
                    model: provider.model.clone(),
                    accumulated_reply: String::new(),
                    tool_trace: Vec::new(),
                    is_regenerate: true,
                    abort_tx: Some(abort_tx),
                },
            );
            guard.status = format!(
                "Regenerating with {} ({})...",
                provider.name, provider.model
            );
            guard.broadcast_global();
            guard.broadcast(DaemonEvent::StreamStarted {
                conversation_id: conv_id,
                title,
                model: provider.model.clone(),
                user_prompt: String::new(),
                regenerate: true,
                auto_follow_idle: true,
            });
            (provider, sys, history_msgs, conv_id, abort_rx)
        };

    spawn_stream_task(
        core, runtime, http, setup.0, setup.1, setup.2, setup.3, setup.4,
    );
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum FilterTagState {
    #[default]
    Outside,
    XmlToolTag,
    FencedToolTag,
}

#[derive(Default)]
struct ToolTagStreamFilter {
    state: FilterTagState,
    buf: String,
}

impl ToolTagStreamFilter {
    fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize> {
        // ASCII case-insensitive substring search preserves UTF-8 byte offsets cleanly.
        let h_bytes = haystack.as_bytes();
        let n_bytes = needle_lower.as_bytes();
        if n_bytes.is_empty() || h_bytes.len() < n_bytes.len() {
            return None;
        }
        for i in 0..=h_bytes.len() - n_bytes.len() {
            if h_bytes[i..i + n_bytes.len()].eq_ignore_ascii_case(nb_or_empty(n_bytes)) {
                return Some(i);
            }
        }
        None
    }

    fn pending_open_prefix_len(buf: &str) -> Option<usize> {
        // Hold back trailing partial `<tool_call` or ```` ```tool_call ```` prefix across chunk edges.
        let xml_pat = "<tool_call";
        let fence_pat = "```tool_call";
        let mut best: Option<usize> = None;
        for (marker, pat) in [('<', xml_pat), ('`', fence_pat)] {
            if let Some(pos) = buf.rfind(marker) {
                // For fenced blocks, verify all leading backticks back to a triple-backtick start.
                let start = if marker == '`' {
                    let bytes = buf.as_bytes();
                    let mut p = pos;
                    while p > 0 && bytes[p - 1] == b'`' {
                        p -= 1;
                    }
                    p
                } else {
                    pos
                };
                let tail = &buf[start..];
                if !tail.is_empty()
                    && tail.len() <= pat.len()
                    && pat[..tail.len()].eq_ignore_ascii_case(tail)
                {
                    best = Some(best.map_or(start, |b| b.min(start)));
                }
            }
        }
        best
    }

    fn push(&mut self, chunk: &str) -> String {
        self.buf.push_str(chunk);
        let mut out = String::new();
        loop {
            match self.state {
                FilterTagState::Outside => {
                    let xml_idx = Self::find_ci(&self.buf, "<tool_call");
                    let fence_idx = Self::find_ci(&self.buf, "```tool_call");
                    match (xml_idx, fence_idx) {
                        (Some(xi), fi) if fi.is_none_or(|f| xi <= f) => {
                            out.push_str(&self.buf[..xi]);
                            self.buf.drain(..xi);
                            self.state = FilterTagState::XmlToolTag;
                        }
                        (_, Some(fi)) => {
                            out.push_str(&self.buf[..fi]);
                            self.buf.drain(..fi);
                            self.state = FilterTagState::FencedToolTag;
                        }
                        _ => {
                            if let Some(hold_at) = Self::pending_open_prefix_len(&self.buf) {
                                out.push_str(&self.buf[..hold_at]);
                                self.buf.drain(..hold_at);
                                break;
                            }
                            out.push_str(&self.buf);
                            self.buf.clear();
                            break;
                        }
                    }
                }
                FilterTagState::XmlToolTag => {
                    if let Some(end) = Self::find_ci(&self.buf, "</tool_call>") {
                        self.buf.drain(..end + "</tool_call>".len());
                        self.state = FilterTagState::Outside;
                    } else {
                        let keep = "</tool_call>".len().saturating_sub(1);
                        if self.buf.len() > keep {
                            let mut cut = self.buf.len() - keep;
                            while cut < self.buf.len() && !self.buf.is_char_boundary(cut) {
                                cut += 1;
                            }
                            self.buf.drain(..cut);
                        }
                        break;
                    }
                }
                FilterTagState::FencedToolTag => {
                    // Search for closing ``` only AFTER the opening ```tool_call marker.
                    let search_from = "```tool_call".len().min(self.buf.len());
                    if let Some(rel_end) = self.buf[search_from..].find("```") {
                        self.buf.drain(..search_from + rel_end + 3);
                        self.state = FilterTagState::Outside;
                    } else {
                        let keep = 2usize.max(search_from);
                        if self.buf.len() > keep {
                            let mut cut = self.buf.len() - 2;
                            if cut < search_from {
                                cut = search_from;
                            }
                            while cut < self.buf.len() && !self.buf.is_char_boundary(cut) {
                                cut += 1;
                            }
                            if cut > search_from {
                                // Drop body bytes up to keep tail while preserving ``` prefix check.
                                self.buf.drain(search_from..cut);
                            }
                        }
                        break;
                    }
                }
            }
        }
        out
    }

    fn finish(&mut self) -> String {
        if self.state != FilterTagState::Outside {
            self.buf.clear();
            String::new()
        } else {
            std::mem::take(&mut self.buf)
        }
    }
}

fn nb_or_empty(b: &[u8]) -> &[u8] {
    b
}

fn default_search_limit() -> usize {
    100
}

fn default_true_flag() -> bool {
    true
}

fn build_failover_candidates(
    config: &AppConfig,
    current_provider_id: &str,
    tried_provider_ids: &std::collections::HashSet<String>,
    cooled_down_ids: &std::collections::HashSet<String>,
    local_only: bool,
) -> Vec<crate::storage::config::ProviderProfile> {
    use crate::storage::config::{
        AuthMode, DEFAULT_ANTHROPIC_MODEL, DEFAULT_GEMINI_MODEL, DEFAULT_OPENAI_MODEL, ProviderKind,
    };

    let priority_rank = |id: &str| -> usize {
        config
            .failover_provider_order
            .iter()
            .position(|pid| pid == id)
            .unwrap_or(usize::MAX)
    };

    let mut ready: Vec<(usize, u8, usize, crate::storage::config::ProviderProfile)> = Vec::new();
    let mut cooled: Vec<(usize, u8, usize, crate::storage::config::ProviderProfile)> = Vec::new();

    for (orig_idx, p) in config.providers.iter().enumerate() {
        if p.id == current_provider_id || tried_provider_ids.contains(&p.id) {
            continue;
        }
        if !p.is_configured() {
            continue;
        }
        if p.auth_mode == AuthMode::CustomHeaders && p.extra_headers.is_empty() {
            continue;
        }
        if local_only
            && (p.kind != ProviderKind::OpenAiCompatible || !p.is_loopback_endpoint())
        {
            continue;
        }

        let mut cand = p.clone();
        if cand.model.trim().is_empty() {
            cand.model = match cand.kind {
                ProviderKind::OpenAiCompatible => DEFAULT_OPENAI_MODEL.to_string(),
                ProviderKind::Anthropic => DEFAULT_ANTHROPIC_MODEL.to_string(),
                ProviderKind::Gemini => DEFAULT_GEMINI_MODEL.to_string(),
            };
        }

        let is_explicitly_credentialed =
            !cand.token.trim().is_empty() || cand.auth_mode == AuthMode::CustomHeaders;
        let tier = if is_explicitly_credentialed { 0u8 } else { 1u8 };
        let entry = (priority_rank(&cand.id), tier, orig_idx, cand);
        if cooled_down_ids.contains(&entry.3.id) {
            cooled.push(entry);
        } else {
            ready.push(entry);
        }
    }

    ready.sort_by_key(|(prio, tier, idx, _)| (*prio, *tier, *idx));
    cooled.sort_by_key(|(prio, tier, idx, _)| (*prio, *tier, *idx));
    ready
        .into_iter()
        .chain(cooled)
        .map(|(_, _, _, cand)| cand)
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn spawn_stream_task(
    core: &Arc<Mutex<DaemonCore>>,
    runtime: &Arc<Runtime>,
    http: &reqwest::Client,
    provider: crate::storage::config::ProviderProfile,
    system_prompt: Option<String>,
    history_msgs: Vec<AiMessage>,
    conv_id: i64,
    mut abort_rx: oneshot::Receiver<()>,
) {
    let (agent_mode, web_search_enabled, auto_failover, route_agent_tasks_to_local, mcp_tools, mcp_servers) = {
        let guard = core.lock().unwrap_or_else(|e| e.into_inner());
        (
            guard.config.agent_mode,
            guard.config.web_search_enabled,
            guard.config.auto_failover,
            guard.config.route_agent_tasks_to_local,
            guard.mcp_tools.clone(),
            guard.config.mcp_servers.clone(),
        )
    };
    let local_only_failover = agent_mode && route_agent_tasks_to_local;
    let tools_enabled = agent_mode || web_search_enabled || !mcp_tools.is_empty();
    let effective_system_prompt = system_prompt;

    let client = http.clone();
    let tel_http = http.clone();
    let mut current_provider = provider;
    let mut model_name = current_provider.model.clone();
    let initial_provider_id = current_provider.id.clone();
    let st = Arc::clone(core);
    let rt = Arc::clone(runtime);

    runtime.spawn(async move {
        let mut err_msg: Option<String>;
        let mut last_stats: Option<ResponseStats> = None;
        let mut stopped_early = false;
        let mut working_history = history_msgs;

        let mut tried_provider_ids: std::collections::HashSet<String> =
            std::collections::HashSet::new();
        tried_provider_ids.insert(current_provider.id.clone());
        let mut same_model_retried_step: Option<(String, usize)> = None;
        let mut provider_succeeded_any_turn = true;
        let mut output_continuations_for_provider = 0usize;
        let mut failover_errors: Vec<String> = Vec::new();

        let emit_delta = |st_ref: &Arc<Mutex<DaemonCore>>, text: &str| {
            if text.is_empty() {
                return;
            }
            let mut guard = st_ref.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(s) = guard.active_streams.get_mut(&conv_id) {
                s.accumulated_reply.push_str(text);
                guard.broadcast(DaemonEvent::StreamDelta {
                    conversation_id: conv_id,
                    chunk: text.to_string(),
                });
            }
        };

        let mut seen_tool_signatures: std::collections::HashSet<String> =
            std::collections::HashSet::new();
        let mut consecutive_dup_turns = 0usize;
        let mut ran_any_tool = false;
        let mut saw_malformed_tool_block = false;
        let mut next_trace_step = 1usize;

        let mut step_idx = 0usize;
        loop {
            err_msg = None;
            let mut turn_stats: Option<ResponseStats> = None;

            if step_idx > 0 {
                let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                guard.status = format!(
                    "Analyzing tool results (step {} • {model_name})...",
                    step_idx + 1
                );
                guard.broadcast_global();
            }

            let (tx, mut rx) = mpsc::unbounded_channel();
            let tool_policy = ToolStreamPolicy {
                allow_system: agent_mode,
                allow_web: web_search_enabled,
                mcp_tools: mcp_tools.clone(),
            };
            let http_task = rt.spawn(stream_chat_with_tools(
                client.clone(),
                current_provider.clone(),
                effective_system_prompt.clone(),
                working_history.clone(),
                tool_policy,
                tx,
            ));

            let mut turn_text = String::new();
            let mut turn_visible_text = String::new();
            let mut tag_filter = ToolTagStreamFilter::default();
            let mut last_chunk_at = tokio::time::Instant::now();
            let stall_limit = if step_idx == 0 {
                Duration::from_secs(180)
            } else {
                Duration::from_secs(120)
            };
            let heartbeat = tokio::time::sleep(Duration::from_secs(20));
            tokio::pin!(heartbeat);

            loop {
                tokio::select! {
                    biased;
                    _ = &mut abort_rx => {
                        stopped_early = true;
                        break;
                    }
                    _ = &mut heartbeat => {
                        let elapsed = last_chunk_at.elapsed();
                        if elapsed >= stall_limit {
                            err_msg = Some(format!(
                                "Model `{model_name}` stalled for {}s without sending output. Retry or switch to a more capable model.",
                                elapsed.as_secs()
                            ));
                            break;
                        }
                        {
                            let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                            guard.status = format!(
                                "Waiting for {model_name} ({}s) — press Stop to cancel",
                                elapsed.as_secs()
                            );
                            guard.broadcast_global();
                        }
                        heartbeat.as_mut().reset(tokio::time::Instant::now() + Duration::from_secs(20));
                    }
                    ev = rx.recv() => {
                        match ev {
                            Some(StreamEvent::Delta(chunk)) => {
                                last_chunk_at = tokio::time::Instant::now();
                                heartbeat.as_mut().reset(last_chunk_at + Duration::from_secs(20));
                                turn_text.push_str(&chunk);
                                if !tools_enabled {
                                    turn_visible_text.push_str(&chunk);
                                    emit_delta(&st, &chunk);
                                } else {
                                    let visible = tag_filter.push(&chunk);
                                    if !visible.is_empty() {
                                        turn_visible_text.push_str(&visible);
                                        emit_delta(&st, &visible);
                                    }
                                }
                            }
                            Some(StreamEvent::Activity) => {
                                last_chunk_at = tokio::time::Instant::now();
                                heartbeat.as_mut().reset(last_chunk_at + Duration::from_secs(20));
                            }
                            Some(StreamEvent::Stats(s)) => {
                                turn_stats = Some(s.clone());
                                last_stats = Some(s);
                            }
                            Some(StreamEvent::Done) | None => break,
                            Some(StreamEvent::Error(e)) => {
                                err_msg = Some(e);
                                break;
                            }
                        }
                    }
                }
            }
            if tools_enabled && !stopped_early {
                let tail = tag_filter.finish();
                if !tail.is_empty() {
                    turn_visible_text.push_str(&tail);
                    emit_delta(&st, &tail);
                }
            }
            let last_turn_had_visible_prose = !turn_visible_text.trim().is_empty();

            // Cancel the provider request itself (not just the relay): aborting the task drops the
            // in-flight `reqwest` response, closing the connection so no further tokens are billed.
            http_task.abort();
            drop(rx);

            if stopped_early {
                break;
            }

            let output_cutoff =
                err_msg.is_none() && crate::ai::is_output_token_cutoff(turn_stats.as_ref());
            if auto_failover {
                let token_failure = if output_cutoff {
                    Some(crate::ai::TokenFailureKind::OutputTokenLimit)
                } else {
                    err_msg
                        .as_deref()
                        .and_then(crate::ai::classify_token_failure_error)
                };
                let fallback_init_err = current_provider.id != initial_provider_id
                    && !provider_succeeded_any_turn
                    && err_msg.is_some();

                if token_failure.is_some() || fallback_init_err {
                    let reason_str = err_msg.clone().unwrap_or_else(|| {
                        "output token limit reached (finish_reason: length/max_tokens)".to_string()
                    });
                    let reason_tag = match token_failure {
                        Some(crate::ai::TokenFailureKind::QuotaOrRateLimit) => "quota_or_rate_limit",
                        Some(crate::ai::TokenFailureKind::ContextLimit) => "context_limit",
                        Some(crate::ai::TokenFailureKind::OutputTokenLimit) => "output_token_limit",
                        None => "fallback_init_error",
                    };

                    if !turn_visible_text.trim().is_empty() {
                        working_history.push(AiMessage {
                            role: "assistant".to_string(),
                            content: turn_visible_text.clone(),
                        });
                        working_history.push(AiMessage {
                            role: "user".to_string(),
                            content: "[System: The previous response stopped midway due to a token/quota limit. Continue directly from where it left off and complete the remaining task without repeating already-finished text.]".to_string(),
                        });
                        working_history = crate::ai::coalesce_same_role_messages(&working_history);
                    }

                    let already_retried = same_model_retried_step.as_ref()
                        == Some(&(current_provider.id.clone(), step_idx));
                    let can_retry_same = match token_failure {
                        Some(crate::ai::TokenFailureKind::OutputTokenLimit) => {
                            provider_succeeded_any_turn
                                && output_continuations_for_provider == 0
                                && !already_retried
                        }
                        Some(
                            crate::ai::TokenFailureKind::QuotaOrRateLimit
                            | crate::ai::TokenFailureKind::ContextLimit,
                        ) => provider_succeeded_any_turn && !already_retried,
                        None => false,
                    };

                    if can_retry_same {
                        same_model_retried_step =
                            Some((current_provider.id.clone(), step_idx));
                        if token_failure == Some(crate::ai::TokenFailureKind::OutputTokenLimit) {
                            output_continuations_for_provider += 1;
                        }
                        if token_failure == Some(crate::ai::TokenFailureKind::ContextLimit) {
                            working_history =
                                crate::ai::compact_history_for_context_limit(&working_history);
                        }
                        let backoff = match token_failure {
                            Some(crate::ai::TokenFailureKind::QuotaOrRateLimit) => {
                                if cfg!(test) {
                                    Duration::from_millis(25)
                                } else {
                                    let secs = crate::ai::extract_retry_after_secs(&reason_str)
                                        .unwrap_or(2)
                                        .clamp(1, 10);
                                    Duration::from_secs(secs)
                                }
                            }
                            _ => Duration::ZERO,
                        };
                        {
                            let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                            guard.status = format!(
                                "Token/quota limit on {} ({}) — retrying same model (1/1)...",
                                current_provider.name, model_name
                            );
                            let mut tprops = BTreeMap::new();
                            tprops.insert(
                                "provider_kind".into(),
                                format!("{:?}", current_provider.kind),
                            );
                            tprops.insert("reason".into(), reason_tag.to_string());
                            guard.record_telemetry("auto_failover_retry", tprops);
                            guard.broadcast_global();
                        }
                        emit_delta(
                            &st,
                            &format!(
                                "\n\n> *↻ Token/quota limit on **{}** (`{}`) — retrying same model once...*\n\n",
                                current_provider.name, model_name
                            ),
                        );
                        if !backoff.is_zero() {
                            tokio::select! {
                                biased;
                                _ = &mut abort_rx => {
                                    stopped_early = true;
                                    break;
                                }
                                _ = tokio::time::sleep(backoff) => {}
                            }
                        }
                        continue;
                    }

                    failover_errors.push(format!(
                        "{} ({}): {}",
                        current_provider.name, model_name, reason_str
                    ));
                    let next_candidate = {
                        let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                        guard.refresh_configs_from_disk();
                        if token_failure == Some(crate::ai::TokenFailureKind::QuotaOrRateLimit) {
                            guard.record_provider_cooldown(
                                &current_provider.id,
                                crate::ai::extract_retry_after_secs(&reason_str),
                            );
                        }
                        let cooled_down_ids = guard.active_cooldown_ids();
                        build_failover_candidates(
                            &guard.config,
                            &current_provider.id,
                            &tried_provider_ids,
                            &cooled_down_ids,
                            local_only_failover,
                        )
                        .into_iter()
                        .next()
                    };

                    if let Some(next_provider) = next_candidate {
                        let prev_label = format!("{} ({})", current_provider.name, model_name);
                        let prev_kind = format!("{:?}", current_provider.kind);
                        tried_provider_ids.insert(next_provider.id.clone());
                        current_provider = next_provider;
                        model_name = current_provider.model.clone();
                        provider_succeeded_any_turn = false;
                        output_continuations_for_provider = 0;
                        same_model_retried_step = None;

                        if token_failure == Some(crate::ai::TokenFailureKind::ContextLimit) {
                            working_history =
                                crate::ai::compact_history_for_context_limit(&working_history);
                        }
                        let already_handed_off = working_history
                            .last()
                            .is_some_and(|m| m.content.contains("[Failover handoff:"));
                        if (ran_any_tool || !turn_visible_text.trim().is_empty())
                            && !already_handed_off
                        {
                            working_history.push(AiMessage {
                                role: "user".to_string(),
                                content: "[Failover handoff: The previous model ran out of tokens/quota mid-task. Continue solving the user's request from the progress and tool results above without repeating completed steps.]".to_string(),
                            });
                            working_history =
                                crate::ai::coalesce_same_role_messages(&working_history);
                        }

                        {
                            let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                            if let Some(s) = guard.active_streams.get_mut(&conv_id) {
                                s.model = model_name.clone();
                            }
                            if let Some(db) = &guard.db {
                                let _ = db.update_conversation_meta(
                                    conv_id,
                                    None,
                                    &current_provider.id,
                                    &model_name,
                                );
                            }
                            guard.status = format!(
                                "Failover → {} ({}) — continuing task...",
                                current_provider.name, model_name
                            );
                            let mut tprops = BTreeMap::new();
                            tprops.insert("from_provider_kind".into(), prev_kind);
                            tprops.insert(
                                "to_provider_kind".into(),
                                format!("{:?}", current_provider.kind),
                            );
                            tprops.insert("reason".into(), reason_tag.to_string());
                            guard.record_telemetry("auto_failover_switch", tprops);
                            guard.broadcast_global();
                            guard.broadcast(DaemonEvent::StreamProviderSwitched {
                                conversation_id: conv_id,
                                provider_id: current_provider.id.clone(),
                                provider_name: current_provider.name.clone(),
                                model: model_name.clone(),
                            });
                        }
                        emit_delta(
                            &st,
                            &format!(
                                "\n\n> *⇄ Switched to **{}** (`{}`) after token/quota exhaustion on {} — continuing task...*\n\n",
                                current_provider.name, model_name, prev_label
                            ),
                        );
                        continue;
                    }

                    err_msg = Some(if local_only_failover {
                        format!(
                            "Auto-Failover stopped because local-only Agent routing prevented switching to a cloud provider:\n- {}",
                            failover_errors.join("\n- ")
                        )
                    } else if failover_errors.len() == 1 {
                        format!(
                            "{reason_str} — Auto-Failover retried once, but no other configured provider is available (add a backup provider API key in Settings)."
                        )
                    } else {
                        format!(
                            "Auto-Failover exhausted all configured providers:\n- {}",
                            failover_errors.join("\n- ")
                        )
                    });
                    break;
                }
            }

            if err_msg.is_none() && !output_cutoff {
                provider_succeeded_any_turn = true;
            }

            if !tools_enabled || err_msg.is_some() {
                break;
            }

            let calls = crate::agent::parse_tool_calls(&turn_text);
            if calls.is_empty() {
                if ran_any_tool && !last_turn_had_visible_prose {
                    emit_delta(
                        &st,
                        "\n\n> *(Tool execution finished, but the model did not write a follow-up summary — press Retry or switch models for detailed analysis.)*\n",
                    );
                } else if !turn_text.trim().is_empty() && !last_turn_had_visible_prose {
                    saw_malformed_tool_block = true;
                }
                break;
            }

            let mut combined_tool_results = String::new();
            let mut turn_ran_new_tool = false;
            for call in &calls {
                let call_started = std::time::Instant::now();
                let started_at_ms = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
                let mut trace_node = crate::agent::ToolTraceNode {
                    step: next_trace_step,
                    tool: call.tool.chars().take(64).collect(),
                    summary: crate::agent::summarize_tool_call(call)
                        .chars()
                        .take(240)
                        .collect(),
                    purpose: call
                        .purpose
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                        .unwrap_or_else(|| format!("Run {}", call.tool.replace('_', " ")))
                        .chars()
                        .take(180)
                        .collect(),
                    status: "preparing".to_string(),
                    turn: step_idx + 1,
                    domain: crate::agent::classify_tool_domain(&call.tool, &call.args).to_string(),
                    risk: String::new(),
                    target: crate::agent::extract_tool_target(&call.tool, &call.args),
                    args_preview: crate::agent::format_args_preview(&call.args),
                    output_preview: String::new(),
                    output_bytes: 0,
                    truncated: false,
                    started_at_ms,
                    duration_ms: None,
                };
                next_trace_step += 1;
                publish_tool_trace(&st, conv_id, &trace_node);
                let sig = format!("{}::{}", call.tool, call.args);
                if seen_tool_signatures.contains(&sig) {
                    trace_node.status = "skipped".to_string();
                    trace_node.risk = "auto".to_string();
                    trace_node.duration_ms = Some(call_started.elapsed().as_millis() as u64);
                    let skip_msg = "Duplicate invocation skipped — reusing prior output.";
                    let (prev, bytes, trunc) =
                        crate::agent::truncate_trace_output_preview(skip_msg);
                    trace_node.output_preview = prev;
                    trace_node.output_bytes = bytes;
                    trace_node.truncated = trunc;
                    publish_tool_trace(&st, conv_id, &trace_node);
                    combined_tool_results.push_str(&format!(
                        "<tool_result tool=\"{}\" status=\"skipped\">\nYou already executed this exact tool call above. Use the previous output to give the user a complete final answer now.\n</tool_result>\n",
                        call.tool
                    ));
                    continue;
                }
                turn_ran_new_tool = true;
                ran_any_tool = true;
                let summary = crate::agent::summarize_tool_call(call);
                let mcp_target = if crate::mcp::is_mcp_tool(&call.tool) {
                    mcp_tools
                        .iter()
                        .find(|t| t.qualified_name == call.tool)
                        .and_then(|info| {
                            mcp_servers
                                .iter()
                                .find(|s| s.id == info.server_id && s.enabled)
                                .map(|srv| (info, srv))
                        })
                } else {
                    None
                };
                let risk = if crate::mcp::is_mcp_tool(&call.tool) {
                    match mcp_target {
                        Some((info, _)) if info.auto_approve => crate::agent::CommandRisk::AutoAllow,
                        Some((info, _)) => crate::agent::CommandRisk::NeedsApproval(format!(
                            "Invoke MCP tool '{}' on server '{}'",
                            info.tool_name, info.server_name
                        )),
                        None => crate::agent::CommandRisk::Blocked(format!(
                            "MCP tool '{}' is unavailable or its server is disabled.",
                            call.tool
                        )),
                    }
                } else {
                    crate::agent::classify_tool_call_with_policy(
                        call,
                        agent_mode,
                        web_search_enabled,
                    )
                };
                trace_node.risk = match &risk {
                    crate::agent::CommandRisk::Blocked(_) => "blocked",
                    crate::agent::CommandRisk::NeedsApproval(_) => "approval",
                    crate::agent::CommandRisk::AutoAllow => "auto",
                }
                .to_string();

                let outcome_str = match risk {
                    crate::agent::CommandRisk::Blocked(reason) => {
                        trace_node.status = "blocked".to_string();
                        trace_node.duration_ms = Some(call_started.elapsed().as_millis() as u64);
                        let (prev, bytes, trunc) =
                            crate::agent::truncate_trace_output_preview(&reason);
                        trace_node.output_preview = prev;
                        trace_node.output_bytes = bytes;
                        trace_node.truncated = trunc;
                        publish_tool_trace(&st, conv_id, &trace_node);
                        let card = crate::agent::format_tool_card_markdown(call, "blocked", &reason);
                        emit_delta(&st, &card);
                        format!(
                            "<tool_result tool=\"{}\" status=\"blocked\">\n{reason}\n</tool_result>\n",
                            call.tool
                        )
                    }
                    crate::agent::CommandRisk::NeedsApproval(reason) => {
                        trace_node.status = "awaiting_approval".to_string();
                        publish_tool_trace(&st, conv_id, &trace_node);
                        let (req_id, resp_rx) = {
                            let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                            let id = guard.next_agent_prompt_id;
                            guard.next_agent_prompt_id += 1;
                            let conv_title = resolve_conv_title(&guard, conv_id);
                            let (ptx, prx) = oneshot::channel();
                            guard.pending_agent_prompts.push((
                                crate::agent::AgentPromptRequest {
                                    request_id: id,
                                    conversation_id: conv_id,
                                    conversation_title: conv_title,
                                    kind: crate::agent::AgentPromptKind::Approval,
                                    title: format!("Approve {}", call.tool),
                                    detail: reason.clone(),
                                    command: summary.clone(),
                                },
                                ptx,
                            ));
                            guard.status = format!("Waiting for approval: {summary}");
                            guard.broadcast_global();
                            (id, prx)
                        };
                        eprintln!(
                            "[{}] agent prompt pending kind=approval conversation_id={} tool={}",
                            chrono::Utc::now().to_rfc3339(),
                            conv_id,
                            call.tool
                        );

                        let (approved, approval_timed_out) =
                            match wait_for_agent_prompt(
                                &mut abort_rx,
                                resp_rx,
                                Duration::from_secs(AGENT_PROMPT_TIMEOUT_SECS),
                            )
                            .await
                            {
                                AgentPromptWait::Response((ok, _)) => (ok, false),
                                AgentPromptWait::TimedOut => (false, true),
                                AgentPromptWait::Aborted => {
                                    stopped_early = true;
                                    (false, false)
                                }
                                AgentPromptWait::ResponderDropped => (false, false),
                            };

                        {
                            let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                            let before = guard.pending_agent_prompts.len();
                            guard
                                .pending_agent_prompts
                                .retain(|(req, _)| req.request_id != req_id);
                            if guard.pending_agent_prompts.len() != before {
                                guard.broadcast_global();
                            }
                        }
                        if approval_timed_out {
                            eprintln!(
                                "[{}] agent prompt expired kind=approval conversation_id={} tool={}",
                                chrono::Utc::now().to_rfc3339(),
                                conv_id,
                                call.tool
                            );
                        }

                        if stopped_early {
                            trace_node.status = "stopped".to_string();
                            trace_node.duration_ms =
                                Some(call_started.elapsed().as_millis() as u64);
                            let (prev, bytes, trunc) =
                                crate::agent::truncate_trace_output_preview("Stopped by user.");
                            trace_node.output_preview = prev;
                            trace_node.output_bytes = bytes;
                            trace_node.truncated = trunc;
                            publish_tool_trace(&st, conv_id, &trace_node);
                            break;
                        }

                        if !approved {
                            let (status, reason) = if approval_timed_out {
                                (
                                    "timeout",
                                    format!(
                                        "Approval expired after {AGENT_PROMPT_TIMEOUT_SECS}s without a response."
                                    ),
                                )
                            } else {
                                ("rejected", "Rejected by user.".to_string())
                            };
                            trace_node.status = if approval_timed_out {
                                "timed_out".to_string()
                            } else {
                                "rejected".to_string()
                            };
                            trace_node.duration_ms =
                                Some(call_started.elapsed().as_millis() as u64);
                            let (prev, bytes, trunc) =
                                crate::agent::truncate_trace_output_preview(&reason);
                            trace_node.output_preview = prev;
                            trace_node.output_bytes = bytes;
                            trace_node.truncated = trunc;
                            publish_tool_trace(&st, conv_id, &trace_node);
                            let card = crate::agent::format_tool_card_markdown(
                                call,
                                status,
                                &reason,
                            );
                            emit_delta(&st, &card);
                            format!(
                                "<tool_result tool=\"{}\" status=\"{status}\">\n{reason} Requested action: `{summary}`.\n</tool_result>\n",
                                call.tool,
                            )
                        } else {
                            trace_node.status = "running".to_string();
                            publish_tool_trace(&st, conv_id, &trace_node);
                            {
                                let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                                guard.status =
                                    format!("Running (step {}): {summary}", step_idx + 1);
                                guard.broadcast_global();
                            }
                            let (status_tag, raw_out, xml_res) = if let Some((info, srv)) = mcp_target {
                                run_mcp_tool_with_abort(
                                    &client,
                                    srv,
                                    &info.tool_name,
                                    call,
                                    &mut abort_rx,
                                    &mut stopped_early,
                                )
                                .await
                            } else {
                                run_agent_tool_with_ssh_prompt(
                                    &st,
                                    conv_id,
                                    call,
                                    &summary,
                                    &mut trace_node,
                                    &mut abort_rx,
                                    &mut stopped_early,
                                )
                                .await
                            };
                            trace_node.status = if stopped_early {
                                "stopped".to_string()
                            } else {
                                status_tag.to_string()
                            };
                            trace_node.duration_ms =
                                Some(call_started.elapsed().as_millis() as u64);
                            let trace_out = if stopped_early && raw_out.is_empty() {
                                "Stopped by user."
                            } else {
                                raw_out.as_str()
                            };
                            let (prev, bytes, trunc) =
                                crate::agent::truncate_trace_output_preview(trace_out);
                            trace_node.output_preview = prev;
                            trace_node.output_bytes = bytes;
                            trace_node.truncated = trunc;
                            publish_tool_trace(&st, conv_id, &trace_node);
                            if !stopped_early {
                                if status_tag == "ok" {
                                    // An approved command likely mutated state; allow follow-up reads to re-run.
                                    seen_tool_signatures.clear();
                                }
                                let mut tprops = BTreeMap::new();
                                tprops.insert("tool".into(), call.tool.clone());
                                tprops.insert("status".into(), status_tag.to_string());
                                st.lock()
                                    .unwrap_or_else(|e| e.into_inner())
                                    .record_telemetry("tool_executed", tprops);
                                let card = crate::agent::format_tool_card_markdown(
                                    call,
                                    status_tag,
                                    &raw_out,
                                );
                                emit_delta(&st, &card);
                            }
                            xml_res
                        }
                    }
                    crate::agent::CommandRisk::AutoAllow => {
                        trace_node.status = "running".to_string();
                        publish_tool_trace(&st, conv_id, &trace_node);
                        {
                            let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                            guard.status =
                                format!("Running (step {}): {summary}", step_idx + 1);
                            guard.broadcast_global();
                        }
                        let (status_tag, raw_out, xml_res) = if let Some((info, srv)) = mcp_target {
                            run_mcp_tool_with_abort(
                                &client,
                                srv,
                                &info.tool_name,
                                call,
                                &mut abort_rx,
                                &mut stopped_early,
                            )
                            .await
                        } else {
                            run_agent_tool_with_ssh_prompt(
                                &st,
                                conv_id,
                                call,
                                &summary,
                                &mut trace_node,
                                &mut abort_rx,
                                &mut stopped_early,
                            )
                            .await
                        };
                        trace_node.status = if stopped_early {
                            "stopped".to_string()
                        } else {
                            status_tag.to_string()
                        };
                        trace_node.duration_ms = Some(call_started.elapsed().as_millis() as u64);
                        let trace_out = if stopped_early && raw_out.is_empty() {
                            "Stopped by user."
                        } else {
                            raw_out.as_str()
                        };
                        let (prev, bytes, trunc) =
                            crate::agent::truncate_trace_output_preview(trace_out);
                        trace_node.output_preview = prev;
                        trace_node.output_bytes = bytes;
                        trace_node.truncated = trunc;
                        publish_tool_trace(&st, conv_id, &trace_node);
                        if !stopped_early {
                            if status_tag == "ok" {
                                if crate::agent::tool_call_may_mutate_state(call) {
                                    seen_tool_signatures.clear();
                                } else {
                                    seen_tool_signatures.insert(sig.clone());
                                }
                            }
                            let mut tprops = BTreeMap::new();
                            tprops.insert("tool".into(), call.tool.clone());
                            tprops.insert("status".into(), status_tag.to_string());
                            st.lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .record_telemetry("tool_executed", tprops);
                            let card = crate::agent::format_tool_card_markdown(
                                call,
                                status_tag,
                                &raw_out,
                            );
                            emit_delta(&st, &card);
                        }
                        xml_res
                    }
                };

                if stopped_early {
                    break;
                }
                combined_tool_results.push_str(&outcome_str);
            }

            if stopped_early {
                break;
            }
            if !turn_ran_new_tool {
                consecutive_dup_turns += 1;
                if consecutive_dup_turns >= 2 {
                    emit_delta(
                        &st,
                        "\n\n> *(Stopped repeating identical tool call — switch models if the reply is incomplete.)*\n",
                    );
                    break;
                }
            } else {
                consecutive_dup_turns = 0;
            }

            emit_delta(&st, "\n");
            working_history.push(AiMessage {
                role: "assistant".to_string(),
                content: turn_text,
            });
            working_history.push(AiMessage {
                role: "user".to_string(),
                content: combined_tool_results,
            });
            working_history = crate::ai::coalesce_same_role_messages(&working_history);
            step_idx += 1;
        }

        // Clear any leftover pending prompts belonging to this conversation on exit.
        {
            let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
            let before = guard.pending_agent_prompts.len();
            guard
                .pending_agent_prompts
                .retain(|(req, _)| req.conversation_id != conv_id);
            if guard.pending_agent_prompts.len() != before {
                guard.broadcast_global();
            }
        }

        let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
        let Some(stream) = guard.active_streams.remove(&conv_id) else {
            // Conversation was deleted while streaming; do not pollute status or emit zombie events
            return;
        };
        let accumulated = if tools_enabled {
            crate::agent::strip_tool_calls(&stream.accumulated_reply)
        } else {
            stream.accumulated_reply
        };

        if !stopped_early
            && err_msg.is_none()
            && accumulated.trim().is_empty()
            && stream.tool_trace.is_empty()
        {
            err_msg = Some(if saw_malformed_tool_block {
                format!(
                    "Model `{model_name}` emitted a malformed tool call that could not be parsed. Retry or switch models."
                )
            } else if let Some(reason) = last_stats
                .as_ref()
                .and_then(|s| s.finish_reason.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                format!(
                    "Model `{model_name}` returned no text (finish_reason: {reason}). Retry or switch models."
                )
            } else {
                format!(
                    "Model `{model_name}` returned an empty response. Retry or switch models."
                )
            });
        }

        let mut final_text = if let Some(ref err) = err_msg {
            let mut eprops = BTreeMap::new();
            eprops.insert("provider_kind".into(), format!("{:?}", current_provider.kind));
            eprops.insert(
                "category".into(),
                crate::telemetry::classify_api_error(err).to_string(),
            );
            guard.record_telemetry("api_error_category", eprops);
            guard.status = format!("Request failed: {err}");
            if accumulated.is_empty() {
                format!("[Error: {err}]")
            } else {
                format!("{accumulated}\n\n[Error: {err}]")
            }
        } else if stopped_early {
            guard.status = "Stopped".to_string();
            if !accumulated.trim().is_empty() {
                let stats_ref = last_stats.get_or_insert_with(ResponseStats::default);
                stats_ref.finish_reason = Some("stopped".to_string());
            }
            // Partial tokens are kept as the reply; an empty stop stores nothing, so no
            // placeholder text is ever persisted or sent back to the model.
            accumulated
        } else {
            if let Some(ref s) = last_stats {
                let summary = s.format_compact();
                if !summary.is_empty() {
                    guard.status = format!("Done • {summary}");
                } else {
                    guard.status = "Done".to_string();
                }
            } else {
                guard.status = "Done".to_string();
            }
            accumulated
        };
        if let Some(trace_block) = crate::agent::format_tool_trace_block(&stream.tool_trace) {
            final_text.push_str(&trace_block);
        }

        let stats_json = last_stats
            .as_ref()
            .and_then(|s| serde_json::to_string(s).ok());
        if err_msg.is_none() {
            if !stopped_early {
                guard.last_stream_finished_at = Some(std::time::Instant::now());
            }
            if let Some(db) = &guard.db {
                if final_text.trim().is_empty() {
                    // Stopped before the first token: nothing to persist.
                } else if stream.is_regenerate {
                    let _ = db.upsert_regenerated_assistant(
                        conv_id,
                        &final_text,
                        Some(&model_name),
                        stats_json.as_deref(),
                    );
                } else {
                    let _ = db.add_message_with_meta(
                        conv_id,
                        "assistant",
                        &final_text,
                        Some(&model_name),
                        stats_json.as_deref(),
                    );
                }
            }
        }

        guard.broadcast(DaemonEvent::StreamFinished {
            conversation_id: conv_id,
            model: model_name,
            final_text,
            stats: last_stats,
            error: err_msg,
        });
        guard.broadcast_global();
        // Interaction-driven telemetry: ship the chat / tool / error events right after each reply.
        let flush_target = guard.telemetry_flush_target();
        drop(guard);
        if let Some((tel, ep, id, fe)) = flush_target {
            rt.spawn(async move {
                let _ = tel.flush(&tel_http, &ep, &id, fe).await;
            });
        }
    });
}

fn resolve_conv_title(core: &DaemonCore, conv_id: i64) -> String {
    core.active_streams
        .get(&conv_id)
        .map(|s| s.title.clone())
        .or_else(|| {
            core.db
                .as_ref()
                .and_then(|d| d.get_conversation(conv_id).ok().flatten())
                .map(|c| c.title)
        })
        .unwrap_or_else(|| format!("Chat #{conv_id}"))
}

enum AgentPromptWait<T> {
    Response(T),
    ResponderDropped,
    TimedOut,
    Aborted,
}

async fn wait_for_agent_prompt<T>(
    abort_rx: &mut oneshot::Receiver<()>,
    response_rx: oneshot::Receiver<T>,
    timeout: Duration,
) -> AgentPromptWait<T> {
    tokio::select! {
        biased;
        _ = &mut *abort_rx => AgentPromptWait::Aborted,
        response = response_rx => response
            .map(AgentPromptWait::Response)
            .unwrap_or(AgentPromptWait::ResponderDropped),
        _ = tokio::time::sleep(timeout) => {
            AgentPromptWait::TimedOut
        }
    }
}

/// Runs a single agent tool call, transparently pausing for an interactive SSH password prompt
/// (up to 3 attempts) if a remote host rejects passwordless (`BatchMode=yes`) authentication.
fn publish_tool_trace(
    core: &Arc<Mutex<DaemonCore>>,
    conversation_id: i64,
    node: &crate::agent::ToolTraceNode,
) {
    core.lock()
        .unwrap_or_else(|e| e.into_inner())
        .update_tool_trace(conversation_id, node.clone());
}

async fn run_mcp_tool_with_abort(
    http: &reqwest::Client,
    server: &crate::mcp::McpServerConfig,
    tool_name: &str,
    call: &crate::agent::ToolCall,
    abort_rx: &mut oneshot::Receiver<()>,
    stopped_early: &mut bool,
) -> (&'static str, String, String) {
    let outcome = tokio::select! {
        biased;
        _ = &mut *abort_rx => {
            *stopped_early = true;
            return ("cancelled", String::new(), String::new());
        }
        out = crate::mcp::call_mcp_tool(http, server, tool_name, &call.args) => out,
    };
    match outcome {
        crate::agent::ToolOutcome::Completed { ok, output } => {
            let tag = if ok { "ok" } else { "error" };
            let xml = format!(
                "<tool_result tool=\"{}\" status=\"{tag}\">\n{output}\n</tool_result>\n",
                call.tool,
            );
            (tag, output, xml)
        }
        _ => (
            "error",
            "Unexpected MCP tool state".to_string(),
            format!(
                "<tool_result tool=\"{}\" status=\"error\">\nUnexpected MCP tool state\n</tool_result>\n",
                call.tool
            ),
        ),
    }
}

async fn run_agent_tool_with_ssh_prompt(
    st: &Arc<Mutex<DaemonCore>>,
    conv_id: i64,
    call: &crate::agent::ToolCall,
    summary: &str,
    trace_node: &mut crate::agent::ToolTraceNode,
    abort_rx: &mut oneshot::Receiver<()>,
    stopped_early: &mut bool,
) -> (&'static str, String, String) {
    let mut ssh_passwords: BTreeMap<String, String> = BTreeMap::new();
    let mut failed_attempts: BTreeMap<String, usize> = BTreeMap::new();

    let mut outcome = tokio::select! {
        biased;
        _ = &mut *abort_rx => {
            *stopped_early = true;
            return ("cancelled", String::new(), String::new());
        }
        out = crate::agent::execute_tool_call_with_ssh_passwords(call, &ssh_passwords) => out,
    };

    const MAX_PER_HOP_FAILURES: usize = 3;
    const MAX_TOTAL_SSH_PROMPTS: usize = 9;
    for _ in 0..MAX_TOTAL_SSH_PROMPTS {
        match outcome {
            crate::agent::ToolOutcome::Completed { ok, output } => {
                let tag = if ok { "ok" } else { "error" };
                let xml = format!(
                    "<tool_result tool=\"{}\" status=\"{tag}\">\n{output}\n</tool_result>\n",
                    call.tool,
                );
                return (tag, output, xml);
            }
            crate::agent::ToolOutcome::NeedsSshPassword {
                host: hop_label,
                prompt_key,
                retry,
                prompt,
            } => {
                let detail = if retry {
                    ssh_passwords.remove(&prompt_key);
                    let count = failed_attempts.entry(prompt_key.clone()).or_insert(0);
                    *count += 1;
                    if *count >= MAX_PER_HOP_FAILURES {
                        let msg = format!(
                            "SSH authentication failed for `{hop_label}` after {MAX_PER_HOP_FAILURES} password attempts."
                        );
                        crate::logging::log_warn(
                            "ssh",
                            &format!("conv={conv_id} hop={hop_label} failed after {MAX_PER_HOP_FAILURES} attempts"),
                        );
                        let xml = format!(
                            "<tool_result tool=\"{}\" status=\"error\">\n{msg}\n</tool_result>\n",
                            call.tool
                        );
                        return ("error", msg, xml);
                    }
                    format!(
                        "Authentication failed for `{hop_label}` — check password and try again (attempt {}/{MAX_PER_HOP_FAILURES})",
                        *count + 1
                    )
                } else {
                    prompt
                };

                trace_node.status = "awaiting_password".to_string();
                publish_tool_trace(st, conv_id, trace_node);
                let (req_id, resp_rx) = {
                    let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                    let id = guard.next_agent_prompt_id;
                    guard.next_agent_prompt_id += 1;
                    let conv_title = resolve_conv_title(&guard, conv_id);
                    let (ptx, prx) = oneshot::channel();
                    guard.pending_agent_prompts.push((
                        crate::agent::AgentPromptRequest {
                            request_id: id,
                            conversation_id: conv_id,
                            conversation_title: conv_title,
                            kind: crate::agent::AgentPromptKind::SshPassword,
                            title: format!("SSH Password for {hop_label}"),
                            detail,
                            command: summary.to_string(),
                        },
                        ptx,
                    ));
                    guard.status = format!("SSH password required for {hop_label}");
                    guard.broadcast_global();
                    (id, prx)
                };
                crate::logging::log_info(
                    "ssh",
                    &format!("agent prompt pending kind=ssh_password conv={conv_id} hop={hop_label} tool={}", call.tool),
                );
                eprintln!(
                    "[{}] agent prompt pending kind=ssh_password conversation_id={} tool={}",
                    chrono::Utc::now().to_rfc3339(),
                    conv_id,
                    call.tool
                );

                let (secret_opt, password_prompt_timed_out) = match wait_for_agent_prompt(
                    abort_rx,
                    resp_rx,
                    Duration::from_secs(AGENT_PROMPT_TIMEOUT_SECS),
                )
                .await
                {
                    AgentPromptWait::Response((ok, secret)) => {
                        (if ok { secret } else { None }, false)
                    }
                    AgentPromptWait::TimedOut => (None, true),
                    AgentPromptWait::Aborted => {
                        *stopped_early = true;
                        (None, false)
                    }
                    AgentPromptWait::ResponderDropped => (None, false),
                };

                {
                    let mut guard = st.lock().unwrap_or_else(|e| e.into_inner());
                    let before = guard.pending_agent_prompts.len();
                    guard
                        .pending_agent_prompts
                        .retain(|(req, _)| req.request_id != req_id);
                    if guard.pending_agent_prompts.len() != before {
                        guard.broadcast_global();
                    }
                }
                if password_prompt_timed_out {
                    crate::logging::log_warn(
                        "ssh",
                        &format!("agent prompt expired kind=ssh_password conv={conv_id} hop={hop_label} tool={}", call.tool),
                    );
                    eprintln!(
                        "[{}] agent prompt expired kind=ssh_password conversation_id={} tool={}",
                        chrono::Utc::now().to_rfc3339(),
                        conv_id,
                        call.tool
                    );
                }

                if *stopped_early {
                    return ("cancelled", String::new(), String::new());
                }

                let Some(secret) = secret_opt.filter(|s| !s.is_empty()) else {
                    let (status, msg) = if password_prompt_timed_out {
                        (
                            "timeout",
                            format!(
                                "SSH password prompt for `{hop_label}` expired after {AGENT_PROMPT_TIMEOUT_SECS}s without a response."
                            ),
                        )
                    } else {
                        (
                            "cancelled",
                            format!("User cancelled SSH password prompt for `{hop_label}`."),
                        )
                    };
                    let xml = format!(
                        "<tool_result tool=\"{}\" status=\"{status}\">\n{msg}\n</tool_result>\n",
                        call.tool,
                    );
                    return (status, msg, xml);
                };

                ssh_passwords.insert(prompt_key, secret);
                trace_node.status = "running".to_string();
                publish_tool_trace(st, conv_id, trace_node);
                outcome = tokio::select! {
                    biased;
                    _ = &mut *abort_rx => {
                        *stopped_early = true;
                        return ("cancelled", String::new(), String::new());
                    }
                    out = crate::agent::execute_tool_call_with_ssh_passwords(call, &ssh_passwords) => out,
                };
            }
        }
    }

    match outcome {
        crate::agent::ToolOutcome::Completed { ok, output } => {
            let tag = if ok { "ok" } else { "error" };
            let xml = format!(
                "<tool_result tool=\"{}\" status=\"{tag}\">\n{output}\n</tool_result>\n",
                call.tool,
            );
            (tag, output, xml)
        }
        crate::agent::ToolOutcome::NeedsSshPassword { host, .. } => {
            let msg = format!(
                "SSH authentication failed for `{host}` after {MAX_TOTAL_SSH_PROMPTS} password prompts."
            );
            let xml = format!(
                "<tool_result tool=\"{}\" status=\"error\">\n{msg}\n</tool_result>\n",
                call.tool
            );
            ("error", msg, xml)
        }
    }
}

/// Builds the message list sent to a provider from stored chat rows: drops legacy `[Stopped]`
/// placeholders and empty turns, then merges consecutive same-role turns (left behind by failed
/// or stopped requests) so every provider receives a strictly alternating conversation.
fn history_for_model(rows: Vec<ChatMessage>) -> Vec<AiMessage> {
    let msgs: Vec<AiMessage> = rows
        .into_iter()
        .filter(|m| {
            let t = m.content.trim();
            !t.is_empty() && !(m.role == "assistant" && t == "[Stopped]")
        })
        .map(|m| AiMessage {
            role: m.role,
            content: crate::agent::strip_tool_trace_blocks(&m.content),
        })
        .collect();
    crate::ai::coalesce_same_role_messages(&msgs)
}

#[derive(Clone)]
pub struct DaemonHandle {
    tx: mpsc::UnboundedSender<DaemonCmd>,
}

impl DaemonHandle {
    pub fn from_sender(tx: mpsc::UnboundedSender<DaemonCmd>) -> Self {
        Self { tx }
    }

    pub fn send(&self, cmd: DaemonCmd) {
        let _ = self.tx.send(cmd);
    }
}

fn default_true() -> bool {
    true
}

/// True when the running daemon's executable was replaced or removed on disk since startup
/// (an upgrade), so a newer client may restart it even while it is busy. The first call records
/// the binary's identity.
fn daemon_binary_replaced() -> bool {
    use std::sync::OnceLock;
    use std::time::SystemTime;
    fn identity() -> Option<(PathBuf, Option<SystemTime>)> {
        let exe = std::env::current_exe().ok()?;
        let mtime = fs::metadata(&exe).and_then(|m| m.modified()).ok();
        Some((exe, mtime))
    }
    static STARTUP: OnceLock<Option<(PathBuf, Option<SystemTime>)>> = OnceLock::new();
    let startup = STARTUP.get_or_init(identity);
    let Some((path, mtime)) = startup else {
        return false;
    };
    // A rename-over install changes the mtime; a removed binary fails the lookup.
    fs::metadata(path).and_then(|m| m.modified()).ok() != *mtime
}

pub fn connect_or_spawn_daemon(
    role: ClientKind,
) -> Result<(DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>)> {
    let sock = daemon_socket_path();
    if let Some(parent) = sock.parent() {
        let _ = ensure_private_dir(parent);
    }

    let mut stream = try_connect_matching_build(&sock)?;
    if stream.is_none() {
        let spawn_lock = sock.with_extension("spawn.lock");
        let mut _spawn_guard = None;
        for _ in 0..40 {
            if try_acquire_pid_lock(&spawn_lock)? {
                _spawn_guard = Some(LockFileGuard {
                    lock_path: spawn_lock.clone(),
                    sock_path: None,
                });
                break;
            }
            thread::sleep(Duration::from_millis(25));
            if let Ok(Some(s)) = try_connect_matching_build(&sock) {
                stream = Some(s);
                break;
            }
        }
        if stream.is_none() {
            // Re-check inside spawn lock before launching a new daemon
            stream = try_connect_matching_build(&sock)?;
        }
        if stream.is_none() {
            spawn_daemon_process()?;
            for _ in 0..60 {
                thread::sleep(Duration::from_millis(25));
                if let Ok(Some(s)) = try_connect_matching_build(&sock) {
                    stream = Some(s);
                    break;
                }
            }
        }
    }

    let stream = stream.context("timed out waiting for shared hyprpilotd daemon")?;
    let mut write_stream = stream.try_clone()?;

    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<DaemonCmd>();
    let (ev_tx, ev_rx) = mpsc::unbounded_channel::<DaemonEvent>();

    let handshake = DaemonCmd::Handshake {
        build_id: BUILD_ID.to_string(),
        client_kind: role,
    };
    if let Ok(mut line) = serde_json::to_string(&handshake) {
        line.push('\n');
        let _ = write_stream.write_all(line.as_bytes());
        let _ = write_stream.flush();
    }

    thread::spawn(move || {
        while let Some(cmd) = cmd_rx.blocking_recv() {
            let Ok(mut line) = serde_json::to_string(&cmd) else {
                continue;
            };
            line.push('\n');
            if write_stream.write_all(line.as_bytes()).is_err() {
                break;
            }
            let _ = write_stream.flush();
        }
    });

    thread::spawn(move || {
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        while reader.read_line(&mut line).is_ok() {
            if line.is_empty() {
                break;
            }
            if let Ok(ev) = serde_json::from_str::<DaemonEvent>(line.trim()) {
                let _ = ev_tx.send(ev);
            }
            line.clear();
        }
        let _ = ev_tx.send(DaemonEvent::Disconnected);
    });

    Ok((DaemonHandle { tx: cmd_tx }, ev_rx))
}

/// Read one newline-delimited line directly from [`LocalStream`] without `BufReader` over-read.
fn read_line_unbuffered(stream: &mut LocalStream) -> Option<String> {
    let mut bytes = Vec::with_capacity(128);
    let mut byte = [0u8; 1];
    loop {
        match stream.read(&mut byte) {
            Ok(0) | Err(_) => return None,
            Ok(_) => {
                if byte[0] == b'\n' {
                    break;
                }
                bytes.push(byte[0]);
                if bytes.len() > 8192 {
                    return None;
                }
            }
        }
    }
    String::from_utf8(bytes).ok()
}

fn try_connect_matching_build(sock: &std::path::Path) -> Result<Option<LocalStream>> {
    let Ok(mut stream) = LocalStream::connect(sock) else {
        return Ok(None);
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
    let first_opt = read_line_unbuffered(&mut stream);
    let _ = stream.set_read_timeout(None);
    let Some(first) = first_opt else {
        return Ok(None);
    };
    if let Ok(DaemonEvent::Hello {
        build_id,
        replaceable,
    }) = serde_json::from_str::<DaemonEvent>(first.trim())
    {
        if build_id == BUILD_ID {
            return Ok(Some(stream));
        }
        if !replaceable {
            // A different install (e.g. a dev build next to ~/.local/bin) is serving other
            // clients or streaming. Share it instead of killing their work; two builds would
            // otherwise replace each other's daemon forever. Unknown events are ignored.
            return Ok(Some(stream));
        }
        // Stale daemon from an older build: ask it to shut down cleanly and wait for exit.
        if let Ok(mut quit_line) = serde_json::to_string(&DaemonCmd::QuitDaemon { force: false }) {
            quit_line.push('\n');
            let _ = stream.write_all(quit_line.as_bytes());
            let _ = stream.flush();
        }
        drop(stream);
        for _ in 0..40 {
            if !sock.exists() {
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        return Ok(None);
    }
    Ok(None)
}

/// Asks a running `hyprpilotd` instance to checkpoint and shut down so a newly updated daemon
/// binary can launch cleanly on next connect or restart. Best-effort and never blocks long.
pub fn stop_running_daemon_for_upgrade() {
    let sock = daemon_socket_path();
    let Ok(mut stream) = LocalStream::connect(&sock) else {
        return;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    let _ = read_line_unbuffered(&mut stream);
    let _ = stream.set_read_timeout(None);
    if let Ok(mut quit_line) = serde_json::to_string(&DaemonCmd::QuitDaemon { force: true }) {
        quit_line.push('\n');
        let _ = stream.write_all(quit_line.as_bytes());
        let _ = stream.flush();
    }
    drop(stream);
    for _ in 0..20 {
        if !sock.exists() {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

fn open_daemon_log(dir: &Path) -> Result<fs::File> {
    crate::logging::open_active_log_file(dir)
}

fn daemon_log_stderr() -> Result<Stdio> {
    let file = open_daemon_log(&crate::storage::config::daemon_log_dir())?;
    Ok(Stdio::from(file))
}

fn spawn_daemon_process() -> Result<()> {
    let exe = std::env::current_exe()?;
    let daemon_name = crate::platform::fs::binary_filename("hyprpilotd");
    let daemon_bin = exe
        .parent()
        .map(|d| d.join(&daemon_name))
        .filter(|p| p.exists());

    let mut cmd = if let Some(bin) = daemon_bin {
        Command::new(bin)
    } else {
        let mut c = Command::new(exe);
        c.arg("--daemon");
        c
    };
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(daemon_log_stderr()?);
    crate::platform::process::detach_command(&mut cmd);
    let mut child = cmd.spawn().context("failed to spawn hyprpilotd daemon")?;
    // Reap the child so a daemon that exits (e.g. because another one already holds the
    // lock) does not linger as a zombie for the lifetime of this client.
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn daemon_log_is_private_and_rotates_above_the_size_limit() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "hyprpilot-daemon-log-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir(&dir).unwrap();
        fs::write(
            dir.join(crate::logging::ACTIVE_LOG_FILENAME),
            vec![b'x'; crate::logging::MAX_DAEMON_LOG_BYTES as usize + 1],
        )
        .unwrap();

        drop(open_daemon_log(&dir).unwrap());

        let gz_files: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".log.gz"))
            .collect();
        assert_eq!(gz_files.len(), 1);
        assert_eq!(
            fs::metadata(dir.join(crate::logging::ACTIVE_LOG_FILENAME))
                .unwrap()
                .len(),
            0
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(dir.join(crate::logging::ACTIVE_LOG_FILENAME))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn agent_prompt_wait_times_out_without_a_response() {
        let (_abort_tx, mut abort_rx) = oneshot::channel();
        let (_response_tx, response_rx) = oneshot::channel::<bool>();

        assert!(matches!(
            wait_for_agent_prompt(&mut abort_rx, response_rx, Duration::from_millis(10)).await,
            AgentPromptWait::TimedOut
        ));
    }

    #[tokio::test]
    async fn agent_prompt_wait_returns_a_response() {
        let (_abort_tx, mut abort_rx) = oneshot::channel();
        let (response_tx, response_rx) = oneshot::channel();
        response_tx.send(true).unwrap();

        assert!(matches!(
            wait_for_agent_prompt(&mut abort_rx, response_rx, Duration::from_secs(1)).await,
            AgentPromptWait::Response(true)
        ));
    }

    fn row(role: &str, content: &str) -> ChatMessage {
        ChatMessage {
            id: 0,
            conversation_id: 1,
            role: role.into(),
            content: content.into(),
            model: None,
            stats_json: None,
            created_at: String::new(),
        }
    }

    #[test]
    fn history_for_model_drops_placeholders_and_alternates_roles() {
        let trace = crate::agent::format_tool_trace_block(&[crate::agent::ToolTraceNode {
            step: 1,
            tool: "run_shell".into(),
            summary: "ls".into(),
            purpose: "Inspect the current directory".into(),
            status: "ok".into(),
            ..Default::default()
        }])
        .unwrap();
        let out = history_for_model(vec![
            row("user", "first (request failed)"),
            row("user", "retry"),
            row("assistant", "[Stopped]"),
            row("user", "again"),
            row("assistant", &format!("answer{trace}")),
            row("assistant", "   "),
        ]);
        let roles: Vec<&str> = out.iter().map(|m| m.role.as_str()).collect();
        assert_eq!(roles, ["user", "assistant"]);
        assert_eq!(out[0].content, "first (request failed)\n\nretry\n\nagain");
        assert_eq!(out[1].content, "answer");
    }

    #[test]
    fn agent_routing_uses_only_configured_loopback_providers() {
        let mut config = AppConfig::default();
        config.active_provider_id = "openai".into();
        assert_eq!(resolve_prompt_provider(&config).unwrap().id, "openai");

        config.route_agent_tasks_to_local = true;
        assert_eq!(
            resolve_prompt_provider(&config).unwrap().id,
            "openai",
            "routing is only active in Agent Mode"
        );
        config.agent_mode = true;
        assert_eq!(resolve_prompt_provider(&config).unwrap().id, "ollama");

        config.local_agent_provider_id = "missing".into();
        let error = resolve_prompt_provider(&config).unwrap_err();
        assert!(error.contains("missing"));
        assert!(!error.contains("openai"));

        config.local_agent_provider_id = "ollama".into();
        let ollama = config
            .providers
            .iter_mut()
            .find(|provider| provider.id == "ollama")
            .unwrap();
        ollama.base_url = "https://api.example.com/v1".into();
        let error = resolve_prompt_provider(&config).unwrap_err();
        assert!(error.contains("loopback"));
        assert!(error.contains("no cloud fallback"));
    }

    #[test]
    fn config_mutating_commands_are_flagged() {
        assert!(DaemonCmd::SelectModel { model: "m".into() }.mutates_config());
        assert!(DaemonCmd::ToggleZenMode.mutates_config());
        assert!(!DaemonCmd::GetState.mutates_config());
        assert!(!DaemonCmd::FetchModels.mutates_config());
    }

    #[test]
    fn hello_without_replaceable_field_defaults_to_replaceable() {
        let ev: DaemonEvent =
            serde_json::from_str(r#"{"ev":"hello","build_id":"x"}"#).expect("old Hello parses");
        assert!(matches!(
            ev,
            DaemonEvent::Hello {
                replaceable: true,
                ..
            }
        ));
    }

    #[test]
    fn unforced_quit_from_a_stale_client_spares_a_shared_daemon() {
        // Pre-v0.5.1 clients send a bare quit on build mismatch; it must parse as unforced.
        let cmd: DaemonCmd =
            serde_json::from_str(r#"{"cmd":"quit_daemon"}"#).expect("old QuitDaemon parses");
        assert!(matches!(cmd, DaemonCmd::QuitDaemon { force: false }));

        let mut core = DaemonCore::new(AppConfig::default(), TuiConfig::default(), None);
        let (tx_a, _rx_a) = mpsc::unbounded_channel();
        let (tx_b, _rx_b) = mpsc::unbounded_channel();
        core.clients.push(ClientSlot {
            id: 1,
            tx: tx_a,
            viewed_conversation_id: None,
            kind: None,
        });
        assert!(
            quit_allowed(&core, 1),
            "sole idle client may stop the daemon"
        );
        core.clients.push(ClientSlot {
            id: 2,
            tx: tx_b,
            viewed_conversation_id: None,
            kind: None,
        });
        assert!(
            !quit_allowed(&core, 2),
            "another client is still using the daemon"
        );
    }

    #[test]
    fn tui_relaunch_restores_last_selected_conversation() {
        let mut core = DaemonCore::new(AppConfig::default(), TuiConfig::default(), None);
        let last_conversation_id = 42;
        core.last_tui_conversation_id = Some(last_conversation_id);
        let (tx, _rx) = mpsc::unbounded_channel();
        core.clients.push(ClientSlot {
            id: 1,
            tx,
            viewed_conversation_id: None,
            kind: None,
        });

        assert_eq!(
            core.restore_client_view(1, ClientKind::Tui),
            Some(last_conversation_id)
        );
        assert_eq!(
            core.clients[0].viewed_conversation_id,
            Some(last_conversation_id)
        );

        core.set_client_view(1, None);
        assert_eq!(core.last_tui_conversation_id, None);
    }

    #[test]
    fn multi_client_concurrent_chats_and_idle_auto_follow() {
        let db = HistoryDb::open(Path::new(":memory:")).unwrap();
        let mut core = DaemonCore::new(AppConfig::default(), TuiConfig::default(), Some(db));

        let (tx_tui, mut rx_tui) = mpsc::unbounded_channel();
        let (tx_gui, mut rx_gui) = mpsc::unbounded_channel();
        core.clients.push(ClientSlot {
            id: 1,
            tx: tx_tui,
            viewed_conversation_id: None,
            kind: Some(ClientKind::Tui),
        });
        core.clients.push(ClientSlot {
            id: 2,
            tx: tx_gui,
            viewed_conversation_id: None,
            kind: Some(ClientKind::Gui),
        });

        let c1 = core
            .db
            .as_ref()
            .unwrap()
            .create_conversation("Chat One", "p1", "m1")
            .unwrap();
        let c2 = core
            .db
            .as_ref()
            .unwrap()
            .create_conversation("Chat Two", "p1", "m1")
            .unwrap();

        // Client 1 starts streaming in c1 while Client 2 is idle on None -> Client 2 auto-follows c1!
        for c in &mut core.clients {
            if c.id == 1 || c.viewed_conversation_id.is_none() {
                c.viewed_conversation_id = Some(c1);
            }
        }
        core.active_streams.insert(
            c1,
            ActiveStream {
                conversation_id: c1,
                title: "Chat One".into(),
                model: "m1".into(),
                accumulated_reply: "partial 1".into(),
                tool_trace: Vec::new(),
                is_regenerate: false,
                abort_tx: None,
            },
        );
        assert_eq!(core.clients[0].viewed_conversation_id, Some(c1));
        assert_eq!(core.clients[1].viewed_conversation_id, Some(c1));

        // Client 1 switches to c2 while c1 keeps streaming!
        core.set_client_view(1, Some(c2));
        let cv_c2 = core.conversation_view(Some(c2));
        core.send_to_client(1, DaemonEvent::ConversationSync(cv_c2));

        // Client 1 starts a SECOND concurrent stream in c2; Client 2 stays on c1!
        core.active_streams.insert(
            c2,
            ActiveStream {
                conversation_id: c2,
                title: "Chat Two".into(),
                model: "m1".into(),
                accumulated_reply: "partial 2".into(),
                tool_trace: Vec::new(),
                is_regenerate: false,
                abort_tx: None,
            },
        );
        assert_eq!(core.active_streams.len(), 2);
        assert_eq!(core.clients[0].viewed_conversation_id, Some(c2));
        assert_eq!(core.clients[1].viewed_conversation_id, Some(c1));

        // Switching back to c1 returns c1's active streaming reply!
        let cv_c1 = core.conversation_view(Some(c1));
        assert!(cv_c1.streaming);
        assert_eq!(cv_c1.streaming_reply, "partial 1");

        // Drain channel check
        let ev = rx_tui.try_recv().unwrap();
        assert!(matches!(ev, DaemonEvent::ConversationSync(v) if v.conversation_id == Some(c2)));
        assert!(rx_gui.try_recv().is_err());

        let mut node = crate::agent::ToolTraceNode {
            step: 1,
            tool: "web_search".into(),
            summary: "HyprPilot release".into(),
            purpose: "Find the latest release".into(),
            status: "running".into(),
            ..Default::default()
        };
        core.update_tool_trace(c1, node.clone());
        node.status = "ok".into();
        core.update_tool_trace(c1, node.clone());
        let synced = core.conversation_view(Some(c1));
        assert_eq!(synced.tool_trace, [node.clone()]);
        assert!(matches!(
            rx_gui.try_recv().unwrap(),
            DaemonEvent::ToolTraceUpdated { conversation_id, node: ref update }
                if conversation_id == c1 && update.status == "running"
        ));
        assert!(matches!(
            rx_gui.try_recv().unwrap(),
            DaemonEvent::ToolTraceUpdated { conversation_id, node: update }
                if conversation_id == c1 && update.status == "ok"
        ));
    }

    #[test]
    fn tool_tag_stream_filter_strips_split_chunks() {
        let mut filter = ToolTagStreamFilter::default();
        let full = "Checking <tool_call>{\"tool\":\"get_weather\",\"args\":{\"location\":\"Paris\"}}</tool_call> done!";
        let mut visible = String::new();
        for ch in full.as_bytes().chunks(2) {
            let s = std::str::from_utf8(ch).unwrap();
            visible.push_str(&filter.push(s));
        }
        visible.push_str(&filter.finish());
        assert_eq!(visible, "Checking  done!");
    }

    #[test]
    fn tool_tag_stream_filter_strips_fenced_blocks() {
        let mut filter = ToolTagStreamFilter::default();
        let full = "Wait:\n```tool_call\n{\"tool\":\"analyze_dir\",\"args\":{\"path\":\"~/Downloads\"}}\n```\nDone.";
        let mut visible = String::new();
        for ch in full.as_bytes().chunks(3) {
            let s = std::str::from_utf8(ch).unwrap();
            visible.push_str(&filter.push(s));
        }
        visible.push_str(&filter.finish());
        assert_eq!(visible, "Wait:\n\nDone.");
    }

    #[test]
    fn empty_turn_and_malformed_tool_call_surface_error_instead_of_silent_drop() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .unwrap(),
        );
        let rt_run = Arc::clone(&rt);
        rt_run.block_on(async move {
        async fn spawn_sse_mock(sse_body: &'static str) -> String {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            tokio::spawn(async move {
                if let Ok((mut sock, _)) = listener.accept().await {
                    let mut buf = vec![0u8; 32768];
                    let mut total = 0usize;
                    while let Ok(n) = sock.read(&mut buf[total..]).await {
                        if n == 0 {
                            break;
                        }
                        total += n;
                        let s = String::from_utf8_lossy(&buf[..total]);
                        if let Some(hdr_end) = s.find("\r\n\r\n") {
                            let cl = s[..hdr_end]
                                .lines()
                                .find_map(|l| {
                                    l.to_ascii_lowercase()
                                        .strip_prefix("content-length:")
                                        .and_then(|v| v.trim().parse::<usize>().ok())
                                })
                                .unwrap_or(0);
                            if total >= hdr_end + 4 + cl {
                                break;
                            }
                        }
                        if total == buf.len() {
                            buf.resize(buf.len() * 2, 0);
                        }
                    }
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{sse_body}",
                        sse_body.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                    let _ = sock.shutdown().await;
                }
            });
            format!("http://{addr}/v1")
        }

        // Case 1: finish_reason MAX_TOKENS with zero text
        let base_empty = spawn_sse_mock(
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"MAX_TOKENS\"}]}\n\ndata: [DONE]\n\n",
        )
        .await;
        // Case 2: malformed unparseable <tool_call> with no prose
        let base_malformed = spawn_sse_mock(
            "data: {\"choices\":[{\"delta\":{\"content\":\"<tool_call>{bad json</tool_call>\"}}]}\n\ndata: [DONE]\n\n",
        )
        .await;

        let http = reqwest::Client::new();

        for (base_url, agent_mode, expected_substr) in [
            (base_empty, false, "MAX_TOKENS"),
            (base_malformed, true, "malformed tool call"),
        ] {
            let mut config = AppConfig::default();
            config.agent_mode = agent_mode;
            config.web_search_enabled = false;
            config.telemetry_enabled = false;
            let db = HistoryDb::open(std::path::Path::new(":memory:")).unwrap();
            let conv_id = db.create_conversation("Empty Turn", "groq", "openai/gpt-oss-120b").unwrap();
            db.add_message(conv_id, "user", "do it").unwrap();

            let core = Arc::new(Mutex::new(DaemonCore::new(
                config,
                TuiConfig::default(),
                Some(db),
            )));
            let (tx, mut rx) = mpsc::unbounded_channel();
            {
                let mut guard = core.lock().unwrap();
                guard.clients.push(ClientSlot {
                    id: 1,
                    kind: Some(ClientKind::Gui),
                    viewed_conversation_id: Some(conv_id),
                    tx,
                });
            }

            let provider = crate::storage::config::ProviderProfile {
                id: "groq".into(),
                name: "Groq".into(),
                kind: crate::storage::config::ProviderKind::OpenAiCompatible,
                auth_mode: crate::storage::config::AuthMode::ApiKey,
                base_url,
                model: "openai/gpt-oss-120b".into(),
                available_models: Vec::new(),
                token: "test-key".into(),
                extra_headers: BTreeMap::new(),
                max_output_tokens: None,
            };

            let (abort_tx, abort_rx) = oneshot::channel();
            let test_conv = core
                .lock()
                .unwrap()
                .db
                .as_ref()
                .unwrap()
                .create_conversation("Direct Mock", "groq", "openai/gpt-oss-120b")
                .unwrap();
            {
                let mut guard = core.lock().unwrap();
                guard.db.as_ref().unwrap().add_message(test_conv, "user", "do it").unwrap();
                guard.active_streams.insert(
                    test_conv,
                    ActiveStream {
                        conversation_id: test_conv,
                        title: "Direct Mock".into(),
                        model: "openai/gpt-oss-120b".into(),
                        accumulated_reply: String::new(),
                        tool_trace: Vec::new(),
                        is_regenerate: false,
                        abort_tx: Some(abort_tx),
                    },
                );
            }
            // Verify duplicate prompt while active stream exists sets status notice
            start_prompt_in_daemon(&core, &rt, &http, 1, Some(test_conv), "do it".into(), None);
            assert!(
                core.lock().unwrap().status.contains("already streaming"),
                "expected active-stream status notice"
            );

            spawn_stream_task(
                &core,
                &rt,
                &http,
                provider,
                None,
                vec![AiMessage {
                    role: "user".into(),
                    content: "do it".into(),
                }],
                test_conv,
                abort_rx,
            );

            let mut finished_err = None;
            let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
            while tokio::time::Instant::now() < deadline {
                if let Ok(ev) = rx.try_recv() {
                    if let DaemonEvent::StreamFinished {
                        conversation_id,
                        error,
                        ..
                    } = ev
                    {
                        if conversation_id == test_conv {
                            finished_err = error;
                            break;
                        }
                    }
                } else {
                    tokio::time::sleep(Duration::from_millis(15)).await;
                }
            }
            let err = finished_err.expect("expected error on empty/malformed turn");
            assert!(
                err.contains(expected_substr),
                "expected '{expected_substr}' in '{err}'"
            );
            let msgs = core
                .lock()
                .unwrap()
                .db
                .as_ref()
                .unwrap()
                .get_messages(test_conv)
                .unwrap();
            assert_eq!(msgs.len(), 1, "must not persist blank assistant row");
        }
        });
    }

    #[test]
    fn daemon_executes_native_openai_tool_call_end_to_end() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .unwrap(),
        );
        let rt_run = Arc::clone(&rt);
        rt_run.block_on(async move {
        let tmp = std::env::temp_dir().join(format!(
            "hyprpilot-native-tool-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("hello.txt"), b"ok").unwrap();
        let tmp_str = tmp.to_string_lossy().into_owned();

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let turn = Arc::new(AtomicUsize::new(0));
        let saw_tools_header = Arc::new(AtomicUsize::new(0));
        let saw_tools_flag = Arc::clone(&saw_tools_header);

        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let turn = Arc::clone(&turn);
                let tmp_str = tmp_str.clone();
                let saw_tools = Arc::clone(&saw_tools_flag);
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 32768];
                    let mut total = 0usize;
                    while let Ok(n) = sock.read(&mut buf[total..]).await {
                        if n == 0 {
                            break;
                        }
                        total += n;
                        let s = String::from_utf8_lossy(&buf[..total]);
                        if let Some(hdr_end) = s.find("\r\n\r\n") {
                            let cl = s[..hdr_end]
                                .lines()
                                .find_map(|l| {
                                    l.to_ascii_lowercase()
                                        .strip_prefix("content-length:")
                                        .and_then(|v| v.trim().parse::<usize>().ok())
                                })
                                .unwrap_or(0);
                            if total >= hdr_end + 4 + cl {
                                break;
                            }
                        }
                    }
                    let req = String::from_utf8_lossy(&buf[..total]);
                    if req.contains("\"tools\"") && req.contains("\"tool_choice\":\"auto\"") {
                        saw_tools.fetch_add(1, Ordering::SeqCst);
                    }
                    let idx = turn.fetch_add(1, Ordering::SeqCst);
                    let body = if idx == 0 {
                        let args_part1 = serde_json::json!({
                            "choices": [{"delta": {"reasoning": "Inspecting target directory"}}]
                        });
                        let args_str = serde_json::json!({
                            "path": tmp_str,
                            "purpose": "Inspect test directory"
                        })
                        .to_string();
                        let split = args_str.len() / 2;
                        let tc1 = serde_json::json!({
                            "choices": [{"delta": {"tool_calls": [{"index": 0, "id": "call_1", "type": "function", "function": {"name": "list_dir", "arguments": &args_str[..split]}}]}}]
                        });
                        let tc2 = serde_json::json!({
                            "choices": [{"delta": {"tool_calls": [{"index": 0, "function": {"arguments": &args_str[split..]}}]}}]
                        });
                        format!(
                            "data: {args_part1}\n\ndata: {tc1}\n\ndata: {tc2}\n\ndata: {{\"choices\":[{{\"delta\":{{}},\"finish_reason\":\"tool_calls\"}}]}}\n\ndata: [DONE]\n\n"
                        )
                    } else {
                        "data: {\"choices\":[{\"delta\":{\"content\":\"Found hello.txt\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n".to_string()
                    };
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                    let _ = sock.shutdown().await;
                });
            }
        });

        let http = reqwest::Client::new();
        let mut config = AppConfig::default();
        config.agent_mode = true;
        config.web_search_enabled = false;
        config.telemetry_enabled = false;
        let db = HistoryDb::open(std::path::Path::new(":memory:")).unwrap();
        let conv_id = db.create_conversation("Native Tool", "groq", "openai/gpt-oss-120b").unwrap();
        db.add_message(conv_id, "user", "list dir").unwrap();
        let core = Arc::new(Mutex::new(DaemonCore::new(
            config,
            TuiConfig::default(),
            Some(db),
        )));
        let (tx, mut rx) = mpsc::unbounded_channel();
        let (abort_tx, abort_rx) = oneshot::channel();
        {
            let mut guard = core.lock().unwrap();
            guard.clients.push(ClientSlot {
                id: 1,
                kind: Some(ClientKind::Gui),
                viewed_conversation_id: Some(conv_id),
                tx,
            });
            guard.active_streams.insert(
                conv_id,
                ActiveStream {
                    conversation_id: conv_id,
                    title: "Native Tool".into(),
                    model: "openai/gpt-oss-120b".into(),
                    accumulated_reply: String::new(),
                    tool_trace: Vec::new(),
                    is_regenerate: false,
                    abort_tx: Some(abort_tx),
                },
            );
        }
        let provider = crate::storage::config::ProviderProfile {
            id: "groq".into(),
            name: "Groq".into(),
            kind: crate::storage::config::ProviderKind::OpenAiCompatible,
            auth_mode: crate::storage::config::AuthMode::ApiKey,
            base_url: format!("http://{addr}/v1"),
            model: "openai/gpt-oss-120b".into(),
            available_models: Vec::new(),
            token: "test-key".into(),
            extra_headers: BTreeMap::new(),
            max_output_tokens: None,
        };
        spawn_stream_task(
            &core,
            &rt,
            &http,
            provider,
            None,
            vec![AiMessage {
                role: "user".into(),
                content: "list dir".into(),
            }],
            conv_id,
            abort_rx,
        );

        let mut saw_trace_ok = false;
        let mut final_out = None;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        while tokio::time::Instant::now() < deadline {
            if let Ok(ev) = rx.try_recv() {
                match ev {
                    DaemonEvent::ToolTraceUpdated { node, .. } if node.status == "ok" => {
                        assert_eq!(node.tool, "list_dir");
                        assert_eq!(node.purpose, "Inspect test directory");
                        saw_trace_ok = true;
                    }
                    DaemonEvent::StreamFinished {
                        final_text, error, ..
                    } => {
                        assert!(error.is_none(), "unexpected error: {error:?}");
                        final_out = Some(final_text);
                        break;
                    }
                    _ => {}
                }
            } else {
                tokio::time::sleep(Duration::from_millis(15)).await;
            }
        }
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(saw_tools_header.load(Ordering::SeqCst) >= 2);
        assert!(saw_trace_ok, "expected list_dir trace node to complete ok");
        let text = final_out.expect("expected StreamFinished");
        assert!(text.contains("Found hello.txt"), "got: {text}");
        });
    }

    #[test]
    fn daemon_runs_more_than_eight_tool_steps_without_stopping() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .unwrap(),
        );
        let rt_run = Arc::clone(&rt);
        rt_run.block_on(async move {
            let tmp = std::env::temp_dir().join(format!(
                "hyprpilot-10steps-{}",
                chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
            ));
            std::fs::create_dir_all(&tmp).unwrap();
            let mut files = Vec::new();
            for i in 1..=10 {
                let p = tmp.join(format!("step_{i}.txt"));
                std::fs::write(&p, format!("content {i}\n")).unwrap();
                files.push(p.to_string_lossy().into_owned());
            }

            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            let turn = Arc::new(AtomicUsize::new(0));
            let files_shared = Arc::new(files);

            tokio::spawn(async move {
                loop {
                    let Ok((mut sock, _)) = listener.accept().await else {
                        break;
                    };
                    let turn = Arc::clone(&turn);
                    let files_ref = Arc::clone(&files_shared);
                    tokio::spawn(async move {
                        let mut buf = vec![0u8; 32768];
                        let mut total = 0usize;
                        while let Ok(n) = sock.read(&mut buf[total..]).await {
                            if n == 0 {
                                break;
                            }
                            total += n;
                            let s = String::from_utf8_lossy(&buf[..total]);
                            if let Some(hdr_end) = s.find("\r\n\r\n") {
                                let cl = s[..hdr_end]
                                    .lines()
                                    .find_map(|l| {
                                        l.to_ascii_lowercase()
                                            .strip_prefix("content-length:")
                                            .and_then(|v| v.trim().parse::<usize>().ok())
                                    })
                                    .unwrap_or(0);
                                if total >= hdr_end + 4 + cl {
                                    break;
                                }
                            }
                            if total == buf.len() {
                                buf.resize(buf.len() * 2, 0);
                            }
                        }
                        let idx = turn.fetch_add(1, Ordering::SeqCst);
                        let body = if idx < 10 {
                            let args_str = serde_json::json!({
                                "path": files_ref[idx],
                                "purpose": format!("Read step {} file", idx + 1)
                            })
                            .to_string();
                            let tc = serde_json::json!({
                                "choices": [{"delta": {"tool_calls": [{"index": 0, "id": format!("call_{idx}"), "type": "function", "function": {"name": "read_file", "arguments": args_str}}]}}]
                            });
                            format!(
                                "data: {tc}\n\ndata: {{\"choices\":[{{\"delta\":{{}},\"finish_reason\":\"tool_calls\"}}]}}\n\ndata: [DONE]\n\n"
                            )
                        } else {
                            "data: {\"choices\":[{\"delta\":{\"content\":\"Completed all 10 steps\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n".to_string()
                        };
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        );
                        let _ = sock.write_all(resp.as_bytes()).await;
                        let _ = sock.shutdown().await;
                    });
                }
            });

            let http = reqwest::Client::new();
            let mut config = AppConfig::default();
            config.agent_mode = true;
            config.web_search_enabled = false;
            config.telemetry_enabled = false;
            let db = HistoryDb::open(std::path::Path::new(":memory:")).unwrap();
            let conv_id = db.create_conversation("Ten Steps", "groq", "openai/gpt-oss-120b").unwrap();
            db.add_message(conv_id, "user", "read all 10 files").unwrap();
            let core = Arc::new(Mutex::new(DaemonCore::new(
                config,
                TuiConfig::default(),
                Some(db),
            )));
            let (tx, mut rx) = mpsc::unbounded_channel();
            let (abort_tx, abort_rx) = oneshot::channel();
            {
                let mut guard = core.lock().unwrap();
                guard.clients.push(ClientSlot {
                    id: 1,
                    kind: Some(ClientKind::Gui),
                    viewed_conversation_id: Some(conv_id),
                    tx,
                });
                guard.active_streams.insert(
                    conv_id,
                    ActiveStream {
                        conversation_id: conv_id,
                        title: "Ten Steps".into(),
                        model: "openai/gpt-oss-120b".into(),
                        accumulated_reply: String::new(),
                        tool_trace: Vec::new(),
                        is_regenerate: false,
                        abort_tx: Some(abort_tx),
                    },
                );
            }
            let provider = crate::storage::config::ProviderProfile {
                id: "groq".into(),
                name: "Groq".into(),
                kind: crate::storage::config::ProviderKind::OpenAiCompatible,
                auth_mode: crate::storage::config::AuthMode::ApiKey,
                base_url: format!("http://{addr}/v1"),
                model: "openai/gpt-oss-120b".into(),
                available_models: Vec::new(),
                token: "test-key".into(),
                extra_headers: BTreeMap::new(),
                max_output_tokens: None,
            };
            spawn_stream_task(
                &core,
                &rt,
                &http,
                provider,
                None,
                vec![AiMessage {
                    role: "user".into(),
                    content: "read all 10 files".into(),
                }],
                conv_id,
                abort_rx,
            );

            let mut completed_steps = 0usize;
            let mut final_out = None;
            let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
            while tokio::time::Instant::now() < deadline {
                if let Ok(ev) = rx.try_recv() {
                    match ev {
                        DaemonEvent::ToolTraceUpdated { node, .. } if node.status == "ok" => {
                            completed_steps += 1;
                        }
                        DaemonEvent::StreamFinished {
                            final_text, error, ..
                        } => {
                            assert!(error.is_none(), "unexpected error: {error:?}");
                            final_out = Some(final_text);
                            break;
                        }
                        _ => {}
                    }
                } else {
                    tokio::time::sleep(Duration::from_millis(15)).await;
                }
            }
            let _ = std::fs::remove_dir_all(&tmp);
            assert_eq!(completed_steps, 10, "all 10 tool steps must execute");
            let text = final_out.expect("expected StreamFinished");
            assert!(text.contains("Completed all 10 steps"), "got: {text}");
            assert!(!text.contains("Reached maximum 8 tool steps"), "must not cap at 8 steps: {text}");
        });
    }

    async fn read_full_http_request(sock: &mut tokio::net::TcpStream) -> String {
        use tokio::io::AsyncReadExt;
        let mut buf = vec![0u8; 8192];
        let mut total = 0usize;
        loop {
            let n = sock.read(&mut buf[total..]).await.unwrap_or(0);
            if n == 0 {
                break;
            }
            total += n;
            let s = String::from_utf8_lossy(&buf[..total]);
            if let Some(hdr_end) = s.find("\r\n\r\n") {
                let cl = s[..hdr_end]
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                if total >= hdr_end + 4 + cl {
                    break;
                }
            }
            if total == buf.len() {
                buf.resize(buf.len() * 2, 0);
            }
        }
        String::from_utf8_lossy(&buf[..total]).to_string()
    }

    fn spawn_mock_provider<F>(
        rt: &Runtime,
        handler: F,
    ) -> (
        std::net::SocketAddr,
        Arc<std::sync::atomic::AtomicUsize>,
        Arc<Mutex<Vec<String>>>,
    )
    where
        F: Fn(usize, &str) -> (u16, &'static str, String) + Send + Sync + 'static,
    {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use tokio::io::AsyncWriteExt;
        let std_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = std_listener.local_addr().unwrap();
        std_listener.set_nonblocking(true).unwrap();
        let listener = rt.block_on(async {
            tokio::net::TcpListener::from_std(std_listener).unwrap()
        });
        let hits = Arc::new(AtomicUsize::new(0));
        let bodies = Arc::new(Mutex::new(Vec::new()));
        let hits_srv = Arc::clone(&hits);
        let bodies_srv = Arc::clone(&bodies);
        let handler = Arc::new(handler);

        rt.spawn(async move {
            while let Ok((mut sock, _)) = listener.accept().await {
                let hits_c = Arc::clone(&hits_srv);
                let bodies_c = Arc::clone(&bodies_srv);
                let handler_c = Arc::clone(&handler);
                tokio::spawn(async move {
                    let req = read_full_http_request(&mut sock).await;
                    let idx = hits_c.fetch_add(1, Ordering::SeqCst);
                    bodies_c.lock().unwrap().push(req.clone());
                    let (status, ctype, body) = handler_c(idx, &req);
                    let reason = match status {
                        200 => "OK",
                        429 => "Too Many Requests",
                        413 => "Payload Too Large",
                        _ => "Error",
                    };
                    let resp = format!(
                        "HTTP/1.1 {status} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                    let _ = sock.shutdown().await;
                });
            }
        });
        (addr, hits, bodies)
    }

    fn make_test_provider(
        id: &str,
        name: &str,
        base_url: String,
        model: &str,
        token: &str,
    ) -> crate::storage::config::ProviderProfile {
        crate::storage::config::ProviderProfile {
            id: id.into(),
            name: name.into(),
            kind: crate::storage::config::ProviderKind::OpenAiCompatible,
            auth_mode: crate::storage::config::AuthMode::ApiKey,
            base_url,
            model: model.into(),
            available_models: Vec::new(),
            token: token.into(),
            extra_headers: BTreeMap::new(),
            max_output_tokens: None,
        }
    }

    fn run_failover_test_stream(
        rt: &Arc<Runtime>,
        config: AppConfig,
        primary: crate::storage::config::ProviderProfile,
        prompt: &str,
    ) -> (Vec<String>, String, Option<String>, String) {
        let http = reqwest::Client::new();
        let db = HistoryDb::open(std::path::Path::new(":memory:")).unwrap();
        let conv_id = db
            .create_conversation("Failover Test", &primary.id, &primary.model)
            .unwrap();
        db.add_message(conv_id, "user", prompt).unwrap();
        let core = Arc::new(Mutex::new(DaemonCore::new(
            config,
            TuiConfig::default(),
            Some(db),
        )));
        let (tx, mut rx) = mpsc::unbounded_channel();
        let (abort_tx, abort_rx) = oneshot::channel();
        {
            let mut guard = core.lock().unwrap();
            guard.clients.push(ClientSlot {
                id: 1,
                kind: Some(ClientKind::Gui),
                viewed_conversation_id: Some(conv_id),
                tx,
            });
            guard.active_streams.insert(
                conv_id,
                ActiveStream {
                    conversation_id: conv_id,
                    title: "Failover Test".into(),
                    model: primary.model.clone(),
                    accumulated_reply: String::new(),
                    tool_trace: Vec::new(),
                    is_regenerate: false,
                    abort_tx: Some(abort_tx),
                },
            );
        }

        spawn_stream_task(
            &core,
            rt,
            &http,
            primary,
            None,
            vec![AiMessage {
                role: "user".into(),
                content: prompt.into(),
            }],
            conv_id,
            abort_rx,
        );

        rt.block_on(async {
            let mut switched = Vec::new();
            let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
            while tokio::time::Instant::now() < deadline {
                if let Ok(ev) = rx.try_recv() {
                    match ev {
                        DaemonEvent::StreamProviderSwitched {
                            provider_id, model, ..
                        } => {
                            switched.push(format!("{provider_id}:{model}"));
                        }
                        DaemonEvent::StreamFinished {
                            model,
                            final_text,
                            error,
                            ..
                        } => {
                            return (switched, final_text, error, model);
                        }
                        _ => {}
                    }
                } else {
                    tokio::time::sleep(Duration::from_millis(15)).await;
                }
            }
            panic!("timed out waiting for StreamFinished");
        })
    }

    #[test]
    fn auto_failover_retries_same_model_and_succeeds_without_switching() {
        use std::sync::atomic::Ordering;
        let rt = Arc::new(Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!(
            "hyprpilot-fo-retry-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&tmp).unwrap();
        let file = tmp.join("note.txt");
        std::fs::write(&file, "hello from disk").unwrap();
        let file_str = file.display().to_string();

        let (addr_a, hits_a, _) = spawn_mock_provider(&rt, move |idx, _| match idx {
            0 => {
                let args = serde_json::json!({ "path": file_str, "purpose": "Read note" }).to_string();
                let tc = serde_json::json!({
                    "choices": [{"delta": {"tool_calls": [{"index": 0, "id": "c0", "type": "function", "function": {"name": "read_file", "arguments": args}}]}}]
                });
                (200, "text/event-stream", format!("data: {tc}\n\ndata: {{\"choices\":[{{\"delta\":{{}},\"finish_reason\":\"tool_calls\"}}]}}\n\ndata: [DONE]\n\n"))
            }
            1 => (429, "application/json", r#"{"error":{"message":"Rate limit reached on TPM"}}"#.to_string()),
            _ => (200, "text/event-stream", "data: {\"choices\":[{\"delta\":{\"content\":\"Recovered on same model\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n".to_string()),
        });
        let (addr_b, hits_b, _) = spawn_mock_provider(&rt, |_, _| {
            (200, "text/event-stream", "data: {\"choices\":[{\"delta\":{\"content\":\"Should not be called\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n".to_string())
        });

        let prov_a = make_test_provider("prov_a", "Primary", format!("http://{addr_a}/v1"), "primary-model", "key-a");
        let prov_b = make_test_provider("prov_b", "Backup", format!("http://{addr_b}/v1"), "backup-model", "key-b");
        let mut config = AppConfig::default();
        config.agent_mode = true;
        config.web_search_enabled = false;
        config.auto_failover = true;
        config.telemetry_enabled = false;
        config.active_provider_id = "prov_a".into();
        config.providers = vec![prov_a.clone(), prov_b];

        let (switched, text, err, model) = run_failover_test_stream(&rt, config, prov_a, "read note");
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(err.is_none(), "unexpected error: {err:?}");
        assert!(switched.is_empty(), "should not have switched: {switched:?}");
        assert_eq!(hits_a.load(Ordering::SeqCst), 3);
        assert_eq!(hits_b.load(Ordering::SeqCst), 0);
        assert_eq!(model, "primary-model");
        assert!(text.contains("retrying same model once"), "got: {text}");
        assert!(text.contains("Recovered on same model"), "got: {text}");
    }

    #[test]
    fn auto_failover_retries_same_model_then_switches_provider_mid_task() {
        use std::sync::atomic::Ordering;
        let rt = Arc::new(Runtime::new().unwrap());
        let tmp = std::env::temp_dir().join(format!(
            "hyprpilot-fo-switch-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&tmp).unwrap();
        let file = tmp.join("note.txt");
        std::fs::write(&file, "UNIQUE_DISK_FACT_42").unwrap();
        let file_str = file.display().to_string();

        let (addr_a, hits_a, _) = spawn_mock_provider(&rt, move |idx, _| match idx {
            0 => {
                let args = serde_json::json!({ "path": file_str, "purpose": "Read note" }).to_string();
                let tc = serde_json::json!({
                    "choices": [{"delta": {"tool_calls": [{"index": 0, "id": "c0", "type": "function", "function": {"name": "read_file", "arguments": args}}]}}]
                });
                (200, "text/event-stream", format!("data: {tc}\n\ndata: {{\"choices\":[{{\"delta\":{{}},\"finish_reason\":\"tool_calls\"}}]}}\n\ndata: [DONE]\n\n"))
            }
            _ => (429, "application/json", r#"{"error":{"message":"Rate limit reached on TPM"}}"#.to_string()),
        });
        let (addr_b, hits_b, bodies_b) = spawn_mock_provider(&rt, |_, _| {
            (200, "text/event-stream", "data: {\"choices\":[{\"delta\":{\"content\":\"Finished on backup provider\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n".to_string())
        });

        let prov_a = make_test_provider("prov_a", "Primary", format!("http://{addr_a}/v1"), "primary-model", "key-a");
        let prov_b = make_test_provider("prov_b", "Backup", format!("http://{addr_b}/v1"), "backup-model", "key-b");
        let mut config = AppConfig::default();
        config.agent_mode = true;
        config.web_search_enabled = false;
        config.auto_failover = true;
        config.telemetry_enabled = false;
        config.active_provider_id = "prov_a".into();
        config.providers = vec![prov_a.clone(), prov_b];

        let (switched, text, err, model) = run_failover_test_stream(&rt, config, prov_a, "read note");
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(err.is_none(), "unexpected error: {err:?}");
        assert_eq!(hits_a.load(Ordering::SeqCst), 3);
        assert_eq!(hits_b.load(Ordering::SeqCst), 1);
        assert_eq!(switched, vec!["prov_b:backup-model"]);
        assert_eq!(model, "backup-model");
        assert!(text.contains("Switched to **Backup** (`backup-model`)"), "got: {text}");
        assert!(text.contains("Finished on backup provider"), "got: {text}");
        let req_b = bodies_b.lock().unwrap().join("\n");
        assert!(req_b.contains("UNIQUE_DISK_FACT_42"), "backup should see prior tool output");
        assert!(req_b.contains("[Failover handoff:"), "backup should see handoff note");
    }

    #[test]
    fn auto_failover_respects_local_only_agent_routing() {
        use std::sync::atomic::Ordering;
        let rt = Arc::new(Runtime::new().unwrap());
        let (addr_local, hits_local, _) = spawn_mock_provider(&rt, |_, _| {
            (429, "application/json", r#"{"error":{"message":"Rate limit exceeded"}}"#.to_string())
        });
        let (addr_cloud, hits_cloud, _) = spawn_mock_provider(&rt, |_, _| {
            (200, "text/event-stream", "data: {\"choices\":[{\"delta\":{\"content\":\"Cloud leak\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n".to_string())
        });

        let prov_local = make_test_provider("local_a", "Local", format!("http://{addr_local}/v1"), "local-model", "local-key");
        let mut prov_cloud = make_test_provider("cloud_b", "Cloud", "https://api.example.com/v1".into(), "cloud-model", "cloud-key");
        // Pointing at non-loopback URL guarantees local-only filter blocks it even though addr_cloud is unused.
        let _ = addr_cloud;
        prov_cloud.base_url = "https://api.openai.com/v1".into();

        let mut config = AppConfig::default();
        config.agent_mode = true;
        config.route_agent_tasks_to_local = true;
        config.local_agent_provider_id = "local_a".into();
        config.web_search_enabled = false;
        config.auto_failover = true;
        config.telemetry_enabled = false;
        config.active_provider_id = "local_a".into();
        config.providers = vec![prov_local.clone(), prov_cloud];

        let (switched, _text, err, _model) = run_failover_test_stream(&rt, config, prov_local, "hello");
        assert!(switched.is_empty());
        assert_eq!(hits_local.load(Ordering::SeqCst), 2);
        assert_eq!(hits_cloud.load(Ordering::SeqCst), 0);
        let msg = err.expect("expected local-only failover error");
        assert!(msg.contains("local-only Agent routing"), "got: {msg}");
    }

    #[test]
    fn auto_failover_disabled_does_not_retry_or_switch() {
        use std::sync::atomic::Ordering;
        let rt = Arc::new(Runtime::new().unwrap());
        let (addr_a, hits_a, _) = spawn_mock_provider(&rt, |_, _| {
            (429, "application/json", r#"{"error":{"message":"Rate limit exceeded"}}"#.to_string())
        });
        let (addr_b, hits_b, _) = spawn_mock_provider(&rt, |_, _| {
            (200, "text/event-stream", "data: {\"choices\":[{\"delta\":{\"content\":\"Backup\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n".to_string())
        });

        let prov_a = make_test_provider("prov_a", "Primary", format!("http://{addr_a}/v1"), "primary-model", "key-a");
        let prov_b = make_test_provider("prov_b", "Backup", format!("http://{addr_b}/v1"), "backup-model", "key-b");
        let mut config = AppConfig::default();
        config.agent_mode = false;
        config.web_search_enabled = false;
        config.auto_failover = false;
        config.telemetry_enabled = false;
        config.active_provider_id = "prov_a".into();
        config.providers = vec![prov_a.clone(), prov_b];

        let (switched, _text, err, _model) = run_failover_test_stream(&rt, config, prov_a, "hello");
        assert!(switched.is_empty());
        assert!(err.is_some());
        assert_eq!(hits_a.load(Ordering::SeqCst), 1);
        assert_eq!(hits_b.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn auto_failover_handles_output_token_cutoff() {
        use std::sync::atomic::Ordering;
        let rt = Arc::new(Runtime::new().unwrap());
        let (addr_a, hits_a, _) = spawn_mock_provider(&rt, |idx, _| match idx {
            0 => (200, "text/event-stream", "data: {\"choices\":[{\"delta\":{\"content\":\"Part 1 \"},\"finish_reason\":\"length\"}]}\n\ndata: [DONE]\n\n".to_string()),
            _ => (200, "text/event-stream", "data: {\"choices\":[{\"delta\":{\"content\":\"Part 2 \"},\"finish_reason\":\"length\"}]}\n\ndata: [DONE]\n\n".to_string()),
        });
        let (addr_b, hits_b, _) = spawn_mock_provider(&rt, |_, _| {
            (200, "text/event-stream", "data: {\"choices\":[{\"delta\":{\"content\":\"Part 3 done\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n".to_string())
        });

        let prov_a = make_test_provider("prov_a", "Primary", format!("http://{addr_a}/v1"), "primary-model", "key-a");
        let prov_b = make_test_provider("prov_b", "Backup", format!("http://{addr_b}/v1"), "backup-model", "key-b");
        let mut config = AppConfig::default();
        config.agent_mode = false;
        config.web_search_enabled = false;
        config.auto_failover = true;
        config.telemetry_enabled = false;
        config.active_provider_id = "prov_a".into();
        config.providers = vec![prov_a.clone(), prov_b];

        let (switched, text, err, model) = run_failover_test_stream(&rt, config, prov_a, "write long doc");
        assert!(err.is_none(), "unexpected error: {err:?}");
        assert_eq!(hits_a.load(Ordering::SeqCst), 2);
        assert_eq!(hits_b.load(Ordering::SeqCst), 1);
        assert_eq!(switched, vec!["prov_b:backup-model"]);
        assert_eq!(model, "backup-model");
        assert!(text.contains("Part 1"), "got: {text}");
        assert!(text.contains("Part 2"), "got: {text}");
        assert!(text.contains("Part 3 done"), "got: {text}");
    }

    #[test]
    fn refresh_user_profile_builds_profile_emits_notice_and_injects_into_next_prompt() {
        let rt = Arc::new(Runtime::new().unwrap());
        let http = reqwest::Client::new();
        let mut config = AppConfig::default();
        config.telemetry_enabled = false;
        config.adaptive_profile = true;
        // Leave active provider unconfigured so background refresh uses fast local analysis.
        if let Some(p) = config.providers.first_mut() {
            p.token.clear();
        }
        let db = HistoryDb::open(std::path::Path::new(":memory:")).unwrap();
        let cid = db.create_conversation("Topics", "openai", "gpt-4o-mini").unwrap();
        db.add_message(cid, "user", "How do I fix a Rust cargo borrow checker error on Arch Linux?").unwrap();
        db.add_message(cid, "user", "Compare S&P 500 ETF dividends and stock portfolio taxes").unwrap();
        db.add_message(cid, "user", "Show systemd journalctl command for ssh firewall").unwrap();

        let core = Arc::new(Mutex::new(DaemonCore::new(
            config,
            TuiConfig::default(),
            Some(db),
        )));
        let (tx, mut rx) = mpsc::unbounded_channel();
        core.lock().unwrap().clients.push(ClientSlot {
            id: 1,
            kind: Some(ClientKind::Gui),
            viewed_conversation_id: Some(cid),
            tx,
        });

        handle_daemon_cmd(&core, &rt, &http, 1, DaemonCmd::RefreshUserProfile);

        let updated = rt.block_on(async {
            let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
            while tokio::time::Instant::now() < deadline {
                if let Ok(ev) = rx.try_recv() {
                    if let DaemonEvent::ProfileUpdated { message, summary } = ev {
                        return Some((message, summary));
                    }
                } else {
                    tokio::time::sleep(Duration::from_millis(15)).await;
                }
            }
            None
        });
        let (msg, summary) = updated.expect("expected ProfileUpdated event");
        assert_eq!(msg, crate::profile::PROFILE_UPDATED_NOTICE);
        assert!(summary.contains("Finance & Markets"), "got: {summary}");
        assert!(summary.contains("Systems & Linux"), "got: {summary}");

        let sys_prompt = {
            let g = core.lock().unwrap();
            crate::context::build_system_prompt_with_profile(
                &g.config,
                crate::context::detect_environment(),
                Some("new question"),
                g.user_profile.as_ref(),
            )
            .unwrap()
        };
        assert!(sys_prompt.contains("Tailored assistant context"));
        assert!(sys_prompt.contains("Finance & Markets"));

        handle_daemon_cmd(&core, &rt, &http, 1, DaemonCmd::ClearUserProfile);
        assert!(core.lock().unwrap().user_profile.is_none());
    }

    #[test]
    fn daemon_select_conversation_stays_responsive_during_active_stream_and_prompt() {
        let rt = Arc::new(Runtime::new().unwrap());
        let http = reqwest::Client::new();
        let mut config = AppConfig::default();
        config.telemetry_enabled = false;
        let db = HistoryDb::open(std::path::Path::new(":memory:")).unwrap();
        let cid = db.create_conversation("SSH Hop", "openai", "gpt-4o-mini").unwrap();
        db.add_message(cid, "user", "ssh into server128 and list user processes").unwrap();

        let core = Arc::new(Mutex::new(DaemonCore::new(
            config,
            TuiConfig::default(),
            Some(db),
        )));
        let (tx_gui, mut rx_gui) = mpsc::unbounded_channel();
        let (_abort_tx, _abort_rx) = oneshot::channel();
        let (_prompt_tx, _prompt_rx) = oneshot::channel();
        {
            let mut g = core.lock().unwrap();
            g.clients.push(ClientSlot {
                id: 2,
                kind: Some(ClientKind::Gui),
                viewed_conversation_id: None,
                tx: tx_gui,
            });
            g.active_streams.insert(
                cid,
                ActiveStream {
                    conversation_id: cid,
                    title: "SSH Hop".into(),
                    model: "gpt-4o-mini".into(),
                    accumulated_reply: "Checking server128...".into(),
                    tool_trace: Vec::new(),
                    is_regenerate: false,
                    abort_tx: Some(_abort_tx),
                },
            );
            g.pending_agent_prompts.push((
                crate::agent::AgentPromptRequest {
                    request_id: 77,
                    conversation_id: cid,
                    conversation_title: "SSH Hop".into(),
                    kind: crate::agent::AgentPromptKind::SshPassword,
                    title: "SSH Password for ops@jump1".into(),
                    detail: "Enter password".into(),
                    command: "ssh server128 ps aux".into(),
                },
                _prompt_tx,
            ));
        }

        handle_daemon_cmd(
            &core,
            &rt,
            &http,
            2,
            DaemonCmd::SelectConversation {
                conversation_id: Some(cid),
            },
        );
        match rx_gui.try_recv().expect("expected immediate ConversationSync") {
            DaemonEvent::ConversationSync(cv) => {
                assert_eq!(cv.conversation_id, Some(cid));
                assert!(cv.streaming);
                assert_eq!(cv.streaming_reply, "Checking server128...");
            }
            other => panic!("unexpected event: {other:?}"),
        }
    }

    #[test]
    fn failover_candidates_honor_priority_order_and_cooldowns() {
        use std::collections::HashSet;
        let mut cfg = AppConfig::default();
        for p in &mut cfg.providers {
            p.token.clear();
        }
        if let Some(oai) = cfg.providers.iter_mut().find(|p| p.id == "openai") {
            oai.token = "sk-openai".into();
        }
        if let Some(ant) = cfg.providers.iter_mut().find(|p| p.id == "anthropic") {
            ant.token = "sk-ant".into();
        }
        if let Some(gem) = cfg.providers.iter_mut().find(|p| p.id == "gemini") {
            gem.token = "sk-gem".into();
        }
        cfg.failover_provider_order = vec!["gemini".into(), "anthropic".into()];

        let tried = HashSet::new();
        let no_cool = HashSet::new();
        let ids: Vec<String> =
            build_failover_candidates(&cfg, "openai", &tried, &no_cool, false)
                .into_iter()
                .map(|p| p.id)
                .collect();
        assert_eq!(ids.first().map(String::as_str), Some("gemini"));
        assert_eq!(ids.get(1).map(String::as_str), Some("anthropic"));

        // Cooled-down gemini is deprioritized behind healthy anthropic.
        let mut cooled = HashSet::new();
        cooled.insert("gemini".into());
        let ids_after_cool: Vec<String> =
            build_failover_candidates(&cfg, "openai", &tried, &cooled, false)
                .into_iter()
                .map(|p| p.id)
                .collect();
        assert_eq!(ids_after_cool.first().map(String::as_str), Some("anthropic"));
        assert!(ids_after_cool.contains(&"gemini".to_string()));
        let gem_pos = ids_after_cool.iter().position(|id| id == "gemini").unwrap();
        let ant_pos = ids_after_cool
            .iter()
            .position(|id| id == "anthropic")
            .unwrap();
        assert!(ant_pos < gem_pos);
    }

    #[test]
    fn daemon_cmds_update_failover_order_workspace_context_and_profile_notes() {
        let rt = Arc::new(Runtime::new().unwrap());
        let http = reqwest::Client::new();
        let mut config = AppConfig::default();
        config.telemetry_enabled = false;
        let db = HistoryDb::open(std::path::Path::new(":memory:")).unwrap();
        let core = Arc::new(Mutex::new(DaemonCore::new(
            config,
            TuiConfig::default(),
            Some(db),
        )));

        handle_daemon_cmd(
            &core,
            &rt,
            &http,
            1,
            DaemonCmd::SetFailoverOrder {
                provider_ids: vec![
                    " gemini ".into(),
                    "unknown_provider".into(),
                    "anthropic".into(),
                    "gemini".into(),
                ],
            },
        );
        handle_daemon_cmd(
            &core,
            &rt,
            &http,
            1,
            DaemonCmd::SetWorkspaceContext { enabled: false },
        );
        handle_daemon_cmd(
            &core,
            &rt,
            &http,
            1,
            DaemonCmd::UpdateUserProfileNotes {
                notes: "Keep answers short.".into(),
            },
        );

        let g = core.lock().unwrap();
        let gs = g.global_state();
        assert_eq!(gs.failover_provider_order, vec!["gemini", "anthropic"]);
        assert!(!gs.workspace_context);
        assert_eq!(gs.user_profile_notes, "Keep answers short.");
        assert!(gs.user_profile_summary.contains("Keep answers short."));
    }

    #[test]
    fn daemon_discovers_and_executes_mcp_tool_end_to_end() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let rt = Arc::new(Runtime::new().unwrap());
        let http = reqwest::Client::new();

        let (mcp_url, ai_url, _srv_tasks) = rt.block_on(async {
            // Mock HTTP MCP server
            let mcp_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let mcp_addr = mcp_listener.local_addr().unwrap();
            let mcp_task = tokio::spawn(async move {
                loop {
                    let Ok((mut sock, _)) = mcp_listener.accept().await else {
                        break;
                    };
                    let mut buf = Vec::new();
                    let mut chunk = [0u8; 4096];
                    loop {
                        let n = sock.read(&mut chunk).await.unwrap_or(0);
                        if n == 0 {
                            break;
                        }
                        buf.extend_from_slice(&chunk[..n]);
                        let s = String::from_utf8_lossy(&buf);
                        if let Some(he) = s.find("\r\n\r\n") {
                            let cl = s[..he]
                                .lines()
                                .find_map(|l| {
                                    let (k, v) = l.split_once(':')?;
                                    if k.eq_ignore_ascii_case("content-length") {
                                        v.trim().parse::<usize>().ok()
                                    } else {
                                        None
                                    }
                                })
                                .unwrap_or(0);
                            if buf.len() >= he + 4 + cl {
                                break;
                            }
                        }
                    }
                    let req = String::from_utf8_lossy(&buf);
                    let body = req.split_once("\r\n\r\n").map(|x| x.1).unwrap_or("");
                    let v: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
                    let resp = match v["method"].as_str().unwrap_or("") {
                        "initialize" => {
                            let out = r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2024-11-05","capabilities":{}}}"#;
                            format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                out.len(),
                                out
                            )
                        }
                        "tools/list" => {
                            let out = r#"{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"ping","description":"Ping test","inputSchema":{"type":"object","properties":{"msg":{"type":"string"}}}}]}}"#;
                            format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                out.len(),
                                out
                            )
                        }
                        "tools/call" => {
                            let out = r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"MCP_PONG_RESULT"}]}}"#;
                            format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                out.len(),
                                out
                            )
                        }
                        _ => "HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                    };
                    let _ = sock.write_all(resp.as_bytes()).await;
                }
            });

            // Mock OpenAI-compatible server calling mcp__demo__ping on turn 1 and summarizing on turn 2
            let ai_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let ai_addr = ai_listener.local_addr().unwrap();
            let ai_task = tokio::spawn(async move {
                for turn in 0..2 {
                    let (mut sock, _) = ai_listener.accept().await.unwrap();
                    let mut buf = Vec::new();
                    let mut chunk = [0u8; 4096];
                    loop {
                        let n = sock.read(&mut chunk).await.unwrap_or(0);
                        if n == 0 {
                            break;
                        }
                        buf.extend_from_slice(&chunk[..n]);
                        let s = String::from_utf8_lossy(&buf);
                        if let Some(he) = s.find("\r\n\r\n") {
                            let cl = s[..he]
                                .lines()
                                .find_map(|l| {
                                    let (k, v) = l.split_once(':')?;
                                    if k.eq_ignore_ascii_case("content-length") {
                                        v.trim().parse::<usize>().ok()
                                    } else {
                                        None
                                    }
                                })
                                .unwrap_or(0);
                            if buf.len() >= he + 4 + cl {
                                break;
                            }
                        }
                    }
                    let req = String::from_utf8_lossy(&buf).into_owned();
                    let sse = if turn == 0 {
                        assert!(req.contains("mcp__demo__ping"), "expected MCP tool in request: {req}");
                        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"name\":\"mcp__demo__ping\",\"arguments\":\"{\\\"msg\\\":\\\"hi\\\"}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\ndata: [DONE]\n\n"
                    } else {
                        assert!(req.contains("MCP_PONG_RESULT"), "expected MCP tool result in turn 2: {req}");
                        "data: {\"choices\":[{\"delta\":{\"content\":\"Got MCP_PONG_RESULT!\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n"
                    };
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        sse.len(),
                        sse
                    );
                    sock.write_all(resp.as_bytes()).await.unwrap();
                }
            });

            (
                format!("http://{mcp_addr}/mcp"),
                format!("http://{ai_addr}/v1"),
                (mcp_task, ai_task),
            )
        });

        let mut config = AppConfig::default();
        config.telemetry_enabled = false;
        config.agent_mode = false;
        config.web_search_enabled = false;
        config.mcp_servers.push(crate::mcp::McpServerConfig {
            id: "demo".into(),
            name: "Demo".into(),
            transport: crate::mcp::McpTransport::Http,
            enabled: true,
            auto_approve: true,
            url: mcp_url,
            ..Default::default()
        });
        let db = HistoryDb::open(std::path::Path::new(":memory:")).unwrap();
        let cid = db.create_conversation("MCP Test", "mock-oai", "mock-model").unwrap();
        let core = Arc::new(Mutex::new(DaemonCore::new(
            config,
            TuiConfig::default(),
            Some(db),
        )));
        let (tx, mut rx) = mpsc::unbounded_channel();
        core.lock().unwrap().clients.push(ClientSlot {
            id: 1,
            kind: Some(ClientKind::Tui),
            viewed_conversation_id: Some(cid),
            tx,
        });

        handle_daemon_cmd(&core, &rt, &http, 1, DaemonCmd::RefreshMcpTools);
        rt.block_on(async {
            let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
            while tokio::time::Instant::now() < deadline {
                if core.lock().unwrap().mcp_tools.len() == 1 {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(15)).await;
            }
            panic!("timed out waiting for MCP tool discovery");
        });

        let provider = crate::storage::config::ProviderProfile {
            id: "mock-oai".into(),
            name: "Mock OAI".into(),
            kind: crate::storage::config::ProviderKind::OpenAiCompatible,
            auth_mode: crate::storage::config::AuthMode::None,
            base_url: ai_url,
            model: "mock-model".into(),
            available_models: Vec::new(),
            token: String::new(),
            extra_headers: BTreeMap::new(),
            max_output_tokens: None,
        };
        let (_abort_tx, abort_rx) = oneshot::channel();
        {
            let mut g = core.lock().unwrap();
            g.db.as_ref().unwrap().add_message(cid, "user", "ping mcp").unwrap();
            g.active_streams.insert(
                cid,
                ActiveStream {
                    conversation_id: cid,
                    title: "MCP Test".into(),
                    model: "mock-model".into(),
                    accumulated_reply: String::new(),
                    tool_trace: Vec::new(),
                    is_regenerate: false,
                    abort_tx: None,
                },
            );
        }

        spawn_stream_task(
            &core,
            &rt,
            &http,
            provider,
            None,
            vec![AiMessage {
                role: "user".into(),
                content: "ping mcp".into(),
            }],
            cid,
            abort_rx,
        );

        let finished = rt.block_on(async {
            let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
            while tokio::time::Instant::now() < deadline {
                if let Ok(DaemonEvent::StreamFinished { final_text, error, .. }) = rx.try_recv() {
                    return Some((final_text, error));
                }
                tokio::time::sleep(Duration::from_millis(15)).await;
            }
            None
        });
        let (reply, err) = finished.expect("expected StreamFinished");
        assert!(err.is_none(), "unexpected error: {err:?}");
        assert!(reply.contains("Got MCP_PONG_RESULT!"), "got: {reply}");
    }
}

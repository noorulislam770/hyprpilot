//! # HyprPilot (`hyprpilot`)
//!
//! A dual-frontend (GTK4/Libadwaita GUI + Ratatui TUI) AI assistant and multi-format
//! preview engine built for Arch Linux and Hyprland around a shared multi-chat session
//! daemon ([`daemon`]).
//!
//! - **Start with the Maintainer Manual**: see [`manual`] (compiled from `docs/manual/*.md`)
//!   for C4 architecture diagrams, sequence diagrams, ADRs, wire protocol schemas, and runbooks.
//! - **Core Subsystems**:
//!   - [`daemon`]: Unified background session hub (`hyprpilotd`), concurrent per-chat streams, `BUILD_ID` handshake
//!   - [`ai`]: OpenAI-compatible, Anthropic, and Gemini SSE streaming clients + token/latency telemetry
//!   - [`storage`]: SQLite WAL chat persistence (`HistoryDb`) and XDG config (`AppConfig`, `TuiConfig`)
//!   - [`hyprland`]: Hyprland Lua/`.conf` sync, multi-monitor geometry clamping, Kitty font-zoom preservation
//!   - [`ui`]: GTK4/Libadwaita window shell, `NativeChatPane`, `PreviewPane`, `WebPortalPane`, `settings`
//!   - [`preview`] & [`markdown`]: Format detection, Poppler PDF helpers, HTML/SVG helpers, Ratatui/ANSI Markdown

pub mod agent;
pub mod ai;
pub mod attachments;
pub mod bug_report;
pub mod cli_help;
pub mod context;
pub mod daemon;
pub mod export;
pub mod hyprland;
pub mod logging;
#[cfg(all(doc, not(doctest)))]
pub mod manual;
pub mod markdown;
pub mod mcp;
pub mod platform;
pub mod preview;
pub mod profile;
pub mod storage;
pub mod sync;
pub mod telemetry;
#[cfg(feature = "gui")]
pub mod ui;
pub mod updater;
pub mod web;

pub const APP_ID: &str = "dev.noor.HyprPilot";
pub const TUI_APP_ID: &str = "dev.noor.HyprPilotTui";
pub const APP_NAME: &str = "HyprPilot";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

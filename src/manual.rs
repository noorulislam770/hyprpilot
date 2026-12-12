//! # HyprPilot Maintainer Manual
//!
//! Comprehensive architecture, protocol, storage, frontend, operations, and full
//! codebase call-graph manual compiled directly from `docs/manual/` into Rustdoc so
//! every code reference stays compiler-verified.
//!
//! ## Architecture & Operations Chapters
//!
//! 1. [`overview`] — System overview, crate binaries, stack, and maintainer quickstart
//! 2. [`architecture`] — C4 system topology, module ownership, and ADRs
//! 3. [`daemon_and_ipc`] — Shared `hyprpilotd` daemon, Unix sockets, concurrency, and wire protocol
//! 4. [`gui_engine`] — GTK4 / Libadwaita GUI, animated sidebar, Markdown widgets, and WebKit portals
//! 5. [`tui_engine`] — Ratatui TUI, Vim modes, scroll-lock, wrapping, mouse hitboxes, and CLI tools
//! 6. [`ai_and_preview`] — AI SSE adapters, usage telemetry, Poppler PDF, and preview pipelines
//! 7. [`storage_and_hyprland`] — SQLite WAL schema, XDG config security, and Hyprland/Kitty integration
//! 8. [`operations_and_contributing`] — Testing, deployment runbooks, troubleshooting, and doc-sync policy
//! 9. [`cloud_and_design_docs`] — Cloud Telemetry Server (`server/`), E2EE Sync Blueprint & downloadable Word SDD/HLD/LLD
//! 10. [`release_history_extended`] — Complete Extended Release Atlas & Change Breakdown (`v0.1.0`–`v0.26.0`)
//!
//! ## Complete Codebase & Call-Graph Reference
//!
//! 11. [`code_index`] — Auto-generated master inventory, cross-subsystem call matrix & hub functions
//! 12. [`code_ref`] — Per-file structs, enums, methods, doc help, `Calls`, `Called by`, and `[src]` line links

#[doc = include_str!("../docs/manual/00_overview.md")]
pub mod overview {}

#[doc = include_str!("../docs/manual/01_architecture.md")]
pub mod architecture {}

#[doc = include_str!("../docs/manual/02_daemon_and_ipc.md")]
pub mod daemon_and_ipc {}

#[doc = include_str!("../docs/manual/03_gui_engine.md")]
pub mod gui_engine {}

#[doc = include_str!("../docs/manual/04_tui_engine.md")]
pub mod tui_engine {}

#[doc = include_str!("../docs/manual/05_ai_and_preview.md")]
pub mod ai_and_preview {}

#[doc = include_str!("../docs/manual/06_storage_and_hyprland.md")]
pub mod storage_and_hyprland {}

#[doc = include_str!("../docs/manual/07_operations_and_contributing.md")]
pub mod operations_and_contributing {}

#[doc = include_str!("../docs/manual/09_cloud_and_design_docs.md")]
pub mod cloud_and_design_docs {}

#[doc = include_str!("../docs/manual/10_release_history_extended.md")]
pub mod release_history_extended {}

#[doc = include_str!("../docs/manual/08_code_index.md")]
pub mod code_index {}

/// Auto-generated per-file code inventory, signatures, and bidirectional call graphs.
pub mod code_ref {
    #[doc = include_str!("../docs/manual/code_ref/daemon.md")]
    pub mod daemon {}

    #[doc = include_str!("../docs/manual/code_ref/gui.md")]
    pub mod gui {}

    #[doc = include_str!("../docs/manual/code_ref/tui.md")]
    pub mod tui {}

    #[doc = include_str!("../docs/manual/code_ref/ai_and_preview.md")]
    pub mod ai_and_preview {}

    #[doc = include_str!("../docs/manual/code_ref/storage_and_hyprland.md")]
    pub mod storage_and_hyprland {}
}

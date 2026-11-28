//! # HyprPilot Maintainer Manual
//!
//! Comprehensive architecture, protocol, storage, frontend, and operations manual
//! compiled directly from [`docs/manual/`](https://github.com/noorulislam770/hyprpilot)
//! into Rustdoc so code references stay compiler-verified.
//!
//! ## Chapters
//!
//! 1. [`overview`] — System overview, crate binaries, stack, and maintainer quickstart
//! 2. [`architecture`] — C4 system topology, module ownership, and ADRs
//! 3. [`daemon_and_ipc`] — Shared `hyprpilotd` daemon, Unix sockets, concurrency, and wire protocol
//! 4. [`gui_engine`] — GTK4 / Libadwaita GUI, animated sidebar, Markdown widgets, and WebKit portals
//! 5. [`tui_engine`] — Ratatui TUI, Vim modes, scroll-lock, wrapping, mouse hitboxes, and CLI tools
//! 6. [`ai_and_preview`] — AI SSE adapters, usage telemetry, Poppler PDF, and preview pipelines
//! 7. [`storage_and_hyprland`] — SQLite WAL schema, XDG config security, and Hyprland/Kitty integration
//! 8. [`operations_and_contributing`] — Testing, deployment runbooks, troubleshooting, and doc-sync policy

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

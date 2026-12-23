//! Cross-platform OS abstractions for Linux (Arch/Ubuntu/Debian), macOS, and Windows.
//!
//! Isolates all OS-specific surfaces — local IPC, process detachment/relaunch,
//! file permissions & atomic executable replacement, system clipboard, and
//! desktop environment detection — behind uniform APIs so the core daemon,
//! TUI, updater, and GTK4 GUI compile cleanly across platforms.

pub mod clipboard;
pub mod desktop;
pub mod fs;
pub mod ipc;
pub mod keyring;
pub mod process;

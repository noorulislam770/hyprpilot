//! Desktop environment detection, runtime directories, and URL/path opening.

use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopEnv {
    Hyprland,
    LinuxWayland,
    LinuxX11,
    LinuxHeadless,
    MacOS,
    Windows,
}

/// Detects the active desktop environment / operating system at runtime.
pub fn current_desktop() -> DesktopEnv {
    #[cfg(target_os = "macos")]
    {
        DesktopEnv::MacOS
    }
    #[cfg(target_os = "windows")]
    {
        DesktopEnv::Windows
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")
            .is_some_and(|v| !v.is_empty())
        {
            DesktopEnv::Hyprland
        } else if std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()) {
            DesktopEnv::LinuxWayland
        } else if std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty()) {
            DesktopEnv::LinuxX11
        } else {
            DesktopEnv::LinuxHeadless
        }
    }
}

/// Returns `true` only when running inside a live Hyprland session.
pub fn is_hyprland() -> bool {
    current_desktop() == DesktopEnv::Hyprland
}

/// Human-readable label for the current desktop environment.
pub fn desktop_label() -> &'static str {
    match current_desktop() {
        DesktopEnv::Hyprland => "Hyprland (Linux)",
        DesktopEnv::LinuxWayland => "Wayland (Linux)",
        DesktopEnv::LinuxX11 => "X11 (Linux)",
        DesktopEnv::LinuxHeadless => "Linux (Headless)",
        DesktopEnv::MacOS => "macOS",
        DesktopEnv::Windows => "Windows",
    }
}

/// Returns the per-user runtime directory for HyprPilot IPC sockets / endpoint files.
pub fn runtime_dir() -> PathBuf {
    if let Some(rt) = dirs::runtime_dir() {
        return rt.join("hyprpilot");
    }
    if let Some(cache) = dirs::cache_dir() {
        return cache.join("hyprpilot").join("run");
    }
    std::env::temp_dir().join("hyprpilot-run")
}

/// Opens a URL or local file using the operating system's default handler.
pub fn open_url_or_path(target: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(target);
        c
    };

    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", "", target]);
        c
    };

    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(target);
        c
    };

    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("failed to open '{target}' with system handler"))?;
    Ok(())
}

/// Returns an OS-appropriate installation hint for Poppler (`pdfinfo`/`pdftoppm`/`pdftotext`).
pub fn poppler_install_hint() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "brew install poppler"
    }
    #[cfg(target_os = "windows")]
    {
        "install Poppler for Windows and add its bin/ folder to PATH"
    }
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        "install poppler (Arch: `sudo pacman -S poppler`, Ubuntu/Debian: `sudo apt install poppler-utils`)"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_dir_is_non_empty_and_ends_with_hyprpilot_segment() {
        let dir = runtime_dir();
        assert!(!dir.as_os_str().is_empty());
        let s = dir.to_string_lossy();
        assert!(s.contains("hyprpilot"));
    }
}

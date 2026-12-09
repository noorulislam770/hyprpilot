//! Cross-platform process detachment, relaunch (`exec` on Unix), and terminal launching.

#[cfg(any(target_os = "macos", target_os = "windows"))]
use anyhow::Context;
use anyhow::Result;
use std::path::Path;
use std::process::{Command, Stdio};

/// Detaches `cmd` into its own process group so background daemons survive parent exit.
pub fn detach_command(cmd: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
}

/// Replaces the current process with `bin` on Unix (`exec`), or spawns a fresh process on Windows.
pub fn exec_or_relaunch(bin: &Path, args: &[&str]) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let err = Command::new(bin).args(args).exec();
        anyhow::bail!("failed to exec '{}': {err}", bin.display());
    }
    #[cfg(not(unix))]
    {
        Command::new(bin)
            .args(args)
            .spawn()
            .with_context(|| format!("failed to relaunch '{}'", bin.display()))?;
        Ok(())
    }
}

/// Spawns an OS-appropriate terminal window running `tui_bin`.
pub fn spawn_terminal_for_tui(tui_bin: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        for (term, args) in [
            ("kitty", vec!["--", tui_bin.to_string_lossy().into_owned()]),
            ("wezterm", vec!["start".into(), "--".into(), tui_bin.to_string_lossy().into_owned()]),
            ("alacritty", vec!["-e".into(), tui_bin.to_string_lossy().into_owned()]),
        ] {
            let mut cmd = Command::new(term);
            cmd.args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            detach_command(&mut cmd);
            if cmd.spawn().is_ok() {
                return Ok(());
            }
        }
        Command::new("open")
            .args(["-a", "Terminal", &tui_bin.to_string_lossy()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("failed to launch macOS Terminal for hyprpilot-tui")?;
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    {
        let bin_str = tui_bin.to_string_lossy().into_owned();
        for (term, args) in [
            ("wt.exe", vec![bin_str.clone()]),
            ("wezterm.exe", vec!["start".into(), "--".into(), bin_str.clone()]),
            ("alacritty.exe", vec!["-e".into(), bin_str.clone()]),
        ] {
            let mut cmd = Command::new(term);
            cmd.args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if cmd.spawn().is_ok() {
                return Ok(());
            }
        }
        Command::new("cmd.exe")
            .args(["/C", "start", "", &bin_str])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("failed to launch Windows console for hyprpilot-tui")?;
        return Ok(());
    }

    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let bin_str = tui_bin.to_string_lossy().into_owned();
        let candidates: Vec<(&str, Vec<String>)> = vec![
            ("kitty", vec!["--".into(), bin_str.clone()]),
            ("foot", vec![bin_str.clone()]),
            ("alacritty", vec!["-e".into(), bin_str.clone()]),
            ("wezterm", vec!["start".into(), "--".into(), bin_str.clone()]),
            ("gnome-terminal", vec!["--".into(), bin_str.clone()]),
            ("konsole", vec!["-e".into(), bin_str.clone()]),
            ("xfce4-terminal", vec!["-e".into(), bin_str.clone()]),
            ("x-terminal-emulator", vec!["-e".into(), bin_str]),
        ];
        for (term, args) in candidates {
            let mut cmd = Command::new(term);
            cmd.args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            detach_command(&mut cmd);
            if cmd.spawn().is_ok() {
                return Ok(());
            }
        }
        anyhow::bail!(
            "no supported terminal emulator found (tried kitty, foot, alacritty, wezterm, gnome-terminal, konsole, xfce4-terminal, x-terminal-emulator)"
        );
    }
}

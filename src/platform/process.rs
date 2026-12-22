//! Cross-platform process detachment, relaunch (`exec` on Unix), and terminal launching.

#[cfg(any(target_os = "macos", target_os = "windows"))]
use anyhow::Context;
use anyhow::Result;
use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(unix)]
unsafe extern "C" {
    fn setsid() -> i32;
    fn kill(pid: i32, sig: i32) -> i32;
    fn signal(sig: i32, handler: usize) -> usize;
}

#[cfg(unix)]
const SIGKILL: i32 = 9;
#[cfg(unix)]
const SIGPIPE: i32 = 13;
#[cfg(unix)]
const SIGTTIN: i32 = 21;
#[cfg(unix)]
const SIGTTOU: i32 = 22;
#[cfg(unix)]
const SIG_IGN: usize = 1;

/// Detaches `cmd` into its own session/process group so background daemons survive parent exit
/// and never share a controlling terminal (`/dev/tty`).
pub fn detach_command(cmd: &mut Command) {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: `setsid()` is async-signal-safe and detaches the forked child from any
        // controlling terminal before exec.
        unsafe {
            cmd.pre_exec(|| {
                let _ = setsid();
                Ok(())
            });
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
}

/// Hardens the `hyprpilotd` daemon process itself so terminal signals (`SIGTTIN`/`SIGTTOU`)
/// or broken client pipes (`SIGPIPE`) can never stop or kill it.
pub fn isolate_daemon_process() {
    #[cfg(unix)]
    {
        // SAFETY: Ignoring SIGTTIN/SIGTTOU/SIGPIPE and attempting `setsid()` at startup
        // prevents background TTY stops or broken socket writes from terminating the daemon.
        unsafe {
            signal(SIGTTIN, SIG_IGN);
            signal(SIGTTOU, SIG_IGN);
            signal(SIGPIPE, SIG_IGN);
            let _ = setsid();
        }
    }
}

/// Isolates a spawned agent shell or SSH subprocess into its own session/process group with
/// no controlling terminal (`/dev/tty`).
pub fn isolate_child_command(cmd: &mut tokio::process::Command) {
    #[cfg(unix)]
    {
        // SAFETY: `setsid()` is async-signal-safe and prevents SSH/ProxyJump or shell
        // children from touching `/dev/tty` or leaving orphaned grandchildren outside the group.
        unsafe {
            cmd.pre_exec(|| {
                let _ = setsid();
                Ok(())
            });
        }
    }
    #[cfg(windows)]
    {
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(CREATE_NEW_PROCESS_GROUP);
    }
}

/// Forcefully terminates a subprocess and any descendants spawned in its process group/tree.
pub fn kill_process_tree(pid: u32) {
    #[cfg(unix)]
    {
        if pid > 0 && pid <= i32::MAX as u32 {
            // SAFETY: Negative PID targets the child's own isolated process group created by
            // `isolate_child_command` (`setsid()`).
            unsafe {
                let _ = kill(-(pid as i32), SIGKILL);
                let _ = kill(pid as i32, SIGKILL);
            }
        }
    }
    #[cfg(windows)]
    {
        if pid > 0 {
            let _ = Command::new("taskkill")
                .args(["/F", "/T", "/PID", &pid.to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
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
        let bin_str = tui_bin.to_string_lossy().into_owned();
        for (term, args) in [
            ("kitty", vec!["--".to_string(), bin_str.clone()]),
            ("wezterm", vec!["start".into(), "--".into(), bin_str.clone()]),
            ("alacritty", vec!["-e".into(), bin_str]),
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

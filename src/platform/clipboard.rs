//! Cross-platform system clipboard helper (`wl-copy`, `xclip`/`xsel`, `pbcopy`, `clip.exe`).

use std::io::Write;
use std::process::{Command, Stdio};

fn spawn_and_pipe(program: &str, args: &[&str], text: &str, keep_alive_reap: bool) -> bool {
    let Ok(mut child) = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take() {
        if stdin.write_all(text.as_bytes()).is_err() {
            let _ = child.kill();
            let _ = child.wait();
            return false;
        }
    }
    if keep_alive_reap {
        // Wayland (`wl-copy`) and X11 (`xclip`) may stay alive to serve paste requests.
        // Reap in a detached thread so no zombie child accumulates.
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        true
    } else {
        child.wait().is_ok_and(|s| s.success())
    }
}

/// Copies `text` to the OS clipboard using the best available native tool.
///
/// Returns `Some(tool_name)` on success, or `None` if no native clipboard tool is available
/// (callers in the TUI can fall back to OSC 52).
pub fn copy_text_native(text: &str) -> Option<&'static str> {
    #[cfg(target_os = "macos")]
    {
        if spawn_and_pipe("pbcopy", &[], text, false) {
            return Some("pbcopy");
        }
        None
    }

    #[cfg(target_os = "windows")]
    {
        if spawn_and_pipe("clip.exe", &[], text, false) {
            return Some("clip.exe");
        }
        None
    }

    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    {
        let on_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
        if on_wayland && spawn_and_pipe("wl-copy", &[], text, true) {
            return Some("wl-copy");
        }
        if spawn_and_pipe("xclip", &["-selection", "clipboard"], text, true) {
            return Some("xclip");
        }
        if spawn_and_pipe("xsel", &["--clipboard", "--input"], text, false) {
            return Some("xsel");
        }
        if !on_wayland && spawn_and_pipe("wl-copy", &[], text, true) {
            return Some("wl-copy");
        }
        None
    }
}

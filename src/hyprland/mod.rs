//! Hyprland compositor integration, multi-monitor geometry clamping, and Kitty font-zoom preservation.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::platform::ipc::LocalStream;

use crate::{APP_ID, APP_NAME, TUI_APP_ID};
use crate::storage::config::{AppConfig, format_hyprland_hotkey, socket_path, state_dir};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedGeometry {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    #[serde(default)]
    pub fullscreen: bool,
    #[serde(default)]
    pub font_size: Option<f64>,
    #[serde(default)]
    pub cell_height_px: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct HyprClient {
    address: String,
    #[serde(default)]
    class: String,
    #[serde(rename = "initialClass", default)]
    initial_class: String,
    #[serde(default)]
    title: String,
    at: [i32; 2],
    size: [i32; 2],
    #[serde(default)]
    fullscreen: i32,
    #[allow(dead_code)]
    workspace: HyprWorkspaceRef,
}

#[derive(Debug, Deserialize)]
struct HyprWorkspaceRef {
    #[allow(dead_code)]
    #[serde(default)]
    id: i64,
    #[allow(dead_code)]
    name: String,
}

fn geometry_path(filename: &str) -> PathBuf {
    state_dir().join(filename)
}

pub fn load_geometry() -> Option<SavedGeometry> {
    load_geometry_file("window.json")
}

pub fn load_geometry_file(filename: &str) -> Option<SavedGeometry> {
    let raw = fs::read_to_string(geometry_path(filename)).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_geometry(geom: &SavedGeometry) -> Result<()> {
    save_geometry_file("window.json", geom)
}

pub fn save_geometry_file(filename: &str, geom: &SavedGeometry) -> Result<()> {
    let path = geometry_path(filename);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(geom)?)?;
    Ok(())
}

fn run_hyprctl(args: &[&str]) -> Result<String> {
    let out = Command::new("hyprctl")
        .args(args)
        .output()
        .with_context(|| format!("failed to invoke hyprctl {:?}", args))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    if !out.status.success()
        || stdout.trim_start().starts_with("error:")
        || stdout.trim_start().starts_with("Invalid")
    {
        anyhow::bail!(
            "hyprctl {:?} failed: {} {}",
            args,
            stdout.trim(),
            stderr.trim()
        );
    }
    Ok(stdout)
}

fn is_lua_config() -> bool {
    hypr_config_dir().join("hyprland.lua").exists()
}

fn dispatch_focus_address(address: &str) {
    if is_lua_config() {
        let cmd = format!("hl.dsp.focus({{ window = \"address:{address}\" }})");
        let _ = run_hyprctl(&["dispatch", &cmd]);
    } else {
        let arg = format!("address:{address}");
        let _ = run_hyprctl(&["dispatch", "focuswindow", &arg]);
    }
}

fn dispatch_toggle_fullscreen() {
    if is_lua_config() {
        let _ = run_hyprctl(&[
            "dispatch",
            "hl.dsp.window.fullscreen({ mode = \"fullscreen\", action = \"toggle\" })",
        ]);
    } else {
        let _ = run_hyprctl(&["dispatch", "fullscreen", "0"]);
    }
}

fn dispatch_close_address(address: &str) {
    if is_lua_config() {
        let cmd = format!("hl.dsp.window.close({{ window = \"address:{address}\" }})");
        let _ = run_hyprctl(&["dispatch", &cmd]);
    } else {
        let arg = format!("address:{address}");
        let _ = run_hyprctl(&["dispatch", "closewindow", &arg]);
    }
}

fn find_client_by_class(class_id: &str, preferred_title: Option<&str>) -> Result<Option<HyprClient>> {
    let raw = run_hyprctl(&["-j", "clients"])?;
    let clients: Vec<HyprClient> = serde_json::from_str(&raw)?;
    let matching: Vec<HyprClient> = clients
        .into_iter()
        .filter(|c| c.class == class_id || c.initial_class == class_id)
        .collect();
    if let Some(title) = preferred_title {
        if let Some(pos) = matching.iter().position(|c| c.title == title) {
            return Ok(Some(matching.into_iter().nth(pos).unwrap()));
        }
    }
    Ok(matching.into_iter().next())
}

fn find_hyprpilot_client() -> Result<Option<HyprClient>> {
    find_client_by_class(APP_ID, Some(APP_NAME))
}

#[derive(Debug, Clone, Deserialize)]
struct HyprMonitor {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    #[serde(default)]
    focused: bool,
}

fn fetch_monitors() -> Vec<HyprMonitor> {
    let Ok(raw) = run_hyprctl(&["-j", "monitors"]) else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn clamp_geometry_to_monitor_bounds(
    geom: &SavedGeometry,
    monitors: &[(i32, i32, i32, i32, bool)],
) -> SavedGeometry {
    if monitors.is_empty() {
        return geom.clone();
    }
    // Always target the currently focused monitor so the popup appears where the user is looking.
    let target = monitors
        .iter()
        .find(|&&(_, _, _, _, f)| f)
        .unwrap_or(&monitors[0]);

    let (mx, my, mw, mh, _) = *target;
    let cx = geom.x + geom.width / 2;
    let cy = geom.y + geom.height / 2;
    let w = geom.width.min((mw - 24).max(360)).max(360);
    let h = geom.height.min((mh - 24).max(300)).max(300);
    let on_target = cx >= mx && cx < mx + mw && cy >= my && cy < my + mh;
    let (x, y) = if on_target {
        (
            geom.x.clamp(mx, mx + (mw - w).max(0)),
            geom.y.clamp(my, my + (mh - h).max(0)),
        )
    } else {
        (mx + (mw - w) / 2, my + (mh - h) / 2)
    };
    SavedGeometry {
        x,
        y,
        width: w,
        height: h,
        fullscreen: geom.fullscreen,
        font_size: geom.font_size,
        cell_height_px: geom.cell_height_px,
    }
}

fn apply_geometry_to_address(address: &str, geom: &SavedGeometry) {
    let monitors: Vec<(i32, i32, i32, i32, bool)> = fetch_monitors()
        .into_iter()
        .map(|m| (m.x, m.y, m.width, m.height, m.focused))
        .collect();
    let geom = clamp_geometry_to_monitor_bounds(geom, &monitors);
    if is_lua_config() {
        let resize_cmd = format!(
            "hl.dsp.window.resize({{ x = {}, y = {}, relative = false, window = \"address:{address}\" }})",
            geom.width, geom.height
        );
        let move_cmd = format!(
            "hl.dsp.window.move({{ x = {}, y = {}, relative = false, window = \"address:{address}\" }})",
            geom.x, geom.y
        );
        let _ = run_hyprctl(&["dispatch", &resize_cmd]);
        let _ = run_hyprctl(&["dispatch", &move_cmd]);
    } else {
        let size_arg = format!("exact {} {},address:{}", geom.width, geom.height, address);
        let pos_arg = format!("exact {} {},address:{}", geom.x, geom.y, address);
        let _ = run_hyprctl(&["dispatch", "resizewindowpixel", &size_arg]);
        let _ = run_hyprctl(&["dispatch", "movewindowpixel", &pos_arg]);
    }
}

fn snapshot_client_geometry(client: &HyprClient) -> SavedGeometry {
    let is_fs = client.fullscreen > 0;
    // Preserve last non-fullscreen floating bounds when toggling from fullscreen.
    if is_fs {
        if let Some(mut prev) = load_geometry() {
            prev.fullscreen = true;
            return prev;
        }
    }
    SavedGeometry {
        x: client.at[0],
        y: client.at[1],
        width: client.size[0].max(360),
        height: client.size[1].max(300),
        fullscreen: is_fs,
        font_size: None,
        cell_height_px: None,
    }
}

pub fn send_ipc_command(cmd: &str) -> bool {
    let path = socket_path();
    let Ok(mut stream) = LocalStream::connect(&path) else {
        return false;
    };
    let line = format!("{cmd}\n");
    stream.write_all(line.as_bytes()).is_ok()
}

pub fn snapshot_and_save_geometry() -> Result<Option<HyprClientSnapshot>> {
    let Some(client) = find_hyprpilot_client()? else {
        return Ok(None);
    };
    let geom = snapshot_client_geometry(&client);
    save_geometry(&geom)?;
    Ok(Some(HyprClientSnapshot {
        address: client.address,
        fullscreen: client.fullscreen > 0,
    }))
}

pub struct HyprClientSnapshot {
    pub address: String,
    pub fullscreen: bool,
}

pub fn hide_window() -> Result<()> {
    if crate::platform::desktop::is_hyprland() {
        let _ = snapshot_and_save_geometry();
    }
    if send_ipc_command("HIDE") {
        return Ok(());
    }
    Ok(())
}

pub fn restore_geometry_when_mapped() {
    if !crate::platform::desktop::is_hyprland() {
        return;
    }
    restore_geometry_for(APP_ID, Some(APP_NAME), "window.json");
}

fn fetch_active_workspace_id() -> Option<i64> {
    let raw = run_hyprctl(&["-j", "activeworkspace"]).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    val.get("id").and_then(|v| v.as_i64())
}

fn dispatch_move_to_workspace(address: &str, ws_id: i64) {
    if is_lua_config() {
        let cmd = format!(
            "hl.dsp.window.move({{ workspace = {ws_id}, window = \"address:{address}\" }})"
        );
        if run_hyprctl(&["dispatch", &cmd]).is_ok() {
            return;
        }
    }
    let arg = format!("{ws_id},address:{address}");
    let _ = run_hyprctl(&["dispatch", "movetoworkspacesilent", &arg]);
}

fn restore_geometry_for(class_id: &str, preferred_title: Option<&str>, geom_file: &str) {
    let saved = load_geometry_file(geom_file);
    let active_ws = fetch_active_workspace_id();
    for _ in 0..150 {
        if let Ok(Some(client)) = find_client_by_class(class_id, preferred_title) {
            if let Some(ws_id) = active_ws {
                if client.workspace.id != ws_id {
                    dispatch_move_to_workspace(&client.address, ws_id);
                }
            }
            if let Some(ref geom) = saved {
                apply_geometry_to_address(&client.address, geom);
            } else {
                let fallback = SavedGeometry {
                    x: 0,
                    y: 0,
                    width: 960,
                    height: 540,
                    fullscreen: false,
                    font_size: None,
                    cell_height_px: None,
                };
                apply_geometry_to_address(&client.address, &fallback);
            }
            dispatch_focus_address(&client.address);
            if saved.as_ref().is_some_and(|g| g.fullscreen) && client.fullscreen == 0 {
                dispatch_toggle_fullscreen();
            }
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

pub fn toggle_or_launch() -> Result<()> {
    if !crate::platform::desktop::is_hyprland() {
        if !send_ipc_command("TOGGLE") {
            if !gui_binary_available() {
                // TUI-only installs (e.g. Ubuntu 22.04, whose GTK/libadwaita are too old
                // for the GUI): the GUI shortcut opens the TUI instead of failing silently.
                return toggle_tui_or_launch();
            }
            launch_hyprpilot_detached()?;
        }
        return Ok(());
    }

    if find_hyprpilot_client()?.is_some() {
        let _ = snapshot_and_save_geometry();
        if send_ipc_command("HIDE") {
            return Ok(());
        }
    }

    if !send_ipc_command("SHOW") {
        if !gui_binary_available() {
            return toggle_tui_or_launch();
        }
        launch_hyprpilot_detached()?;
    }

    restore_geometry_when_mapped();
    Ok(())
}

pub fn toggle_tui_or_launch() -> Result<()> {
    if !crate::platform::desktop::is_hyprland() {
        return crate::platform::process::spawn_terminal_for_tui(&resolve_sibling_bin(
            "hyprpilot-tui",
        ));
    }

    if let Some(client) = find_client_by_class(TUI_APP_ID, None)? {
        let mut geom = snapshot_client_geometry(&client);
        let prev = load_geometry_file("tui-window.json");
        let prev_font = prev
            .as_ref()
            .and_then(|g| g.font_size)
            .unwrap_or_else(default_kitty_font_size);
        let prev_cell_h = prev.as_ref().and_then(|g| g.cell_height_px);

        if let Some(lines) = read_kitty_lines() {
            if lines > 0 {
                let cur_cell_h = client.size[1] as f64 / lines as f64;
                let font_size = match prev_cell_h {
                    Some(pch) if pch > 1.0 => compute_zoomed_font_size(prev_font, pch, cur_cell_h),
                    _ => prev_font,
                };
                geom.font_size = Some(font_size);
                geom.cell_height_px = Some(cur_cell_h);
            }
        } else {
            geom.font_size = Some(prev_font);
            geom.cell_height_px = prev_cell_h;
        }

        let _ = save_geometry_file("tui-window.json", &geom);
        dispatch_close_address(&client.address);
        let _ = fs::remove_file(kitty_socket_path());
        return Ok(());
    }

    launch_tui_terminal_detached()?;
    restore_geometry_for(TUI_APP_ID, None, "tui-window.json");

    // Baseline cell_height_px on first launch if not yet recorded
    let needs_baseline = load_geometry_file("tui-window.json")
        .is_none_or(|g| g.cell_height_px.is_none() || g.font_size.is_none());
    if needs_baseline {
        for _ in 0..20 {
            thread::sleep(Duration::from_millis(40));
            if let (Ok(Some(client)), Some(lines)) =
                (find_client_by_class(TUI_APP_ID, None), read_kitty_lines())
            {
                if lines > 0 {
                    let mut geom = load_geometry_file("tui-window.json")
                        .unwrap_or_else(|| snapshot_client_geometry(&client));
                    if geom.font_size.is_none() {
                        geom.font_size = Some(default_kitty_font_size());
                    }
                    geom.cell_height_px = Some(client.size[1] as f64 / lines as f64);
                    let _ = save_geometry_file("tui-window.json", &geom);
                    break;
                }
            }
        }
    }
    Ok(())
}

fn kitty_socket_path() -> PathBuf {
    dirs::runtime_dir()
        .unwrap_or_else(state_dir)
        .join("hyprpilot-kitty.sock")
}

fn read_kitty_lines() -> Option<u32> {
    let sock = kitty_socket_path();
    if !sock.exists() {
        return None;
    }
    let out = Command::new("kitty")
        .args(["@", "--to", &format!("unix:{}", sock.display()), "ls"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let val: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    val.as_array()?
        .first()?
        .get("tabs")?
        .as_array()?
        .first()?
        .get("windows")?
        .as_array()?
        .first()?
        .get("lines")?
        .as_u64()
        .map(|n| n as u32)
}

fn default_kitty_font_size() -> f64 {
    let conf = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("kitty/kitty.conf");
    if let Ok(raw) = fs::read_to_string(conf) {
        for line in raw.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("font_size") {
                if let Ok(sz) = rest.trim().parse::<f64>() {
                    if (6.0..=48.0).contains(&sz) {
                        return sz;
                    }
                }
            }
        }
    }
    12.0
}

pub fn compute_zoomed_font_size(prev_font: f64, prev_cell_h: f64, cur_cell_h: f64) -> f64 {
    let raw = prev_font * (cur_cell_h / prev_cell_h);
    ((raw * 2.0).round() / 2.0).clamp(6.0, 48.0)
}

fn resolve_sibling_bin(name: &str) -> PathBuf {
    let bin_name = crate::platform::fs::binary_filename(name);
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|dir| dir.join(&bin_name)))
        .filter(|p| p.exists())
        .unwrap_or_else(|| PathBuf::from(bin_name))
}

/// Finds `name` next to the running executable, falling back to a `PATH` search.
fn find_sibling_or_path(name: &str) -> Option<PathBuf> {
    let bin_name = crate::platform::fs::binary_filename(name);
    let sibling = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|dir| dir.join(&bin_name)))
        .filter(|p| p.is_file());
    sibling.or_else(|| {
        let path = std::env::var_os("PATH")?;
        find_in_dirs(std::env::split_paths(&path), &bin_name)
    })
}

fn find_in_dirs(dirs: impl IntoIterator<Item = PathBuf>, bin_name: &str) -> Option<PathBuf> {
    dirs.into_iter()
        .filter(|d| !d.as_os_str().is_empty())
        .map(|d| d.join(bin_name))
        .find(|p| p.is_file())
}

/// `true` when the GTK GUI binary (`hyprpilot`) is installed **and loads** on this
/// system. TUI-only builds (`--no-default-features`) ship without it, and a GUI built
/// for a newer distro (e.g. the Ubuntu 24.04 `.deb` on 22.04) exits at load time with
/// missing glibc/libadwaita symbols, so a bare existence check is not enough.
pub fn gui_binary_available() -> bool {
    find_sibling_or_path("hyprpilot").is_some_and(|bin| {
        Command::new(bin)
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    })
}

fn launch_hyprpilot_detached() -> Result<()> {
    let bin = resolve_sibling_bin("hyprpilot");
    let mut cmd = Command::new(bin);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    crate::platform::process::detach_command(&mut cmd);
    cmd.spawn()
        .context("failed to launch hyprpilot binary")?;
    Ok(())
}

fn command_exists(bin: &str) -> bool {
    Command::new("which")
        .arg(bin)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn launch_tui_terminal_detached() -> Result<()> {
    let tui_bin = resolve_sibling_bin("hyprpilot-tui");
    let tui_str = tui_bin.to_string_lossy().into_owned();

    let mut cmd = if command_exists("kitty") {
        let sock = kitty_socket_path();
        let _ = fs::remove_file(&sock);
        let listen_arg = format!("unix:{}", sock.display());
        let mut c = Command::new("kitty");
        c.args([
            "--class",
            TUI_APP_ID,
            "--title",
            "HyprPilot TUI",
            "-o",
            "allow_remote_control=socket-only",
            "--listen-on",
            &listen_arg,
        ]);
        if let Some(sz) = load_geometry_file("tui-window.json").and_then(|g| g.font_size) {
            c.args(["-o", &format!("font_size={sz}")]);
        }
        c.arg(&tui_str);
        c
    } else if command_exists("foot") {
        let mut c = Command::new("foot");
        c.args([
            &format!("--app-id={TUI_APP_ID}"),
            "--title=HyprPilot TUI",
            &tui_str,
        ]);
        c
    } else if command_exists("alacritty") {
        let mut c = Command::new("alacritty");
        c.args(["--class", TUI_APP_ID, "-t", "HyprPilot TUI", "-e", &tui_str]);
        c
    } else if command_exists("wezterm") {
        let mut c = Command::new("wezterm");
        c.args(["start", "--class", TUI_APP_ID, "--", &tui_str]);
        c
    } else {
        anyhow::bail!("No supported terminal emulator found (tried kitty, foot, alacritty, wezterm)");
    };

    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("failed to launch hyprpilot-tui in terminal")?;
    Ok(())
}

pub fn hypr_config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("hypr")
}

/// Quotes `s` for `sh -c` (Hyprland runs `exec` commands through the shell). Plain paths are
/// left untouched so the generated config stays readable.
pub fn shell_quote(s: &str) -> String {
    let safe = !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-+:,@%=".contains(c));
    if safe {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

/// Quotes one `Exec=` argument per the Desktop Entry spec (double quotes; `"`, `` ` ``, `$`
/// and `\` backslash-escaped).
fn desktop_exec_quote(s: &str) -> String {
    if !s.is_empty() && !s.chars().any(|c| " \t\"'`$\\><~|&;*?#()".contains(c)) {
        return s.to_string();
    }
    let mut out = String::from("\"");
    for c in s.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// Escapes `s` for use inside a double-quoted Lua string literal.
fn lua_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            c => out.push(c),
        }
    }
    out
}

pub fn render_hyprland_lua(toggle_hotkey: &str, tui_hotkey: &str, toggle_cmd: &str) -> String {
    let (lua_hotkey, _) = format_hyprland_hotkey(toggle_hotkey);
    let (lua_tui_hotkey, _) = format_hyprland_hotkey(tui_hotkey);
    let lua_hotkey = lua_escape(&lua_hotkey);
    let lua_tui_hotkey = lua_escape(&lua_tui_hotkey);
    let exec_gui = lua_escape(&shell_quote(toggle_cmd));
    let exec_tui = lua_escape(&format!("{} --tui", shell_quote(toggle_cmd)));
    format!(
        "-- Auto-generated by HyprPilot. Edit hotkeys in HyprPilot Settings or ~/.config/hyprpilot/config.toml\n\
hl.window_rule({{\n\
    name = \"hyprpilot\",\n\
    match = {{ class = \"^{APP_ID}$\" }},\n\
    float = true,\n\
    center = true,\n\
    size = \"(monitor_w*0.5) (monitor_h*0.5)\",\n\
}})\n\n\
hl.window_rule({{\n\
    name = \"hyprpilot-tui\",\n\
    match = {{ class = \"^{TUI_APP_ID}$\" }},\n\
    float = true,\n\
    center = true,\n\
    size = \"(monitor_w*0.5) (monitor_h*0.5)\",\n\
}})\n\n\
hl.bind(\"{lua_hotkey}\", hl.dsp.exec_cmd(\"{exec_gui}\"), {{ description = \"Toggle HyprPilot AI Assistant\" }})\n\
hl.bind(\"{lua_tui_hotkey}\", hl.dsp.exec_cmd(\"{exec_tui}\"), {{ description = \"Toggle HyprPilot TUI Assistant\" }})\n"
    )
}

pub fn render_hyprland_conf(toggle_hotkey: &str, tui_hotkey: &str, toggle_cmd: &str) -> String {
    let (_, conf_hotkey) = format_hyprland_hotkey(toggle_hotkey);
    let (_, conf_tui_hotkey) = format_hyprland_hotkey(tui_hotkey);
    let exec_cmd = shell_quote(toggle_cmd);
    format!(
        "# Auto-generated by HyprPilot. Edit hotkeys in HyprPilot Settings or ~/.config/hyprpilot/config.toml\n\
windowrulev2 = float, class:^({APP_ID})$\n\
windowrulev2 = size 50% 50%, class:^({APP_ID})$\n\
windowrulev2 = center, class:^({APP_ID})$\n\n\
windowrulev2 = float, class:^({TUI_APP_ID})$\n\
windowrulev2 = size 50% 50%, class:^({TUI_APP_ID})$\n\
windowrulev2 = center, class:^({TUI_APP_ID})$\n\n\
bind = {conf_hotkey}, exec, {exec_cmd}\n\
bind = {conf_tui_hotkey}, exec, {exec_cmd} --tui\n"
    )
}

fn resolve_toggle_command() -> String {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join("hyprpilot-toggle");
            if candidate.exists() {
                return candidate.display().to_string();
            }
        }
    }
    "hyprpilot-toggle".to_string()
}

/// Writes ~/.config/hypr/hyprpilot.lua & hyprpilot.conf, ensures ML4W custom.lua
/// (or hyprland.conf fallback) sources it, and optionally reloads Hyprland.
pub fn sync_hyprland_config(cfg: &AppConfig, reload_hyprland: bool) -> Result<PathBuf> {
    let hypr_dir = hypr_config_dir();
    fs::create_dir_all(&hypr_dir)?;

    let toggle_cmd = resolve_toggle_command();
    let lua_path = hypr_dir.join("hyprpilot.lua");
    let conf_path = hypr_dir.join("hyprpilot.conf");

    fs::write(
        &lua_path,
        render_hyprland_lua(&cfg.toggle_hotkey, &cfg.tui_toggle_hotkey, &toggle_cmd),
    )?;
    fs::write(
        &conf_path,
        render_hyprland_conf(&cfg.toggle_hotkey, &cfg.tui_toggle_hotkey, &toggle_cmd),
    )?;

    let hyprland_lua = hypr_dir.join("hyprland.lua");
    let custom_lua = hypr_dir.join("custom.lua");
    if hyprland_lua.exists() {
        ensure_line_in_file(&custom_lua, "pcall(require, \"hyprpilot\")")?;
    } else {
        let hyprland_conf = hypr_dir.join("hyprland.conf");
        if hyprland_conf.exists() {
            ensure_line_in_file(&hyprland_conf, "source = ~/.config/hypr/hyprpilot.conf")?;
        }
    }

    if reload_hyprland {
        let _ = run_hyprctl(&["reload"]);
    }
    let _ = install_desktop_entries();
    Ok(lua_path)
}

/// Scalable application icon, installed into the user's `hicolor` theme.
const APP_ICON_SVG: &str = include_str!("../../assets/dev.noor.HyprPilot.svg");

/// Installs launcher entries named after the Wayland app IDs (so docks and launchers match the
/// running window to its entry) plus the scalable app icon. Replaces the pre-0.5 entries.
fn install_desktop_entries() -> Result<()> {
    let data_dir = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    let apps_dir = data_dir.join("applications");
    fs::create_dir_all(&apps_dir)?;

    let icon_dir = data_dir.join("icons/hicolor/scalable/apps");
    fs::create_dir_all(&icon_dir)?;
    let icon_path = icon_dir.join(format!("{APP_ID}.svg"));
    if fs::read_to_string(&icon_path).ok().as_deref() != Some(APP_ICON_SVG) {
        fs::write(&icon_path, APP_ICON_SVG)?;
    }

    let gui_bin = resolve_sibling_bin("hyprpilot");
    let toggle_bin = resolve_sibling_bin("hyprpilot-toggle");

    let gui_desktop = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={APP_NAME}\n\
         Comment=Lightweight AI assistant for Hyprland\n\
         Exec={}\n\
         Icon={APP_ID}\n\
         StartupWMClass={APP_ID}\n\
         Terminal=false\n\
         Categories=Utility;Network;\n\
         Keywords=AI;Chat;Assistant;LLM;\n",
        desktop_exec_quote(&gui_bin.display().to_string())
    );
    fs::write(apps_dir.join(format!("{APP_ID}.desktop")), gui_desktop)?;

    let tui_desktop = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={APP_NAME} TUI\n\
         Comment=Terminal AI assistant and Markdown viewer\n\
         Exec={} --tui\n\
         Icon={APP_ID}\n\
         StartupWMClass={TUI_APP_ID}\n\
         Terminal=false\n\
         Categories=Utility;ConsoleOnly;\n",
        desktop_exec_quote(&toggle_bin.display().to_string())
    );
    fs::write(apps_dir.join(format!("{TUI_APP_ID}.desktop")), tui_desktop)?;

    for legacy in ["hyprpilot.desktop", "hyprpilot-tui.desktop"] {
        let _ = fs::remove_file(apps_dir.join(legacy));
    }
    Ok(())
}

fn ensure_line_in_file(path: &Path, line: &str) -> Result<()> {
    let existing = if path.exists() {
        fs::read_to_string(path)?
    } else {
        String::new()
    };
    if existing.lines().any(|l| l.trim() == line.trim()) {
        return Ok(());
    }
    let mut updated = existing;
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(line);
    updated.push('\n');
    fs::write(path, updated)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_in_dirs_skips_missing_and_empty_entries() {
        let root = std::env::temp_dir().join(format!("hyprpilot-path-test-{}", std::process::id()));
        let (empty, with_bin) = (root.join("empty"), root.join("bin"));
        fs::create_dir_all(&empty).unwrap();
        fs::create_dir_all(&with_bin).unwrap();
        fs::write(with_bin.join("hyprpilot"), b"").unwrap();
        // A directory with the binary's name must not count as the binary.
        fs::create_dir_all(empty.join("hyprpilot-tui")).unwrap();

        let dirs = || vec![PathBuf::new(), empty.clone(), with_bin.clone()];
        assert_eq!(find_in_dirs(dirs(), "hyprpilot"), Some(with_bin.join("hyprpilot")));
        assert_eq!(find_in_dirs(dirs(), "hyprpilot-tui"), None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn toggle_command_is_quoted_for_shell_lua_and_desktop() {
        assert_eq!(shell_quote("/usr/bin/hyprpilot-toggle"), "/usr/bin/hyprpilot-toggle");
        assert_eq!(shell_quote("/home/a b/it's"), "'/home/a b/it'\\''s'");
        let lua = render_hyprland_lua("SUPER, A", "SUPER SHIFT, A", "/home/a b/hyprpilot-toggle");
        assert!(lua.contains(r#"hl.dsp.exec_cmd("'/home/a b/hyprpilot-toggle'")"#), "{lua}");
        assert!(lua.contains(r#"hl.dsp.exec_cmd("'/home/a b/hyprpilot-toggle' --tui")"#));
        let conf = render_hyprland_conf("SUPER, A", "SUPER SHIFT, A", "/home/a b/hyprpilot-toggle");
        assert!(conf.contains("exec, '/home/a b/hyprpilot-toggle' --tui"));
        assert_eq!(lua_escape(r#"a"b\c"#), r#"a\"b\\c"#);
        assert_eq!(desktop_exec_quote("/opt/hp/bin"), "/opt/hp/bin");
        assert_eq!(desktop_exec_quote("/home/a b/$x"), r#""/home/a b/\$x""#);
    }

    #[test]
    fn rendered_configs_use_custom_hotkey() {
        let lua = render_hyprland_lua("SUPER + A", "ALT + SHIFT + SPACE", "hyprpilot-toggle");
        assert!(lua.contains("hl.bind(\"SUPER + A\""));
        assert!(lua.contains("hl.bind(\"ALT + SHIFT + SPACE\""));
        assert!(lua.contains("hyprpilot-toggle --tui"));
        assert!(lua.contains("size = \"(monitor_w*0.5) (monitor_h*0.5)\""));

        let conf = render_hyprland_conf("SUPER + A", "ALT + SHIFT + SPACE", "hyprpilot-toggle");
        assert!(conf.contains("bind = SUPER, A, exec, hyprpilot-toggle"));
        assert!(conf.contains("bind = ALT SHIFT, SPACE, exec, hyprpilot-toggle --tui"));
        assert!(conf.contains("windowrulev2 = size 50% 50%"));
    }

    #[test]
    fn parses_special_workspace_without_id() {
        let json = r#"[{
            "address": "0x123",
            "class": "dev.noor.HyprPilot",
            "initialClass": "dev.noor.HyprPilot",
            "at": [100, 100],
            "size": [900, 500],
            "fullscreen": 0,
            "workspace": { "address": "special", "type": "special", "name": "special:hyprpilot" }
        }]"#;
        let clients: Vec<HyprClient> = serde_json::from_str(json).unwrap();
        assert_eq!(clients[0].workspace.name, "special:hyprpilot");
    }

    #[test]
    fn zoom_font_size_scales_and_rounds_cleanly() {
        // Window height 540px: 30 rows (18px/row) at 12pt -> zoomed out to 38 rows (14.21px/row)
        let zoomed_out = compute_zoomed_font_size(12.0, 540.0 / 30.0, 540.0 / 38.0);
        assert_eq!(zoomed_out, 9.5);

        // Resized window without zooming keeps same cell height -> same font size
        let resized_only = compute_zoomed_font_size(9.5, 14.21, 14.21);
        assert_eq!(resized_only, 9.5);
    }

    #[test]
    fn clamps_offscreen_geometry_to_focused_monitor() {
        // Off-screen saved bounds (e.g. unplugged monitor at 2511,69) when eDP-1 is at 2849,1080 (1920x1080)
        let saved = SavedGeometry {
            x: 2511,
            y: 69,
            width: 960,
            height: 540,
            fullscreen: false,
            font_size: None,
            cell_height_px: None,
        };
        let monitors = [(2849, 1080, 1920, 1080, true)];
        let clamped = clamp_geometry_to_monitor_bounds(&saved, &monitors);
        // Should center inside eDP-1: x = 2849 + (1920-960)/2 = 3329, y = 1080 + (1080-540)/2 = 1350
        assert_eq!(clamped.x, 3329);
        assert_eq!(clamped.y, 1350);
    }
}

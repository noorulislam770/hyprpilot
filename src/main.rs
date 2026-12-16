#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use anyhow::Result;
use gtk4::prelude::*;
use libadwaita as adw;
use std::cell::RefCell;
use std::rc::Rc;

use hyprpilot::{APP_ID, APP_VERSION};
use hyprpilot::daemon::BUILD_ID;
use hyprpilot::hyprland::{
    hide_window, restore_geometry_when_mapped, send_ipc_command, sync_hyprland_config,
    toggle_or_launch,
};
use hyprpilot::storage::config::AppConfig;
use hyprpilot::ui::{
    load_css,
    window::{build_main_window_with_preview, run_gui_self_test},
};

fn main() -> Result<()> {
    #[cfg(target_os = "windows")]
    configure_windows_gtk_runtime();

    let args: Vec<String> = std::env::args().collect();
    let mut initial_preview: Option<String> = None;
    match args.get(1).map(|s| s.as_str()) {
        Some("--daemon") => return hyprpilot::daemon::run_daemon(),
        Some("--self-test") => {
            let app = adw::Application::builder()
                .application_id("dev.noor.HyprPilotSelfTest")
                .build();
            app.connect_startup(|_| load_css());
            app.connect_activate(|app| run_gui_self_test(app));
            let code = app.run_with_args::<String>(&[]);
            if code != gtk4::glib::ExitCode::SUCCESS {
                let exit_num: u8 = code.into();
                anyhow::bail!("GUI self-test failed with code {exit_num}");
            }
            println!("GUI_SELF_TEST_OK");
            return Ok(());
        }
        Some("--preview") => {
            let target = args.get(2).cloned().unwrap_or_default();
            if target.trim().is_empty() {
                anyhow::bail!("usage: hyprpilot --preview <file>");
            }
            // A running GUI resolves paths against its own cwd, so send an absolute path.
            let target = std::fs::canonicalize(&target)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or(target);
            if send_ipc_command(&format!("PREVIEW:{target}")) {
                restore_geometry_when_mapped();
                return Ok(());
            }
            initial_preview = Some(target);
        }
        Some("--install-hyprland") => {
            let cfg = AppConfig::load()?;
            let path = sync_hyprland_config(&cfg, true)?;
            println!("Installed Hyprland integration at {}", path.display());
            return Ok(());
        }
        Some("--toggle") => return toggle_or_launch(),
        Some("--hide") => return hide_window(),
        Some("--quit") => {
            let _ = send_ipc_command("QUIT");
            return Ok(());
        }
        Some("--check-update") => return hyprpilot::updater::run_cli_check_update(),
        Some("--update") => return hyprpilot::updater::run_cli_update(),
        Some("--report-bug") => return hyprpilot::bug_report::run_cli_report_bug(&args[2..]),
        Some("--version") | Some("-V") => {
            println!("hyprpilot {APP_VERSION} (build {BUILD_ID})");
            return Ok(());
        }
        Some("--help") | Some("-h") => {
            println!("{}", hyprpilot::cli_help::gui_help());
            return Ok(());
        }
        Some(unknown) if unknown.starts_with('-') => {
            anyhow::bail!(
                "unknown option: '{unknown}'\nRun 'hyprpilot --help' to see available options."
            );
        }
        _ => {}
    }

    // If a background instance is already alive, show & focus it immediately.
    if initial_preview.is_none() && send_ipc_command("SHOW") {
        restore_geometry_when_mapped();
        return Ok(());
    }

    let app = adw::Application::builder().application_id(APP_ID).build();
    let hold_guard: Rc<RefCell<Option<gtk4::gio::ApplicationHoldGuard>>> =
        Rc::new(RefCell::new(None));
    let win_slot: Rc<RefCell<Option<adw::ApplicationWindow>>> = Rc::new(RefCell::new(None));

    let hold_startup = hold_guard.clone();
    app.connect_startup(move |app| {
        *hold_startup.borrow_mut() = Some(app.hold());
        load_css();
    });

    app.connect_activate(move |app| {
        if let Some(win) = win_slot.borrow().as_ref() {
            win.set_visible(true);
            win.present();
            return;
        }
        let win = build_main_window_with_preview(app, initial_preview.as_deref());
        *win_slot.borrow_mut() = Some(win.clone());
        win.present();
    });

    let code = app.run_with_args::<String>(&[]);
    if code != gtk4::glib::ExitCode::SUCCESS {
        let exit_num: u8 = code.into();
        anyhow::bail!("GTK application exited with code {exit_num}");
    }
    Ok(())
}

/// Configures bundled GTK4/GLib/GDK-Pixbuf environment paths on Windows before GTK initializes.
///
/// Portable Windows builds ship `share/glib-2.0/schemas`, `lib/gdk-pixbuf-2.0`, and DLLs next to
/// `hyprpilot.exe`. Without setting these variables explicitly, launching `hyprpilot.exe` from
/// another working directory (or via PATH/Start Menu) causes GLib/GTK4 to abort looking for
/// MSYS2 build-machine paths, or crash on incompatible WGL/Vulkan drivers.
#[cfg(target_os = "windows")]
fn configure_windows_gtk_runtime() {
    use std::path::PathBuf;

    // Default to the rock-solid Cairo GSK renderer on Windows unless the user overrides it,
    // avoiding OpenGL/WGL/Vulkan driver crashes on laptops and virtualized GPUs.
    if std::env::var_os("GSK_RENDERER").is_none() {
        // SAFETY: Called at the very beginning of `main()` before any threads or GTK init.
        unsafe { std::env::set_var("GSK_RENDERER", "cairo") };
    }

    let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
    else {
        return;
    };

    let schemas_dir = exe_dir.join("share").join("glib-2.0").join("schemas");
    if schemas_dir.is_dir() && std::env::var_os("GSETTINGS_SCHEMA_DIR").is_none() {
        unsafe { std::env::set_var("GSETTINGS_SCHEMA_DIR", &schemas_dir) };
    }

    let share_dir = exe_dir.join("share");
    if share_dir.is_dir() && std::env::var_os("XDG_DATA_DIRS").is_none() {
        unsafe { std::env::set_var("XDG_DATA_DIRS", &share_dir) };
    }

    // Resolve gdk-pixbuf loaders.cache with absolute paths so SVG/PNG icons load from any cwd.
    let pixbuf_base = exe_dir.join("lib").join("gdk-pixbuf-2.0");
    if let Ok(entries) = std::fs::read_dir(&pixbuf_base) {
        for entry in entries.flatten() {
            let ver_dir = entry.path();
            let loaders_dir = ver_dir.join("loaders");
            let cache_src = ver_dir.join("loaders.cache");
            if loaders_dir.is_dir() && std::env::var_os("GDK_PIXBUF_MODULEDIR").is_none() {
                unsafe { std::env::set_var("GDK_PIXBUF_MODULEDIR", &loaders_dir) };
            }
            if cache_src.is_file() && std::env::var_os("GDK_PIXBUF_MODULE_FILE").is_none() {
                if let Ok(raw) = std::fs::read_to_string(&cache_src) {
                    let abs_prefix = exe_dir.to_string_lossy().replace('\\', "/");
                    let abs_prefix = abs_prefix.trim_end_matches('/');
                    let rewritten: String = raw
                        .lines()
                        .map(|line| {
                            if let Some(rest) = line.strip_prefix("\"lib/gdk-pixbuf-2.0/") {
                                format!("\"{abs_prefix}/lib/gdk-pixbuf-2.0/{rest}")
                            } else {
                                line.to_string()
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    let runtime_dir = hyprpilot::storage::config::state_dir();
                    let _ = std::fs::create_dir_all(&runtime_dir);
                    let runtime_cache: PathBuf = runtime_dir.join("loaders.cache");
                    if std::fs::write(&runtime_cache, rewritten).is_ok() {
                        unsafe { std::env::set_var("GDK_PIXBUF_MODULE_FILE", &runtime_cache) };
                    } else {
                        unsafe { std::env::set_var("GDK_PIXBUF_MODULE_FILE", &cache_src) };
                    }
                    break;
                }
            }
        }
    }

    // Install a panic hook that appends crash details to gui-startup.log for diagnostics.
    let log_path = hyprpilot::storage::config::state_dir().join("gui-startup.log");
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(parent) = log_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let msg = format!(
            "[{}] PANIC: {info}\n",
            chrono::Utc::now().to_rfc3339()
        );
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .and_then(|mut f| std::io::Write::write_all(&mut f, msg.as_bytes()));
        prev_hook(info);
    }));
}

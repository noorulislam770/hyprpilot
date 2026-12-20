use gtk4::gdk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::{Cell, RefCell};
use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::rc::Rc;
use tokio::sync::mpsc;

use crate::platform::ipc::LocalListener;

use super::native_chat::NativeChatPane;
use super::preview::PreviewPane;
use super::settings::show_settings_dialog;
use super::web_portal::WebPortalPane;
use crate::APP_NAME;
use crate::hyprland::snapshot_and_save_geometry;
use crate::preview::expand_user_path;
use crate::storage::config::{AppConfig, socket_path};

fn persist_pending_zoom(
    pending: Rc<RefCell<Option<u16>>>,
    saving: Rc<Cell<bool>>,
    config: Rc<RefCell<AppConfig>>,
    pane: NativeChatPane,
) {
    if saving.replace(true) {
        return;
    }
    let Some(zoom) = pending.borrow_mut().take() else {
        saving.set(false);
        return;
    };

    let (tx, rx) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let result = AppConfig::load()
            .and_then(|mut disk_config| {
                disk_config.gui_zoom_percent = zoom;
                disk_config.save()
            })
            .map_err(|err| format!("{err:#}"));
        let _ = tx.send(result);
    });

    gtk4::glib::MainContext::default().spawn_local(async move {
        let error = match rx.await {
            Ok(Ok(())) => None,
            Ok(Err(err)) => Some(err),
            Err(err) => Some(format!("{err}")),
        };
        if pending.borrow().is_none() {
            if let Some(err) = error {
                pane.show_status_banner(&format!("Could not save interface zoom: {err}"));
            }
        }
        saving.set(false);
        persist_pending_zoom(pending, saving, config, pane);
    });
}

#[derive(Clone)]
struct OverlayGuard {
    portal_pane: Rc<WebPortalPane>,
    preview_pane: Rc<PreviewPane>,
    depth: Rc<Cell<usize>>,
}

impl OverlayGuard {
    fn new(portal_pane: Rc<WebPortalPane>, preview_pane: Rc<PreviewPane>) -> Self {
        Self {
            portal_pane,
            preview_pane,
            depth: Rc::new(Cell::new(0)),
        }
    }

    fn push(&self) {
        let prev = self.depth.get();
        self.depth.set(prev + 1);
        if prev == 0 {
            self.portal_pane.set_native_overlays_visible(false);
            self.preview_pane.set_native_overlays_visible(false);
        }
    }

    fn pop(&self) {
        let cur = self.depth.get();
        if cur > 0 {
            self.depth.set(cur - 1);
            if cur == 1 {
                self.portal_pane.set_native_overlays_visible(true);
                self.preview_pane.set_native_overlays_visible(true);
            }
        }
    }

    fn attach_window(&self, win: &(impl IsA<gtk4::Window> + gtk4::prelude::WidgetExt)) {
        self.push();
        let released = Rc::new(Cell::new(false));
        let guard = self.clone();
        win.connect_destroy(move |_| {
            if !released.replace(true) {
                guard.pop();
            }
        });
    }

    fn attach_popover(&self, popover: &gtk4::Popover) {
        let active = Rc::new(Cell::new(false));
        let guard_v = self.clone();
        let active_v = active.clone();
        popover.connect_visible_notify(move |p| {
            let vis = p.is_visible();
            if vis && !active_v.replace(true) {
                guard_v.push();
            } else if !vis && active_v.replace(false) {
                guard_v.pop();
            }
        });
        let guard_c = self.clone();
        let active_c = active;
        popover.connect_closed(move |_| {
            if active_c.replace(false) {
                guard_c.pop();
            }
        });
    }
}

pub fn build_main_window(app: &adw::Application) -> adw::ApplicationWindow {
    build_main_window_inner(app, true, None)
}

pub fn build_main_window_with_preview(
    app: &adw::Application,
    initial_preview: Option<&str>,
) -> adw::ApplicationWindow {
    build_main_window_inner(app, true, initial_preview)
}

fn build_main_window_inner(
    app: &adw::Application,
    enable_ipc: bool,
    initial_preview: Option<&str>,
) -> adw::ApplicationWindow {
    let mut loaded_config = AppConfig::load_or_recover();
    loaded_config.gui_zoom_percent =
        super::normalize_gui_zoom_percent(loaded_config.gui_zoom_percent);
    let config = Rc::new(RefCell::new(loaded_config));
    super::set_gui_zoom_percent(config.borrow().gui_zoom_percent);
    super::apply_theme_mode(&config.borrow().theme_mode);
    let runtime = Rc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime"),
    );

    gtk4::Window::set_default_icon_name(crate::APP_ID);
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title(APP_NAME)
        .default_width(980)
        .default_height(640)
        .hide_on_close(true)
        .build();
    window.add_css_class("hyprpilot-window");

    let native_pane = NativeChatPane::new_with_sync(config.clone(), runtime.clone(), enable_ipc);
    let portal_pane = Rc::new(WebPortalPane::new(config.clone()));
    let preview_pane = Rc::new(PreviewPane::new(Some(window.clone().upcast())));
    preview_pane.root.set_visible(false);
    let overlay_guard = OverlayGuard::new(portal_pane.clone(), preview_pane.clone());

    // The preview engine lives inside the chat area: artifacts render inline in messages, and
    // the full viewer (Expand / opened files) slides in as a sheet over the conversation
    // instead of a side panel.
    preview_pane.root.add_css_class("hypr-preview-sheet");
    let preview_revealer = gtk4::Revealer::new();
    preview_revealer.set_transition_type(gtk4::RevealerTransitionType::Crossfade);
    preview_revealer.set_transition_duration(160);
    // Opaque backdrop so live web previews in the thread never show through around the sheet.
    let preview_backdrop = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    preview_backdrop.add_css_class("hypr-preview-backdrop");
    preview_backdrop.append(&preview_pane.root);
    preview_revealer.set_child(Some(&preview_backdrop));
    preview_revealer.set_reveal_child(false);
    preview_revealer.set_can_target(false);
    let chat_area = gtk4::Overlay::new();
    chat_area.set_child(Some(&native_pane.root));
    chat_area.add_overlay(&preview_revealer);

    let view_stack = adw::ViewStack::new();
    let native_page = view_stack.add_titled(&chat_area, Some("native"), "Chat");
    native_page.set_icon_name(Some("hp-chat-symbolic"));
    let portal_page = view_stack.add_titled(&portal_pane.root, Some("portal"), "Web Portals");
    portal_page.set_icon_name(Some("hp-globe-symbolic"));

    // Claude-style OverlaySplitView: collapsible sidebar on left, view_stack on right
    let split = adw::OverlaySplitView::new();
    split.set_min_sidebar_width(235.0);
    split.set_max_sidebar_width(290.0);
    split.set_sidebar_width_fraction(0.27);
    split.set_show_sidebar(true);

    // Sidebar footer: single compact horizontal row — Settings on left + compact version/update pill on right
    let sidebar_box = native_pane.sidebar.clone();
    let footer_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    footer_box.add_css_class("claude-sidebar-footer");

    let sidebar_settings_btn = gtk4::Button::new();
    sidebar_settings_btn.set_hexpand(true);
    let s_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    s_row.append(&gtk4::Image::from_icon_name("hp-settings-symbolic"));
    let s_lbl = gtk4::Label::new(Some("Settings"));
    s_lbl.set_hexpand(true);
    s_lbl.set_xalign(0.0);
    let s_key = gtk4::Label::new(Some("Ctrl ,"));
    s_key.add_css_class("hypr-keycap");
    s_row.append(&s_lbl);
    s_row.append(&s_key);
    sidebar_settings_btn.set_child(Some(&s_row));
    sidebar_settings_btn.set_tooltip_text(Some("Open Settings (Ctrl+,)"));
    sidebar_settings_btn.add_css_class("flat");
    sidebar_settings_btn.add_css_class("claude-nav-pill");

    let sidebar_update_btn = gtk4::Button::new();
    let sidebar_update_badge = gtk4::Label::new(Some(&format!("v{}", crate::APP_VERSION)));
    sidebar_update_badge.add_css_class("hypr-version-pill");
    sidebar_update_btn.set_child(Some(&sidebar_update_badge));
    sidebar_update_btn.set_valign(gtk4::Align::Center);
    sidebar_update_btn.set_tooltip_text(Some(&format!(
        "HyprPilot v{} — click to check for updates",
        crate::APP_VERSION
    )));
    sidebar_update_btn.add_css_class("flat");
    sidebar_update_btn.add_css_class("hypr-version-btn");

    footer_box.append(&sidebar_settings_btn);
    footer_box.append(&sidebar_update_btn);
    sidebar_box.append(&footer_box);

    split.set_sidebar(Some(&sidebar_box));

    // Cohesive top headerbar
    let sidebar_btn = gtk4::ToggleButton::new();
    sidebar_btn.set_icon_name("hp-sidebar-symbolic");
    sidebar_btn.set_tooltip_text(Some("Sidebar toggle (Ctrl+B)"));
    sidebar_btn.add_css_class("flat");
    sidebar_btn.add_css_class("hypr-header-action");
    sidebar_btn.add_css_class("hypr-sidebar-toggle");
    sidebar_btn.set_active(true);

    // Compact brand logo in the headerbar when the sidebar (which carries its own brand row) is closed.
    let header_brand = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    header_brand.add_css_class("hypr-header-brand");
    header_brand.set_valign(gtk4::Align::Center);
    header_brand.set_tooltip_text(Some("HyprPilot"));
    let hb_spark = gtk4::Label::new(Some("✦"));
    hb_spark.add_css_class("claude-brand-spark");
    let hb_name = gtk4::Label::new(Some("HyprPilot"));
    hb_name.add_css_class("claude-brand");
    let hb_sep = gtk4::Label::new(Some("·"));
    hb_sep.add_css_class("hypr-header-brand-sep");
    hb_sep.set_visible(false);
    header_brand.append(&hb_spark);
    header_brand.append(&hb_name);
    header_brand.append(&hb_sep);
    header_brand.set_visible(false);

    let chat_title_lbl = gtk4::Label::new(Some(""));
    chat_title_lbl.add_css_class("claude-header-title");
    chat_title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    chat_title_lbl.set_max_width_chars(24);
    chat_title_lbl.set_visible(false);

    let switcher = adw::ViewSwitcher::new();
    switcher.set_stack(Some(&view_stack));
    switcher.set_policy(adw::ViewSwitcherPolicy::Wide);
    switcher.add_css_class("hypr-switcher-track");
    switcher.set_tooltip_text(Some("Switch between Chat (Ctrl+1) and Web Portals (Ctrl+2)"));

    let preview_toggle_btn = gtk4::ToggleButton::new();
    preview_toggle_btn.set_icon_name("hp-file-symbolic");
    preview_toggle_btn.set_tooltip_text(Some("Preview a file (Ctrl+E / Ctrl+3)"));
    preview_toggle_btn.add_css_class("flat");
    preview_toggle_btn.add_css_class("hypr-header-action");
    preview_toggle_btn.set_active(false);

    // Secondary window actions live in one overflow menu instead of a row of ambiguous icons.
    let menu_box = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    menu_box.add_css_class("hypr-menu");
    let menu_popover = gtk4::Popover::new();
    menu_popover.set_child(Some(&menu_box));
    menu_popover.set_has_arrow(false);
    overlay_guard.attach_popover(&menu_popover);
    let menu_row = |icon: &str, label: &str, accel: &str| -> gtk4::Button {
        let btn = gtk4::Button::new();
        btn.add_css_class("flat");
        btn.add_css_class("hypr-menu-row");
        let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
        row.append(&gtk4::Image::from_icon_name(icon));
        let lbl = gtk4::Label::new(Some(label));
        lbl.set_hexpand(true);
        lbl.set_xalign(0.0);
        row.append(&lbl);
        if !accel.is_empty() {
            let key = gtk4::Label::new(Some(accel));
            key.add_css_class("hypr-keycap");
            row.append(&key);
        }
        btn.set_child(Some(&row));
        let pop = menu_popover.clone();
        btn.connect_clicked(move |_| pop.popdown());
        menu_box.append(&btn);
        btn
    };
    let settings_btn = menu_row("hp-settings-symbolic", "Settings", "Ctrl ,");
    settings_btn.set_tooltip_text(Some("Open Settings (Ctrl+,)"));
    let shortcuts_btn = menu_row("hp-code-symbolic", "Keyboard Shortcuts", "F1");
    shortcuts_btn.set_tooltip_text(Some("View all keyboard shortcuts (F1)"));
    menu_box.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));
    let zoom_in_btn = menu_row("hp-plus-symbolic", "Zoom in", "Ctrl + +");
    let zoom_out_btn = menu_row("hp-minus-symbolic", "Zoom out", "Ctrl + -");
    let zoom_reset_btn = menu_row("hp-refresh-symbolic", "Reset zoom", "Ctrl + 0");
    zoom_in_btn.set_tooltip_text(Some(
        "Increase interface size (Ctrl/Cmd + + or Ctrl/Cmd + scroll up)",
    ));
    zoom_out_btn.set_tooltip_text(Some(
        "Decrease interface size (Ctrl/Cmd + - or Ctrl/Cmd + scroll down)",
    ));
    zoom_reset_btn.set_tooltip_text(Some("Reset interface size to 100%"));
    let guide_btn = menu_row("hp-sparkle-symbolic", "Setup & API Key Guide", "");
    guide_btn.set_tooltip_text(Some("Step-by-step guide to getting and adding AI API keys"));
    menu_box.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));
    let export_chat_btn = menu_row("hp-external-link-symbolic", "Export Chat (.md/.html/.json)", "");
    export_chat_btn.set_tooltip_text(Some("Save the active conversation as Markdown, HTML, or JSON"));
    let import_chat_btn = menu_row("hp-plus-symbolic", "Import Chat (JSON)", "");
    import_chat_btn.set_tooltip_text(Some("Import a previously exported HyprPilot JSON chat"));
    menu_box.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));
    let check_update_btn = menu_row("hp-refresh-symbolic", "Check for Updates", "");
    check_update_btn.set_tooltip_text(Some("Check GitHub Releases for a newer version of HyprPilot"));
    let report_bug_btn = menu_row("hp-warning-symbolic", "Report a Bug", "");
    report_bug_btn.set_tooltip_text(Some("Send a bug report with sanitized diagnostics to GitHub"));
    let fs_btn = menu_row("hp-expand-symbolic", "Fullscreen", "F11");
    fs_btn.set_tooltip_text(Some("Toggle Fullscreen (F11)"));
    menu_box.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));
    let hide_btn = menu_row("hp-hide-symbolic", "Hide to background", "Esc");
    hide_btn.set_tooltip_text(Some("Hide window to background (Esc)"));
    let quit_btn = menu_row("hp-power-symbolic", "Quit HyprPilot", "Ctrl Q");
    quit_btn.set_tooltip_text(Some("Quit HyprPilot completely (Ctrl+Q)"));
    quit_btn.add_css_class("hypr-menu-row-danger");

    let menu_btn = gtk4::MenuButton::new();
    menu_btn.set_icon_name("hp-menu-symbolic");
    menu_btn.set_tooltip_text(Some("More options"));
    menu_btn.add_css_class("flat");
    menu_btn.add_css_class("hypr-header-action");
    menu_btn.set_popover(Some(&menu_popover));

    let bg_activity_btn = gtk4::Button::new();
    bg_activity_btn.add_css_class("flat");
    bg_activity_btn.add_css_class("claude-bg-activity-pill");
    bg_activity_btn.set_tooltip_text(Some("Another chat is generating — click to open sidebar"));
    let bg_activity_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 5);
    let bg_activity_spinner = gtk4::Spinner::new();
    bg_activity_spinner.set_size_request(12, 12);
    bg_activity_spinner.start();
    let bg_activity_lbl = gtk4::Label::new(Some("1 live"));
    bg_activity_box.append(&bg_activity_spinner);
    bg_activity_box.append(&bg_activity_lbl);
    bg_activity_btn.set_child(Some(&bg_activity_box));
    bg_activity_btn.set_visible(false);

    let left_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    left_box.append(&sidebar_btn);
    left_box.append(&header_brand);
    left_box.append(&bg_activity_btn);
    left_box.append(&chat_title_lbl);

    let header_update_btn = gtk4::Button::new();
    header_update_btn.add_css_class("flat");
    header_update_btn.add_css_class("hypr-header-update-pill");
    header_update_btn.set_visible(false);
    header_update_btn.set_tooltip_text(Some("Click to download and install the latest HyprPilot update"));

    let header = adw::HeaderBar::new();
    header.add_css_class("claude-header");
    header.pack_start(&left_box);
    header.set_title_widget(Some(&switcher));
    header.pack_end(&menu_btn);
    header.pack_end(&preview_toggle_btn);
    header.pack_end(&header_update_btn);

    // In-app Update Notification Banner (revealed when a newer GitHub release is found)
    let update_revealer = gtk4::Revealer::new();
    update_revealer.set_transition_type(gtk4::RevealerTransitionType::SlideDown);
    update_revealer.set_reveal_child(false);

    let update_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    update_bar.add_css_class("hypr-update-banner");
    update_bar.set_valign(gtk4::Align::Center);

    let update_icon = gtk4::Image::from_icon_name("hp-sparkle-symbolic");
    let update_lbl = gtk4::Label::new(None);
    update_lbl.add_css_class("hypr-update-banner-text");
    update_lbl.set_hexpand(true);
    update_lbl.set_xalign(0.0);
    update_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);

    let update_notes_btn = gtk4::Button::with_label("What's New");
    update_notes_btn.add_css_class("flat");
    update_notes_btn.add_css_class("hypr-secondary-btn");
    update_notes_btn.set_visible(false);

    let update_action_btn = gtk4::Button::with_label("Update Now");
    update_action_btn.add_css_class("flat");
    update_action_btn.add_css_class("hypr-update-action-btn");
    update_action_btn.set_visible(false);

    let update_dismiss_btn = gtk4::Button::from_icon_name("hp-close-symbolic");
    update_dismiss_btn.add_css_class("flat");
    update_dismiss_btn.add_css_class("hypr-header-action");
    update_dismiss_btn.set_tooltip_text(Some("Dismiss update notification"));

    update_bar.append(&update_icon);
    update_bar.append(&update_lbl);
    update_bar.append(&update_notes_btn);
    update_bar.append(&update_action_btn);
    update_bar.append(&update_dismiss_btn);
    update_revealer.set_child(Some(&update_bar));

    let pending_update: Rc<RefCell<Option<crate::updater::UpdateInfo>>> = Rc::new(RefCell::new(None));
    let installed_binary_path: Rc<RefCell<Option<std::path::PathBuf>>> = Rc::new(RefCell::new(None));

    {
        let rev = update_revealer.clone();
        update_dismiss_btn.connect_clicked(move |_| rev.set_reveal_child(false));
    }

    {
        let pending = pending_update.clone();
        let win = window.clone();
        update_notes_btn.connect_clicked(move |_| {
            if let Some(info) = pending.borrow().as_ref() {
                gtk4::UriLauncher::new(&info.release_url).launch(
                    Some(&win),
                    gtk4::gio::Cancellable::NONE,
                    |_| {},
                );
            }
        });
    }

    let start_update_install: Rc<dyn Fn()> = Rc::new({
        let pending = pending_update.clone();
        let installed_bin = installed_binary_path.clone();
        let bar = update_bar.clone();
        let icon = update_icon.clone();
        let rev = update_revealer.clone();
        let lbl = update_lbl.clone();
        let act_btn = update_action_btn.clone();
        let notes_btn = update_notes_btn.clone();
        let sb_btn = sidebar_update_btn.clone();
        let sb_badge = sidebar_update_badge.clone();
        let hdr_btn = header_update_btn.clone();
        let app_ref = app.clone();
        let win_ref = window.clone();
        let np_upd = native_pane.clone();
        let og_upd = overlay_guard.clone();
        move || {
            // If already installed, stop old daemon cleanly and remove IPC socket BEFORE relaunching
            // so the new binary spawns the new daemon and does not exit on the dying GUI socket.
            if let Some(bin_path) = installed_bin.borrow().clone() {
                let do_restart = {
                    let app_c = app_ref.clone();
                    move || {
                        crate::daemon::stop_running_daemon_for_upgrade();
                        let _ = std::fs::remove_file(crate::storage::config::socket_path());
                        let _ = std::process::Command::new(&bin_path)
                            .stdin(std::process::Stdio::null())
                            .stdout(std::process::Stdio::null())
                            .stderr(std::process::Stdio::null())
                            .spawn();
                        quit_app(&app_c);
                    }
                };
                if np_upd.has_active_streams() {
                    let alert = adw::AlertDialog::builder()
                        .heading("Response still streaming")
                        .body("A chat response is currently streaming. Restart HyprPilot now anyway?")
                        .build();
                    alert.add_response("cancel", "Cancel");
                    alert.add_response("restart", "Restart Now");
                    alert.set_response_appearance("restart", adw::ResponseAppearance::Destructive);
                    alert.set_default_response(Some("cancel"));
                    alert.set_close_response("cancel");
                    og_upd.push();
                    let og_rel = og_upd.clone();
                    alert.connect_response(None, move |_, resp| {
                        og_rel.pop();
                        if resp == "restart" {
                            do_restart();
                        }
                    });
                    alert.present(Some(&win_ref));
                } else {
                    do_restart();
                }
                return;
            }
            let Some(info) = pending.borrow().clone() else {
                return;
            };
            rev.set_reveal_child(true);
            act_btn.set_sensitive(false);
            act_btn.set_label("Updating...");
            sb_btn.set_sensitive(false);
            sb_badge.set_text("Updating…");
            hdr_btn.set_sensitive(false);
            hdr_btn.set_label("Updating…");
            hdr_btn.set_visible(true);
            lbl.set_text(&format!("Downloading HyprPilot {}...", info.tag_name));

            let (tx, mut rx) =
                tokio::sync::mpsc::unbounded_channel::<Result<String, Result<crate::updater::InstallOutcome, String>>>();
            std::thread::spawn(move || {
                let tx_prog = tx.clone();
                let res = crate::updater::download_and_install_blocking(&info, move |msg| {
                    let _ = tx_prog.send(Ok(msg.to_string()));
                })
                .map_err(|e| format!("{e:#}"));
                let _ = tx.send(Err(res));
            });

            let bar_ui = bar.clone();
            let icon_ui = icon.clone();
            let lbl_ui = lbl.clone();
            let act_ui = act_btn.clone();
            let notes_ui = notes_btn.clone();
            let sb_btn_ui = sb_btn.clone();
            let sb_badge_ui = sb_badge.clone();
            let hdr_btn_ui = hdr_btn.clone();
            let installed_ui = installed_bin.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                while let Some(msg) = rx.recv().await {
                    match msg {
                        Ok(progress) => {
                            lbl_ui.set_text(&progress);
                        }
                        Err(Ok(outcome)) => {
                            *installed_ui.borrow_mut() = Some(
                                outcome
                                    .install_dir
                                    .join(crate::platform::fs::binary_filename("hyprpilot")),
                            );
                            bar_ui.remove_css_class("hypr-update-banner-error");
                            bar_ui.add_css_class("hypr-update-banner-ready");
                            icon_ui.set_icon_name(Some("hp-check-symbolic"));
                            lbl_ui.set_text(&format!(
                                "Updated to v{} — click Restart Now to launch the new version",
                                outcome.installed_version
                            ));
                            notes_ui.set_visible(false);
                            act_ui.set_label("Restart Now");
                            act_ui.set_sensitive(true);
                            sb_badge_ui.remove_css_class("hypr-update-pill");
                            sb_badge_ui.add_css_class("hypr-update-ready-pill");
                            sb_badge_ui.set_text("Restart");
                            sb_btn_ui.set_sensitive(true);
                            sb_btn_ui.set_tooltip_text(Some(&format!(
                                "Installed v{} — click to restart HyprPilot",
                                outcome.installed_version
                            )));
                            hdr_btn_ui.remove_css_class("hypr-header-update-pill");
                            hdr_btn_ui.add_css_class("hypr-header-update-ready");
                            hdr_btn_ui.set_label(&format!("Restart v{}", outcome.installed_version));
                            hdr_btn_ui.set_sensitive(true);
                            hdr_btn_ui.set_visible(true);
                            break;
                        }
                        Err(Err(err)) => {
                            bar_ui.remove_css_class("hypr-update-banner-ready");
                            bar_ui.add_css_class("hypr-update-banner-error");
                            icon_ui.set_icon_name(Some("hp-warning-symbolic"));
                            lbl_ui.set_text(&format!("Update failed: {err}"));
                            act_ui.set_label("Retry Update");
                            act_ui.set_sensitive(true);
                            sb_badge_ui.set_text("Retry");
                            sb_btn_ui.set_sensitive(true);
                            hdr_btn_ui.set_label("Retry Update");
                            hdr_btn_ui.set_sensitive(true);
                            break;
                        }
                    }
                }
            });
        }
    });

    {
        let pending = pending_update.clone();
        let win = window.clone();
        let install_from_notes = start_update_install.clone();
        let og = overlay_guard.clone();
        update_notes_btn.connect_clicked(move |_| {
            if let Some(info) = pending.borrow().as_ref() {
                let dlg = show_whats_new_dialog(&win, info, install_from_notes.clone());
                og.attach_window(&dlg);
            }
        });
    }

    let trigger_update_check: Rc<dyn Fn(bool)> = Rc::new({
        let rev = update_revealer.clone();
        let bar = update_bar.clone();
        let icon = update_icon.clone();
        let lbl = update_lbl.clone();
        let act_btn = update_action_btn.clone();
        let notes_btn = update_notes_btn.clone();
        let sb_btn = sidebar_update_btn.clone();
        let sb_badge = sidebar_update_badge.clone();
        let hdr_btn = header_update_btn.clone();
        let pending = pending_update.clone();
        let installed_bin = installed_binary_path.clone();
        move |manual: bool| {
            if installed_bin.borrow().is_some() {
                rev.set_reveal_child(true);
                return;
            }
            bar.remove_css_class("hypr-update-banner-ready");
            bar.remove_css_class("hypr-update-banner-error");
            icon.set_icon_name(Some("hp-sparkle-symbolic"));
            if manual {
                lbl.set_text("Checking GitHub Releases for updates...");
                act_btn.set_visible(false);
                notes_btn.set_visible(false);
                rev.set_reveal_child(true);
                sb_badge.set_text("…");
            }
            let (tx, rx) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let _ = tx.send(crate::updater::check_for_update_blocking().map_err(|e| format!("{e:#}")));
            });
            let rev_ui = rev.clone();
            let bar_ui = bar.clone();
            let icon_ui = icon.clone();
            let lbl_ui = lbl.clone();
            let act_ui = act_btn.clone();
            let notes_ui = notes_btn.clone();
            let sb_btn_ui = sb_btn.clone();
            let sb_badge_ui = sb_badge.clone();
            let hdr_btn_ui = hdr_btn.clone();
            let pending_ui = pending.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                let Ok(res) = rx.await else {
                    return;
                };
                match res {
                    Ok(crate::updater::UpdateCheckResult::UpdateAvailable(info)) => {
                        let tag = info.tag_name.clone();
                        let cur = info.current_version.clone();
                        let skipped_cnt = info.skipped_releases.len();
                        bar_ui.remove_css_class("hypr-update-banner-ready");
                        bar_ui.remove_css_class("hypr-update-banner-error");
                        icon_ui.set_icon_name(Some("hp-sparkle-symbolic"));
                        let summary_msg = if skipped_cnt > 1 {
                            format!("HyprPilot {tag} available — v{cur} → {tag} ({skipped_cnt} releases)")
                        } else {
                            format!("HyprPilot {tag} is available (current: v{cur})")
                        };
                        lbl_ui.set_text(&summary_msg);
                        *pending_ui.borrow_mut() = Some(info);
                        act_ui.set_label("Update Now");
                        act_ui.set_sensitive(true);
                        act_ui.set_visible(true);
                        notes_ui.set_visible(true);
                        rev_ui.set_reveal_child(true);

                        sb_badge_ui.add_css_class("hypr-update-pill");
                        sb_badge_ui.set_text(&format!("→ {tag}"));
                        sb_btn_ui.set_tooltip_text(Some(&format!(
                            "Update available: v{cur} → {tag} — click to see What's New & install"
                        )));
                        hdr_btn_ui.set_label(&format!("↑ {tag}"));
                        hdr_btn_ui.set_tooltip_text(Some(&format!(
                            "HyprPilot {tag} is available (current: v{cur}) — click to see What's New & install"
                        )));
                        hdr_btn_ui.set_visible(true);
                    }
                    Ok(crate::updater::UpdateCheckResult::UpToDate {
                        current_version, ..
                    }) => {
                        sb_badge_ui.remove_css_class("hypr-update-pill");
                        sb_badge_ui.set_text(&format!("v{current_version}"));
                        sb_btn_ui.set_tooltip_text(Some(&format!(
                            "HyprPilot v{current_version} is up to date — click to check again"
                        )));
                        hdr_btn_ui.set_visible(false);
                        if manual {
                            bar_ui.add_css_class("hypr-update-banner-ready");
                            icon_ui.set_icon_name(Some("hp-check-symbolic"));
                            lbl_ui.set_text(&format!(
                                "HyprPilot v{current_version} is up to date."
                            ));
                            act_ui.set_visible(false);
                            notes_ui.set_visible(false);
                            rev_ui.set_reveal_child(true);
                        }
                    }
                    Err(e) => {
                        sb_badge_ui.set_text(&format!("v{}", crate::APP_VERSION));
                        if manual {
                            bar_ui.add_css_class("hypr-update-banner-error");
                            icon_ui.set_icon_name(Some("hp-warning-symbolic"));
                            lbl_ui.set_text(&format!("Update check failed: {e}"));
                            act_ui.set_label("Retry");
                            act_ui.set_sensitive(true);
                            act_ui.set_visible(true);
                            notes_ui.set_visible(false);
                            rev_ui.set_reveal_child(true);
                        }
                    }
                }
            });
        }
    });

    {
        let install = start_update_install.clone();
        let check = trigger_update_check.clone();
        let pending_act = pending_update.clone();
        let installed_act = installed_binary_path.clone();
        update_action_btn.connect_clicked(move |_| {
            if installed_act.borrow().is_some() || pending_act.borrow().is_some() {
                install();
            } else {
                check(true);
            }
        });
    }

    {
        let check = trigger_update_check.clone();
        check_update_btn.connect_clicked(move |_| check(true));
    }
    {
        let np = native_pane.clone();
        let win = window.clone();
        export_chat_btn.connect_clicked(move |_| {
            let Some(cid) = np.active_conversation_id() else {
                np.show_status_banner("Open a saved conversation first to export it.");
                return;
            };
            let default_name =
                crate::export::suggested_export_filename(&np.active_conversation_title(), "md");
            let filters = gtk4::gio::ListStore::new::<gtk4::FileFilter>();
            let md_filter = gtk4::FileFilter::new();
            md_filter.set_name(Some("Markdown (*.md)"));
            md_filter.add_pattern("*.md");
            let html_filter = gtk4::FileFilter::new();
            html_filter.set_name(Some("HTML Document (*.html)"));
            html_filter.add_pattern("*.html");
            let json_filter = gtk4::FileFilter::new();
            json_filter.set_name(Some("HyprPilot JSON (*.json)"));
            json_filter.add_pattern("*.json");
            filters.append(&md_filter);
            filters.append(&html_filter);
            filters.append(&json_filter);

            let dlg = gtk4::FileDialog::builder()
                .title("Export Conversation (.md, .html, or .json)")
                .initial_name(&default_name)
                .filters(&filters)
                .default_filter(&md_filter)
                .modal(true)
                .build();
            let np_cb = np.clone();
            dlg.save(Some(&win), gtk4::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        match crate::storage::db::HistoryDb::open_default().and_then(|db| {
                            crate::export::export_conversation_to_path(&db, cid, &path)
                        }) {
                            Ok(n) => np_cb.show_status_banner(&format!(
                                "Exported {n} messages to {}",
                                path.display()
                            )),
                            Err(e) => np_cb.show_status_banner(&format!("Export failed: {e}")),
                        }
                    }
                }
            });
        });
    }
    {
        let np = native_pane.clone();
        let win = window.clone();
        import_chat_btn.connect_clicked(move |_| {
            let filters = gtk4::gio::ListStore::new::<gtk4::FileFilter>();
            let json_filter = gtk4::FileFilter::new();
            json_filter.set_name(Some("HyprPilot JSON (*.json)"));
            json_filter.add_pattern("*.json");
            filters.append(&json_filter);

            let dlg = gtk4::FileDialog::builder()
                .title("Import Conversation (JSON)")
                .filters(&filters)
                .default_filter(&json_filter)
                .modal(true)
                .build();
            let np_cb = np.clone();
            dlg.open(Some(&win), gtk4::gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        match crate::storage::db::HistoryDb::open_default().and_then(|db| {
                            crate::export::import_conversation_from_json(&db, &path)
                        }) {
                            Ok((cid, title, n)) => {
                                np_cb.select_conversation_by_id(cid);
                                np_cb.show_status_banner(&format!(
                                    "Imported '{title}' ({n} messages)"
                                ));
                            }
                            Err(e) => np_cb.show_status_banner(&format!("Import failed: {e}")),
                        }
                    }
                }
            });
        });
    }
    {
        let win = window.clone();
        let np = native_pane.clone();
        let og = overlay_guard.clone();
        report_bug_btn.connect_clicked(move |_| {
            let dlg = show_bug_report_dialog(&win, &np.current_status_text());
            og.attach_window(&dlg);
        });
    }
    {
        let pending = pending_update.clone();
        let installed = installed_binary_path.clone();
        let install = start_update_install.clone();
        let check = trigger_update_check.clone();
        let win = window.clone();
        let og = overlay_guard.clone();
        sidebar_update_btn.connect_clicked(move |_| {
            if installed.borrow().is_some() {
                install();
            } else if let Some(info) = pending.borrow().as_ref() {
                let dlg = show_whats_new_dialog(&win, info, install.clone());
                og.attach_window(&dlg);
            } else {
                check(true);
            }
        });
    }
    {
        let pending = pending_update.clone();
        let installed = installed_binary_path.clone();
        let install = start_update_install.clone();
        let check = trigger_update_check.clone();
        let win = window.clone();
        let og = overlay_guard.clone();
        header_update_btn.connect_clicked(move |_| {
            if installed.borrow().is_some() {
                install();
            } else if let Some(info) = pending.borrow().as_ref() {
                let dlg = show_whats_new_dialog(&win, info, install.clone());
                og.attach_window(&dlg);
            } else {
                check(true);
            }
        });
    }

    let main_toolbar = adw::ToolbarView::new();
    main_toolbar.add_top_bar(&header);
    main_toolbar.add_top_bar(&update_revealer);
    main_toolbar.set_content(Some(&view_stack));
    split.set_content(Some(&main_toolbar));
    window.set_content(Some(&split));

    // Narrow windows: overlay the sidebar, icon-only view switcher, shorter chat title.
    {
        let bp = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
            adw::BreakpointConditionLengthType::MaxWidth,
            720.0,
            adw::LengthUnit::Sp,
        ));
        bp.add_setter(&split, "collapsed", Some(&true.to_value()));
        bp.add_setter(&switcher, "policy", Some(&adw::ViewSwitcherPolicy::Narrow.to_value()));
        bp.add_setter(&chat_title_lbl, "max-width-chars", Some(&10i32.to_value()));
        window.add_breakpoint(bp);
    }

    let prev_tab_before_preview = Rc::new(RefCell::new(String::from("native")));
    let set_preview_open: Rc<dyn Fn(bool)> = Rc::new({
        let pp = preview_pane.clone();
        let vs = view_stack.clone();
        let rev = preview_revealer.clone();
        let ptb = preview_toggle_btn.clone();
        let prev_tab = prev_tab_before_preview;
        move |open: bool| {
            if open {
                if !rev.reveals_child() {
                    let cur = vs
                        .visible_child_name()
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| "native".to_string());
                    *prev_tab.borrow_mut() = cur;
                }
                vs.set_visible_child_name("native");
            } else {
                let target = prev_tab.borrow().clone();
                if target == "portal" || target == "native" {
                    vs.set_visible_child_name(&target);
                }
            }
            pp.root.set_visible(open);
            rev.set_reveal_child(open);
            // Let clicks reach the chat underneath while the sheet is hidden.
            rev.set_can_target(open);
            if ptb.is_active() != open {
                ptb.set_active(open);
            }
        }
    });

    {
        let spo = set_preview_open.clone();
        preview_toggle_btn.connect_toggled(move |b| spo(b.is_active()));
    }
    {
        let spo = set_preview_open.clone();
        preview_pane.set_on_close(move || spo(false));
    }

    let apply_header_title: Rc<dyn Fn(&str)> = Rc::new({
        let lbl = chat_title_lbl.clone();
        let sep = hb_sep.clone();
        move |t: &str| {
            let show = !t.trim().is_empty() && t != "New chat";
            lbl.set_text(if show { t } else { "" });
            lbl.set_visible(show);
            sep.set_visible(show);
        }
    });

    if let Some(path_str) = initial_preview {
        preview_pane.open_file(&expand_user_path(path_str));
        set_preview_open(true);
    } else if config.borrow().default_view == "portal" {
        view_stack.set_visible_child_name("portal");
        apply_header_title("Web Portals");
        portal_pane.ensure_active_loaded();
    } else {
        view_stack.set_visible_child_name("native");
    }

    let last_native_title = Rc::new(RefCell::new("New chat".to_string()));

    // Wire Claude-style Artifact "Preview ↗" button inside chat code blocks
    {
        let pp = preview_pane.clone();
        let spo = set_preview_open.clone();
        native_pane.set_on_preview(move |kind, title, code| {
            pp.preview_inline(kind, &title, &code);
            spo(true);
        });
    }

    // Update header title when active chat changes (preserving it across Portal switches)
    {
        let set_title = apply_header_title.clone();
        let lnt = last_native_title.clone();
        let vs = view_stack.clone();
        native_pane.set_on_title_change(move |t| {
            *lnt.borrow_mut() = t.to_string();
            if vs.visible_child_name().as_deref() != Some("portal") {
                set_title(t);
            }
        });
    }

    // Opening a chat from Recents (or New chat) must show it: switch to the Chat view and,
    // when the sidebar is overlaid on a narrow window, close it so the thread is visible.
    {
        let vs = view_stack.clone();
        let sp = split.clone();
        let set_title = apply_header_title.clone();
        let lnt = last_native_title.clone();
        native_pane.set_on_conversation_opened(move || {
            if vs.visible_child_name().as_deref() != Some("native") {
                vs.set_visible_child_name("native");
                set_title(&lnt.borrow());
            }
            if sp.is_collapsed() {
                sp.set_show_sidebar(false);
            }
        });
    }

    {
        let np = native_pane.clone();
        portal_pane.set_on_portal_change(move |portal_id| {
            np.select_active_portal(portal_id);
        });
    }

    // Headerbar activity pill when another chat is generating in the background
    {
        let btn = bg_activity_btn.clone();
        let lbl = bg_activity_lbl.clone();
        let spn = bg_activity_spinner.clone();
        native_pane.set_on_bg_activity(move |count| {
            if count > 0 {
                lbl.set_text(&if count == 1 {
                    "1 live".to_string()
                } else {
                    format!("{count} live")
                });
                spn.start();
                btn.set_visible(true);
            } else {
                spn.stop();
                btn.set_visible(false);
            }
        });
    }
    {
        let sp = split.clone();
        let vs = view_stack.clone();
        bg_activity_btn.connect_clicked(move |_| {
            vs.set_visible_child_name("native");
            sp.set_show_sidebar(true);
        });
    }

    // Sync sidebar toggle button & collapsed header logo <-> OverlaySplitView
    {
        let sp = split.clone();
        sidebar_btn.connect_toggled(move |b| sp.set_show_sidebar(b.is_active()));
    }
    {
        let sb = sidebar_btn.clone();
        let hb = header_brand.clone();
        let np = native_pane.clone();
        split.connect_show_sidebar_notify(move |sp| {
            let shown = sp.shows_sidebar();
            if sb.is_active() != shown {
                sb.set_active(shown);
            }
            hb.set_visible(!shown);
            np.set_sidebar_open(shown);
        });
    }
    native_pane.set_sidebar_open(split.shows_sidebar());
    // Automatically open the chat history sidebar whenever the window enters fullscreen mode.
    {
        let sp = split.clone();
        window.connect_fullscreened_notify(move |w| {
            if w.is_fullscreen() {
                sp.set_show_sidebar(true);
            }
        });
    }

    // Lazy-load WebKit only when switching to Web Portals & restore active chat title when returning
    {
        let pp = portal_pane.clone();
        let np = native_pane.clone();
        let set_title = apply_header_title.clone();
        let lnt = last_native_title.clone();
        view_stack.connect_visible_child_name_notify(move |vs| {
            let name = vs.visible_child_name();
            let active = name.as_deref().unwrap_or("native");
            match active {
                "portal" => {
                    set_title("Web Portals");
                    pp.ensure_active_loaded();
                }
                _ => {
                    set_title(&lnt.borrow());
                    np.focus_input();
                }
            }
        });
    }

    if enable_ipc {
        start_ipc_server(
            window.clone(),
            app.clone(),
            preview_pane.clone(),
            set_preview_open.clone(),
        );
        // Silent background update check shortly after launch (never blocks startup or --self-test).
        let check = trigger_update_check.clone();
        gtk4::glib::timeout_add_local_once(std::time::Duration::from_millis(1800), move || {
            check(false);
        });
        // Silent background check for status updates on user's previously reported GitHub bugs.
        let rev_bug = update_revealer.clone();
        let lbl_bug = update_lbl.clone();
        let act_bug = update_action_btn.clone();
        let notes_bug = update_notes_btn.clone();
        let pending_bug = pending_update.clone();
        gtk4::glib::timeout_add_local_once(std::time::Duration::from_millis(2800), move || {
            let (tx, rx) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let _ = tx.send(crate::bug_report::poll_reported_bug_updates_blocking());
            });
            gtk4::glib::MainContext::default().spawn_local(async move {
                let Ok(Ok(updates)) = rx.await else {
                    return;
                };
                if let Some(first) = updates.first() {
                    if pending_bug.borrow().is_none() {
                        let summary = if updates.len() == 1 {
                            format!(
                                "Bug #{} ('{}') is now marked {}!",
                                first.issue_number,
                                first.title,
                                first.new_status.label()
                            )
                        } else {
                            let list: Vec<String> = updates
                                .iter()
                                .take(4)
                                .map(|u| format!("#{} ({})", u.issue_number, u.new_status.label()))
                                .collect();
                            format!("{} reported bugs updated: {}", updates.len(), list.join(", "))
                        };
                        lbl_bug.set_text(&summary);
                        act_bug.set_visible(false);
                        notes_bug.set_visible(false);
                        rev_bug.set_reveal_child(true);
                    }
                }
            });
        });
    }

    // Clicking window close button hides to background rather than exiting
    {
        let win = window.clone();
        let app_ref = app.clone();
        window.connect_close_request(move |_| {
            hide_to_background(&win, &app_ref);
            gtk4::glib::Propagation::Stop
        });
    }

    // Fullscreen toggle
    {
        let win = window.clone();
        fs_btn.connect_clicked(move |_| toggle_fullscreen(&win));
    }

    // Hide button
    {
        let win = window.clone();
        let app_ref = app.clone();
        hide_btn.connect_clicked(move |_| hide_to_background(&win, &app_ref));
    }

    // Quit button
    {
        let app_ref = app.clone();
        quit_btn.connect_clicked(move |_| quit_app(&app_ref));
    }

    let apply_zoom = {
        let cfg = config.clone();
        let np = native_pane.clone();
        let pending = Rc::new(RefCell::new(None));
        let saving = Rc::new(Cell::new(false));
        Rc::new(move |zoom: u16| {
            let zoom = super::normalize_gui_zoom_percent(zoom);
            let mut current = cfg.borrow_mut();
            let previous = current.gui_zoom_percent;
            if previous == zoom {
                return;
            }
            current.gui_zoom_percent = zoom;
            drop(current);
            super::set_gui_zoom_percent(zoom);
            np.show_status_banner(&format!("Interface zoom: {zoom}%"));
            *pending.borrow_mut() = Some(zoom);
            persist_pending_zoom(pending.clone(), saving.clone(), cfg.clone(), np.clone());
        })
    };
    {
        let apply = apply_zoom.clone();
        let cfg = config.clone();
        zoom_in_btn.connect_clicked(move |_| {
            let current = cfg.borrow().gui_zoom_percent;
            apply(super::step_gui_zoom_percent(current, true));
        });
    }
    {
        let apply = apply_zoom.clone();
        let cfg = config.clone();
        zoom_out_btn.connect_clicked(move |_| {
            let current = cfg.borrow().gui_zoom_percent;
            apply(super::step_gui_zoom_percent(current, false));
        });
    }
    {
        let apply = apply_zoom.clone();
        zoom_reset_btn.connect_clicked(move |_| apply(100));
    }

    // Settings launchers (headerbar + sidebar + onboarding)
    let open_settings_tab: Rc<dyn Fn(Option<&'static str>)> = Rc::new({
        let win = window.clone();
        let cfg = config.clone();
        let np = native_pane.clone();
        let pp = portal_pane.clone();
        let rt = runtime.clone();
        let og = overlay_guard.clone();
        move |tab: Option<&'static str>| {
            let np2 = np.clone();
            let pp2 = pp.clone();
            let dlg = show_settings_dialog(&win, cfg.clone(), rt.clone(), tab, move |_| {
                np2.sync_providers_from_config();
                np2.notify_config_reloaded();
                pp2.rebuild_tabs();
            });
            og.attach_window(&dlg);
        }
    });
    let open_settings: Rc<dyn Fn()> = Rc::new({
        let open_tab = open_settings_tab.clone();
        move || open_tab(None)
    });
    {
        let open = open_settings.clone();
        settings_btn.connect_clicked(move |_| open());
    }
    {
        let open = open_settings.clone();
        sidebar_settings_btn.connect_clicked(move |_| open());
    }
    {
        let open_tab = open_settings_tab.clone();
        native_pane.set_on_open_settings(move || open_tab(Some("providers")));
    }
    {
        let open_tab = open_settings_tab;
        let win = window.clone();
        let og = overlay_guard.clone();
        native_pane.set_on_open_guide(move || {
            let os = open_tab.clone();
            let dlg = show_onboarding_dialog(&win, move || os(Some("providers")));
            og.attach_window(&dlg);
        });
    }
    {
        let open = open_settings.clone();
        let win = window.clone();
        let og = overlay_guard.clone();
        guide_btn.connect_clicked(move |_| {
            let os = open.clone();
            let dlg = show_onboarding_dialog(&win, move || os());
            og.attach_window(&dlg);
        });
    }
    {
        let win = window.clone();
        let og = overlay_guard.clone();
        shortcuts_btn.connect_clicked(move |_| {
            let dlg = show_shortcuts_dialog(&win);
            og.attach_window(&dlg);
        });
    }

    // Keyboard shortcuts (Bubble phase so modal dialogs & popovers handle Esc first)
    let key_ctrl = gtk4::EventControllerKey::new();
    key_ctrl.set_propagation_phase(gtk4::PropagationPhase::Bubble);
    {
        let win = window.clone();
        let app_ref = app.clone();
        let vs = view_stack.clone();
        let np = native_pane.clone();
        let sp = split.clone();
        let cfg = config.clone();
        let open_set = open_settings.clone();
        let pp_key = preview_pane.clone();
        let spo_key = set_preview_open.clone();
        let og_key = overlay_guard;
        let apply_zoom_key = apply_zoom.clone();
        key_ctrl.connect_key_pressed(move |_, key, _, mods| {
            let has_ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK)
                || (cfg!(target_os = "macos") && mods.contains(gdk::ModifierType::META_MASK));
            let has_shift = mods.contains(gdk::ModifierType::SHIFT_MASK);
            let has_alt = mods.contains(gdk::ModifierType::ALT_MASK);

            if has_ctrl {
                match key {
                    gdk::Key::plus | gdk::Key::KP_Add => {
                        let current = cfg.borrow().gui_zoom_percent;
                        apply_zoom_key(super::step_gui_zoom_percent(current, true));
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::equal if has_shift => {
                        let current = cfg.borrow().gui_zoom_percent;
                        apply_zoom_key(super::step_gui_zoom_percent(current, true));
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::minus | gdk::Key::KP_Subtract => {
                        let current = cfg.borrow().gui_zoom_percent;
                        apply_zoom_key(super::step_gui_zoom_percent(current, false));
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::_0 | gdk::Key::KP_0 => {
                        apply_zoom_key(100);
                        return gtk4::glib::Propagation::Stop;
                    }
                    _ => {}
                }
            }

            match key {
                gdk::Key::F1 => {
                    let dlg = show_shortcuts_dialog(&win);
                    og_key.attach_window(&dlg);
                    return gtk4::glib::Propagation::Stop;
                }
                gdk::Key::F2 => {
                    vs.set_visible_child_name("native");
                    np.open_provider_picker();
                    return gtk4::glib::Propagation::Stop;
                }
                gdk::Key::F3 => {
                    vs.set_visible_child_name("native");
                    np.open_model_picker();
                    return gtk4::glib::Propagation::Stop;
                }
                gdk::Key::F4 => {
                    sp.set_show_sidebar(true);
                    vs.set_visible_child_name("native");
                    np.focus_search();
                    return gtk4::glib::Propagation::Stop;
                }
                gdk::Key::F5 => {
                    np.fetch_models_for_active();
                    return gtk4::glib::Propagation::Stop;
                }
                gdk::Key::F11 => {
                    toggle_fullscreen(&win);
                    return gtk4::glib::Propagation::Stop;
                }
                gdk::Key::Escape => {
                    if np.has_pending_agent_prompt() {
                        np.reject_pending_agent_prompt();
                        return gtk4::glib::Propagation::Stop;
                    }
                    if np.is_find_bar_visible() {
                        np.close_find_bar();
                        return gtk4::glib::Propagation::Stop;
                    }
                    if pp_key.root.is_visible() {
                        spo_key(false);
                        return gtk4::glib::Propagation::Stop;
                    }
                    if cfg.borrow().hide_on_escape {
                        hide_to_background(&win, &app_ref);
                        return gtk4::glib::Propagation::Stop;
                    }
                }
                _ => {}
            }

            if has_alt && !has_ctrl {
                match key {
                    gdk::Key::_1 => {
                        vs.set_visible_child_name("native");
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::_2 => {
                        vs.set_visible_child_name("portal");
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::p | gdk::Key::P => {
                        vs.set_visible_child_name("native");
                        np.open_provider_picker();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::m | gdk::Key::M => {
                        vs.set_visible_child_name("native");
                        np.open_model_picker();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::h | gdk::Key::H => {
                        sp.set_show_sidebar(true);
                        vs.set_visible_child_name("native");
                        np.focus_search();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::a | gdk::Key::A => {
                        np.toggle_agent_mode();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::w | gdk::Key::W => {
                        np.toggle_web_search();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::f | gdk::Key::F => {
                        np.toggle_auto_failover();
                        return gtk4::glib::Propagation::Stop;
                    }
                    _ => {}
                }
            }

            if has_ctrl {
                if has_shift {
                    match key {
                        gdk::Key::r | gdk::Key::R => {
                            vs.set_visible_child_name("native");
                            np.regenerate_last_reply();
                            return gtk4::glib::Propagation::Stop;
                        }
                        gdk::Key::e | gdk::Key::E => {
                            vs.set_visible_child_name("native");
                            np.edit_last_prompt();
                            return gtk4::glib::Propagation::Stop;
                        }
                        gdk::Key::question | gdk::Key::slash => {
                            let dlg = show_shortcuts_dialog(&win);
                            og_key.attach_window(&dlg);
                            return gtk4::glib::Propagation::Stop;
                        }
                        _ => {}
                    }
                }
                match key {
                    gdk::Key::_1 => {
                        vs.set_visible_child_name("native");
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::_2 => {
                        vs.set_visible_child_name("portal");
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::_3 | gdk::Key::e | gdk::Key::E => {
                        let next_open = !pp_key.root.is_visible();
                        spo_key(next_open);
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::p | gdk::Key::P => {
                        vs.set_visible_child_name("native");
                        np.open_provider_picker();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::m | gdk::Key::M => {
                        vs.set_visible_child_name("native");
                        np.open_model_picker();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::r | gdk::Key::R => {
                        np.fetch_models_for_active();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::o | gdk::Key::O => {
                        vs.set_visible_child_name("native");
                        spo_key(true);
                        pp_key.prompt_open_file();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::y | gdk::Key::Y => {
                        np.copy_last_reply();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::u | gdk::Key::U => {
                        vs.set_visible_child_name("native");
                        np.clear_input();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::x | gdk::Key::X if np.is_streaming() => {
                        np.stop_streaming();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::b | gdk::Key::B | gdk::Key::backslash => {
                        sp.set_show_sidebar(!sp.shows_sidebar());
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::f | gdk::Key::F => {
                        vs.set_visible_child_name("native");
                        np.open_find_bar();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::t | gdk::Key::T => {
                        vs.set_visible_child_name("native");
                        np.open_latest_holotable(Some(win.upcast_ref()));
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::g | gdk::Key::G | gdk::Key::k | gdk::Key::K => {
                        sp.set_show_sidebar(true);
                        vs.set_visible_child_name("native");
                        np.focus_search();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::n | gdk::Key::N => {
                        vs.set_visible_child_name("native");
                        np.new_chat();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::q | gdk::Key::Q => {
                        quit_app(&app_ref);
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::comma => {
                        open_set();
                        return gtk4::glib::Propagation::Stop;
                    }
                    gdk::Key::question => {
                        let dlg = show_shortcuts_dialog(&win);
                        og_key.attach_window(&dlg);
                        return gtk4::glib::Propagation::Stop;
                    }
                    _ => {}
                }
            }
            gtk4::glib::Propagation::Proceed
        });
    }
    window.add_controller(key_ctrl);

    let zoom_scroll = gtk4::EventControllerScroll::new(gtk4::EventControllerScrollFlags::VERTICAL);
    zoom_scroll.set_propagation_phase(gtk4::PropagationPhase::Capture);
    {
        let cfg = config.clone();
        let apply = apply_zoom.clone();
        zoom_scroll.connect_scroll(move |controller, _, dy| {
            let state = controller.current_event_state();
            let has_zoom_modifier = state.contains(gdk::ModifierType::CONTROL_MASK)
                || (cfg!(target_os = "macos") && state.contains(gdk::ModifierType::META_MASK));
            if !has_zoom_modifier || dy == 0.0 {
                return gtk4::glib::Propagation::Proceed;
            }
            let current = cfg.borrow().gui_zoom_percent;
            apply(super::step_gui_zoom_percent(current, dy < 0.0));
            gtk4::glib::Propagation::Stop
        });
    }
    window.add_controller(zoom_scroll);

    // Focus composer when window becomes active
    {
        let np = native_pane.clone();
        let vs = view_stack.clone();
        window.connect_is_active_notify(move |w| {
            if w.is_active() && vs.visible_child_name().as_deref() == Some("native") {
                np.focus_input();
            }
        });
    }

    native_pane.focus_input();
    window
}

fn hide_to_background(win: &adw::ApplicationWindow, app: &adw::Application) {
    let main_win = win.upcast_ref::<gtk4::Window>();
    for sub in app.windows() {
        if &sub != main_win {
            sub.close();
        }
    }
    std::thread::spawn(|| {
        let _ = snapshot_and_save_geometry();
    });
    if win.is_fullscreen() {
        win.unfullscreen();
    }
    win.set_visible(false);
}

fn quit_app(app: &adw::Application) {
    let _ = fs::remove_file(socket_path());
    app.quit();
}

fn start_ipc_server(
    win: adw::ApplicationWindow,
    app: adw::Application,
    preview_pane: Rc<PreviewPane>,
    set_preview_open: Rc<dyn Fn(bool)>,
) {
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    let sock = socket_path();
    if let Some(parent) = sock.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::remove_file(&sock);

    std::thread::spawn(move || {
        let Ok(listener) = LocalListener::bind(&sock) else {
            return;
        };
        while let Ok(stream) = listener.accept() {
            // One short-lived reader per client with a read timeout and size cap, so a client
            // that connects and never writes cannot block later SHOW/TOGGLE requests.
            let tx = tx.clone();
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                let mut reader = BufReader::new(stream).take(16 * 1024);
                let mut line = String::new();
                if reader.read_line(&mut line).is_ok() {
                    let cmd = line.trim().to_string();
                    if !cmd.is_empty() {
                        let _ = tx.send(cmd);
                    }
                }
            });
        }
    });

    gtk4::glib::MainContext::default().spawn_local(async move {
        while let Some(cmd) = rx.recv().await {
            if let Some(raw_path) = cmd.strip_prefix("PREVIEW:") {
                preview_pane.open_file(&expand_user_path(raw_path));
                set_preview_open(true);
                win.set_visible(true);
                win.present();
                continue;
            }
            match cmd.to_ascii_uppercase().as_str() {
                "TOGGLE" => {
                    if win.is_visible() {
                        hide_to_background(&win, &app);
                    } else {
                        win.set_visible(true);
                        win.present();
                    }
                }
                "SHOW" => {
                    win.set_visible(true);
                    win.present();
                }
                "HIDE" => {
                    hide_to_background(&win, &app);
                }
                "QUIT" => {
                    quit_app(&app);
                    break;
                }
                _ => {}
            }
        }
    });
}

fn toggle_fullscreen(win: &adw::ApplicationWindow) {
    if win.is_fullscreen() {
        win.unfullscreen();
    } else {
        win.fullscreen();
    }
}

fn show_shortcuts_dialog(parent: &adw::ApplicationWindow) -> adw::Window {
    let dialog = adw::Window::builder()
        .title("Keyboard Shortcuts")
        .transient_for(parent)
        .modal(true)
        .default_width(600)
        .default_height(600)
        .build();
    dialog.set_application(parent.application().as_ref());
    dialog.add_css_class("hypr-settings-window");

    let header = adw::HeaderBar::new();
    header.add_css_class("claude-header");

    let page = adw::PreferencesPage::new();
    let add_group = |title: &str, items: &[(&str, &str)]| {
        let group = adw::PreferencesGroup::new();
        group.set_title(title);
        for (action, keys) in items {
            let row = adw::ActionRow::new();
            row.set_use_markup(false);
            row.set_title(action);
            let pill_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
            pill_box.set_valign(gtk4::Align::Center);
            let os_keys = if cfg!(target_os = "macos") {
                keys.replace("Ctrl", "⌘")
            } else {
                keys.to_string()
            };
            for (idx, part) in os_keys.split("  /  ").enumerate() {
                if idx > 0 {
                    let sep = gtk4::Label::new(Some("/"));
                    sep.add_css_class("dim-label");
                    pill_box.append(&sep);
                }
                let chord_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 2);
                chord_box.set_valign(gtk4::Align::Center);
                for (kidx, kpart) in part.trim().split(" + ").enumerate() {
                    if kidx > 0 {
                        let plus = gtk4::Label::new(Some("+"));
                        plus.add_css_class("hypr-keycap-plus");
                        chord_box.append(&plus);
                    }
                    let badge = gtk4::Label::new(Some(kpart.trim()));
                    badge.add_css_class("hypr-keycap-kbd");
                    chord_box.append(&badge);
                }
                pill_box.append(&chord_box);
            }
            row.add_suffix(&pill_box);
            group.add(&row);
        }
        page.add(&group);
    };

    add_group(
        "Conversations &amp; History",
        &[
            ("Start new chat", "Ctrl + N"),
            ("Search chat history", "Ctrl + G  /  Ctrl + K  /  F4  /  Alt + H"),
            ("Find inside current chat", "Ctrl + F"),
            ("Toggle sidebar", "Ctrl + B  /  Ctrl + \\"),
        ],
    );
    add_group(
        "Model, Provider &amp; Modes",
        &[
            ("Switch AI provider", "Ctrl + P  /  F2  /  Alt + P"),
            ("Switch AI model", "Ctrl + M  /  F3  /  Alt + M"),
            ("Refresh available models", "Ctrl + R  /  F5"),
            ("Toggle Live Web Search", "Alt + W"),
            ("Toggle System Agent mode", "Alt + A"),
        ],
    );
    add_group(
        "Composer &amp; Replies",
        &[
            ("Send message / Newline", "Enter  /  Shift + Enter"),
            ("Recall previous / next prompt", "Alt + Up  /  Alt + Down"),
            ("Clear composer input", "Ctrl + U"),
            ("Copy last assistant reply", "Ctrl + Y"),
            ("Stop active generation", "Ctrl + X"),
            ("Regenerate last reply", "Ctrl + Shift + R"),
            ("Edit & branch last prompt", "Ctrl + Shift + E"),
        ],
    );
    add_group(
        "Views, Preview &amp; Window",
        &[
            ("Chat view / Web Portals", "Ctrl + 1 (Alt + 1)  /  Ctrl + 2 (Alt + 2)"),
            ("Toggle preview viewer sheet", "Ctrl + E  /  Ctrl + 3"),
            ("Open Tactical Holotable", "Ctrl + T"),
            ("Open local file in preview", "Ctrl + O"),
            ("Open Settings", "Ctrl + ,"),
            ("Keyboard shortcuts", "F1  /  Ctrl + ?"),
            ("Toggle fullscreen", "F11"),
            ("Close sheet / Hide to background", "Esc"),
            ("Quit HyprPilot", "Ctrl + Q"),
        ],
    );
    add_group(
        "Interface",
        &[
            ("Zoom in", "Ctrl + +  /  Ctrl + scroll up"),
            ("Zoom out", "Ctrl + -  /  Ctrl + scroll down"),
            ("Reset zoom to 100%", "Ctrl + 0"),
        ],
    );

    let tv = adw::ToolbarView::new();
    tv.add_top_bar(&header);
    tv.set_content(Some(&page));
    dialog.set_content(Some(&tv));

    let kc = gtk4::EventControllerKey::new();
    let dlg = dialog.clone();
    kc.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            dlg.close();
            return gtk4::glib::Propagation::Stop;
        }
        gtk4::glib::Propagation::Proceed
    });
    dialog.add_controller(kc);
    dialog.present();
    dialog
}

fn show_onboarding_dialog<F: Fn() + 'static>(
    parent: &adw::ApplicationWindow,
    open_settings: F,
) -> adw::Window {
    let dialog = adw::Window::builder()
        .title("HyprPilot Setup & API Key Guide")
        .transient_for(parent)
        .modal(true)
        .default_width(600)
        .default_height(600)
        .build();
    dialog.set_application(parent.application().as_ref());
    dialog.add_css_class("hypr-settings-window");

    let header = adw::HeaderBar::new();
    header.add_css_class("claude-header");

    let page = adw::PreferencesPage::new();

    let keys_group = adw::PreferencesGroup::new();
    keys_group.set_title("Step 1 — Get a Free or Paid API Key");
    keys_group.set_description(Some(
        "Start free with Google Gemini, Groq, OpenRouter (:free models), or run Ollama locally with no key required.",
    ));
    let sources: &[(&str, &str, &str)] = &[
        ("Google Gemini (Free Tier)", "aistudio.google.com/apikey — Create API key", "https://aistudio.google.com/apikey"),
        ("Groq (Fast + Free Tier)", "console.groq.com/keys — Create API Key", "https://console.groq.com/keys"),
        ("OpenRouter (:free Models)", "openrouter.ai/keys — Create Key", "https://openrouter.ai/keys"),
        ("Ollama (100% Local, No Key)", "ollama.com — Run `ollama serve` locally", "https://ollama.com"),
        ("OpenAI (GPT Models)", "platform.openai.com/api-keys — Create secret key", "https://platform.openai.com/api-keys"),
        ("Anthropic (Claude Models)", "console.anthropic.com — API Keys → Create Key", "https://console.anthropic.com"),
        ("DeepSeek", "platform.deepseek.com — API Keys → Create new key", "https://platform.deepseek.com"),
    ];
    for (name, sub, url) in sources {
        let row = adw::ActionRow::new();
        row.set_use_markup(false);
        row.set_title(name);
        row.set_subtitle(sub);
        let btn = gtk4::Button::from_icon_name("hp-external-link-symbolic");
        btn.add_css_class("flat");
        btn.set_valign(gtk4::Align::Center);
        btn.set_tooltip_text(Some(&format!("Open {url}")));
        let u = (*url).to_string();
        btn.connect_clicked(move |_| crate::ui::open_uri_external(&u));
        row.add_suffix(&btn);
        row.set_activatable_widget(Some(&btn));
        keys_group.add(&row);
    }
    page.add(&keys_group);

    let gui_group = adw::PreferencesGroup::new();
    gui_group.set_title("Step 2 — Add Your Key in GUI Settings");
    gui_group.set_description(Some(
        "Open Settings (Ctrl+,) → Native AI & Tokens → pick your provider → paste your API key → click Test to verify.",
    ));
    let open_row = adw::ActionRow::new();
    open_row.set_use_markup(false);
    open_row.set_title("Configure Providers & API Keys");
    open_row.set_subtitle("Keys are saved locally with private 0600 permissions");
    let open_btn = gtk4::Button::with_label("Open Settings");
    open_btn.add_css_class("suggested-action");
    open_btn.set_valign(gtk4::Align::Center);
    let dlg_close = dialog.clone();
    open_btn.connect_clicked(move |_| {
        dlg_close.close();
        open_settings();
    });
    open_row.add_suffix(&open_btn);
    gui_group.add(&open_row);
    page.add(&gui_group);

    let tui_group = adw::PreferencesGroup::new();
    tui_group.set_title("Step 3 — Using Keys in the TUI (Shared Config)");
    let cfg_path = crate::storage::config::config_path();
    let cfg_row = adw::ActionRow::new();
    cfg_row.set_use_markup(false);
    cfg_row.set_title("Shared Config File (GUI + TUI)");
    cfg_row.set_subtitle(&format!(
        "{} — edit token directly, via GUI Settings, or press Ctrl+K / :keys in TUI",
        cfg_path.display()
    ));
    cfg_row.add_suffix(&crate::ui::markdown_gtk::copy_button(
        &cfg_path.display().to_string(),
        "Copy config path",
        false,
    ));
    tui_group.add(&cfg_row);
    page.add(&tui_group);

    let tv = adw::ToolbarView::new();
    tv.add_top_bar(&header);
    tv.set_content(Some(&page));
    dialog.set_content(Some(&tv));

    let kc = gtk4::EventControllerKey::new();
    let dlg = dialog.clone();
    kc.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            dlg.close();
            return gtk4::glib::Propagation::Stop;
        }
        gtk4::glib::Propagation::Proceed
    });
    dialog.add_controller(kc);
    dialog.present();
    dialog
}

fn show_bug_report_dialog(parent: &adw::ApplicationWindow, recent_status: &str) -> adw::Window {
    let dialog = adw::Window::builder()
        .title("Report a Bug")
        .transient_for(parent)
        .modal(true)
        .default_width(600)
        .default_height(600)
        .build();
    dialog.set_application(parent.application().as_ref());
    dialog.add_css_class("hypr-settings-window");

    let header = adw::HeaderBar::new();
    header.add_css_class("claude-header");

    let page = adw::PreferencesPage::new();
    let diag = crate::bug_report::DiagnosticsSnapshot::capture("gui", recent_status);

    let form_group = adw::PreferencesGroup::new();
    form_group.set_title("Describe the Issue");
    form_group.set_description(Some(
        "Works with or without `gh`: submits via `gh`/token, or opens a pre-filled GitHub form in your browser. Sanitized diagnostics (never API keys or chats) are attached automatically.",
    ));

    let title_row = adw::EntryRow::new();
    title_row.set_title("Short Bug Title");
    form_group.add(&title_row);

    let desc_lbl = gtk4::Label::new(Some("What happened?"));
    desc_lbl.set_halign(gtk4::Align::Start);
    desc_lbl.set_margin_top(10);
    desc_lbl.add_css_class("dim-label");
    let desc_tv = gtk4::TextView::new();
    desc_tv.set_wrap_mode(gtk4::WrapMode::WordChar);
    desc_tv.set_top_margin(8);
    desc_tv.set_bottom_margin(8);
    desc_tv.set_left_margin(10);
    desc_tv.set_right_margin(10);
    let desc_frame = gtk4::ScrolledWindow::new();
    desc_frame.add_css_class("hypr-dialog-textarea");
    desc_frame.set_min_content_height(92);
    desc_frame.set_max_content_height(170);
    desc_frame.set_propagate_natural_height(true);
    desc_frame.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    desc_frame.set_child(Some(&desc_tv));

    let steps_lbl = gtk4::Label::new(Some("Steps to reproduce (optional)"));
    steps_lbl.set_halign(gtk4::Align::Start);
    steps_lbl.set_margin_top(8);
    steps_lbl.add_css_class("dim-label");
    let steps_tv = gtk4::TextView::new();
    steps_tv.set_wrap_mode(gtk4::WrapMode::WordChar);
    steps_tv.set_top_margin(8);
    steps_tv.set_bottom_margin(8);
    steps_tv.set_left_margin(10);
    steps_tv.set_right_margin(10);
    let steps_frame = gtk4::ScrolledWindow::new();
    steps_frame.add_css_class("hypr-dialog-textarea");
    steps_frame.set_min_content_height(70);
    steps_frame.set_max_content_height(140);
    steps_frame.set_propagate_natural_height(true);
    steps_frame.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    steps_frame.set_child(Some(&steps_tv));

    let diag_body_text = diag.format_issue_body("...", "...");
    let diag_exp = adw::ExpanderRow::new();
    diag_exp.set_title("Attached Sanitized Diagnostics");
    diag_exp.set_subtitle(&format!(
        "v{} · {} ({}/{}) · daemon={}",
        diag.app_version, diag.desktop, diag.os, diag.arch, diag.daemon_reachable
    ));
    diag_exp.add_suffix(&crate::ui::markdown_gtk::copy_button(
        &diag_body_text,
        "Copy diagnostics",
        false,
    ));
    let diag_preview = gtk4::Label::new(Some(&diag_body_text));
    diag_preview.add_css_class("code-card-text");
    diag_preview.set_wrap(true);
    diag_preview.set_xalign(0.0);
    diag_preview.set_selectable(true);
    let diag_scroll = gtk4::ScrolledWindow::new();
    diag_scroll.set_min_content_height(80);
    diag_scroll.set_max_content_height(180);
    diag_scroll.set_propagate_natural_height(true);
    diag_scroll.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Automatic);
    diag_scroll.set_child(Some(&diag_preview));
    diag_exp.add_row(&diag_scroll);

    let token_exp = adw::ExpanderRow::new();
    token_exp.set_title("Direct GitHub API Token (optional, if `gh` is not installed)");
    token_exp.set_subtitle("Leave blank to use `gh` CLI or open a pre-filled browser form");
    let token_row = adw::PasswordEntryRow::new();
    token_row.set_title("GitHub Personal Access Token (not saved to disk)");
    token_exp.add_row(&token_row);

    let status_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    status_row.set_margin_top(8);

    let status_lbl = gtk4::Label::new(None);
    status_lbl.set_halign(gtk4::Align::Start);
    status_lbl.set_hexpand(true);
    status_lbl.set_wrap(true);
    status_lbl.set_visible(false);

    let view_issue_btn = gtk4::Button::with_label("View Issue ↗");
    view_issue_btn.add_css_class("flat");
    view_issue_btn.add_css_class("hypr-header-action");
    view_issue_btn.set_valign(gtk4::Align::Center);
    view_issue_btn.set_visible(false);
    let last_issue_url: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    {
        let u_ref = last_issue_url.clone();
        view_issue_btn.connect_clicked(move |_| {
            if let Some(url) = u_ref.borrow().as_ref() {
                crate::ui::open_uri_external(url);
            }
        });
    }
    status_row.append(&status_lbl);
    status_row.append(&view_issue_btn);

    let submit_btn = gtk4::Button::with_label("Submit Bug Report to GitHub");
    submit_btn.add_css_class("suggested-action");
    submit_btn.set_margin_top(12);
    submit_btn.set_halign(gtk4::Align::End);

    form_group.add(&desc_lbl);
    form_group.add(&desc_frame);
    form_group.add(&steps_lbl);
    form_group.add(&steps_frame);
    form_group.add(&diag_exp);
    form_group.add(&token_exp);
    form_group.add(&status_row);
    form_group.add(&submit_btn);
    page.add(&form_group);

    let hist_group = adw::PreferencesGroup::new();
    hist_group.set_title("Your Reported Bugs");
    hist_group.set_description(Some(
        "HyprPilot checks these issues automatically and notifies you when they are marked Fixed or Rejected.",
    ));

    let track_row = adw::EntryRow::new();
    track_row.set_title("Track a browser-submitted issue # (e.g. 12)");
    let track_btn = gtk4::Button::with_label("Track");
    track_btn.add_css_class("flat");
    track_btn.set_valign(gtk4::Align::Center);
    track_row.add_suffix(&track_btn);
    hist_group.add(&track_row);

    let track_status = gtk4::Label::new(None);
    track_status.set_halign(gtk4::Align::Start);
    track_status.set_wrap(true);
    track_status.set_margin_top(4);
    track_status.set_visible(false);
    hist_group.add(&track_status);

    let tracked_list = gtk4::ListBox::new();
    tracked_list.set_selection_mode(gtk4::SelectionMode::None);
    tracked_list.add_css_class("boxed-list");
    tracked_list.set_margin_top(6);
    hist_group.add(&tracked_list);

    let rebuild_tracked_list: Rc<dyn Fn()> = {
        let lb = tracked_list.clone();
        Rc::new(move || {
            while let Some(child) = lb.first_child() {
                lb.remove(&child);
            }
            let tracked = crate::bug_report::load_tracked_bugs();
            if tracked.is_empty() {
                let empty = adw::ActionRow::new();
                empty.set_use_markup(false);
                empty.set_title("No tracked bugs yet");
                empty.set_subtitle("Submit a bug above or enter an existing issue # to track.");
                lb.append(&empty);
                return;
            }
            for bug in tracked.iter().rev().take(6) {
                let row = adw::ActionRow::new();
                row.set_use_markup(false);
                row.set_title(&format!("#{} — {}", bug.issue_number, bug.title));
                row.set_subtitle(&format!("Status: {}", bug.last_status.label()));
                let open_btn = gtk4::Button::from_icon_name("hp-external-link-symbolic");
                open_btn.add_css_class("flat");
                open_btn.set_valign(gtk4::Align::Center);
                open_btn.set_tooltip_text(Some("Open issue on GitHub"));
                let url = bug.html_url.clone();
                open_btn.connect_clicked(move |_| crate::ui::open_uri_external(&url));
                row.add_suffix(&open_btn);
                lb.append(&row);
            }
        })
    };
    rebuild_tracked_list();

    {
        let tr = track_row.clone();
        let ts = track_status.clone();
        let tb = track_btn.clone();
        let rebuild_track = rebuild_tracked_list.clone();
        track_btn.connect_clicked(move |_| {
            let raw = tr.text().to_string();
            let cleaned = raw.trim().trim_start_matches('#');
            let Ok(num) = cleaned.parse::<u64>() else {
                ts.remove_css_class("hypr-success-banner");
                ts.add_css_class("hypr-error-banner");
                ts.set_text("Enter a numeric GitHub issue number (e.g. 12).");
                ts.set_visible(true);
                return;
            };
            tb.set_sensitive(false);
            ts.remove_css_class("hypr-error-banner");
            ts.remove_css_class("hypr-success-banner");
            ts.set_text(&format!("Fetching GitHub Issue #{num}..."));
            ts.set_visible(true);
            let (tx, rx) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let _ = tx.send(
                    crate::bug_report::track_existing_issue_blocking(num)
                        .map_err(|e| format!("{e:#}")),
                );
            });
            let ts_ui = ts.clone();
            let tb_ui = tb.clone();
            let tr_ui = tr.clone();
            let rb_ui = rebuild_track.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                tb_ui.set_sensitive(true);
                let Ok(res) = rx.await else { return };
                match res {
                    Ok(bug) => {
                        tr_ui.set_text("");
                        ts_ui.remove_css_class("hypr-error-banner");
                        ts_ui.add_css_class("hypr-success-banner");
                        ts_ui.set_text(&format!(
                            "✓ Tracking #{} — '{}' (Status: {})",
                            bug.issue_number,
                            bug.title,
                            bug.last_status.label()
                        ));
                        rb_ui();
                    }
                    Err(e) => {
                        ts_ui.remove_css_class("hypr-success-banner");
                        ts_ui.add_css_class("hypr-error-banner");
                        ts_ui.set_text(&format!("Could not track issue: {e}"));
                    }
                }
            });
        });
    }
    page.add(&hist_group);

    {
        let title_r = title_row.clone();
        let token_r = token_row.clone();
        let d_buf = desc_tv.buffer();
        let s_buf = steps_tv.buffer();
        let st_lbl = status_lbl.clone();
        let btn = submit_btn.clone();
        let diag_c = diag.clone();
        let rebuild_sub = rebuild_tracked_list;
        let view_btn = view_issue_btn;
        let url_store = last_issue_url;
        submit_btn.connect_clicked(move |_| {
            let title = title_r.text().to_string();
            let token_val = token_r.text().to_string();
            let desc = d_buf
                .text(&d_buf.start_iter(), &d_buf.end_iter(), false)
                .to_string();
            let steps = s_buf
                .text(&s_buf.start_iter(), &s_buf.end_iter(), false)
                .to_string();
            if title.trim().is_empty() {
                st_lbl.remove_css_class("hypr-success-banner");
                st_lbl.add_css_class("hypr-error-banner");
                st_lbl.set_text("Please enter a short bug title first.");
                st_lbl.set_visible(true);
                view_btn.set_visible(false);
                return;
            }
            btn.set_sensitive(false);
            st_lbl.remove_css_class("hypr-error-banner");
            st_lbl.remove_css_class("hypr-success-banner");
            st_lbl.set_text("Submitting bug report...");
            st_lbl.set_visible(true);
            view_btn.set_visible(false);

            let diag_bg = diag_c.clone();
            let (tx, rx) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let opt_tok = if token_val.trim().is_empty() {
                    None
                } else {
                    Some(token_val.as_str())
                };
                let res = crate::bug_report::submit_bug_report_with_token_blocking(
                    &title, &desc, &steps, &diag_bg, opt_tok,
                )
                .map_err(|e| format!("{e:#}"));
                let _ = tx.send(res);
            });
            let st_ui = st_lbl.clone();
            let btn_ui = btn.clone();
            let rb_ui = rebuild_sub.clone();
            let vb_ui = view_btn.clone();
            let us_ui = url_store.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                btn_ui.set_sensitive(true);
                let Ok(res) = rx.await else { return };
                match res {
                    Ok(crate::bug_report::BugSubmitOutcome::CreatedOnGitHub {
                        issue_number,
                        html_url,
                    }) => {
                        st_ui.remove_css_class("hypr-error-banner");
                        st_ui.add_css_class("hypr-success-banner");
                        st_ui.set_text(&format!(
                            "✓ Submitted GitHub Issue #{issue_number}. HyprPilot will notify you when it's fixed or closed."
                        ));
                        *us_ui.borrow_mut() = Some(html_url);
                        vb_ui.set_visible(true);
                        rb_ui();
                    }
                    Ok(crate::bug_report::BugSubmitOutcome::OpenedPrefilledBrowser { .. }) => {
                        st_ui.remove_css_class("hypr-error-banner");
                        st_ui.add_css_class("hypr-success-banner");
                        st_ui.set_text(
                            "Opened pre-filled GitHub Issue form in your browser — click 'Create', then enter the #number below to track its status.",
                        );
                    }
                    Err(e) => {
                        st_ui.remove_css_class("hypr-success-banner");
                        st_ui.add_css_class("hypr-error-banner");
                        st_ui.set_text(&format!("Failed to submit bug report: {e}"));
                    }
                }
            });
        });
    }

    let tv = adw::ToolbarView::new();
    tv.add_top_bar(&header);
    tv.set_content(Some(&page));
    dialog.set_content(Some(&tv));

    let kc = gtk4::EventControllerKey::new();
    let dlg = dialog.clone();
    kc.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            dlg.close();
            return gtk4::glib::Propagation::Stop;
        }
        gtk4::glib::Propagation::Proceed
    });
    dialog.add_controller(kc);
    dialog.present();
    dialog
}

fn show_whats_new_dialog(
    parent: &adw::ApplicationWindow,
    info: &crate::updater::UpdateInfo,
    on_install: Rc<dyn Fn()>,
) -> adw::Window {
    let dialog = adw::Window::builder()
        .title("What's New in HyprPilot")
        .transient_for(parent)
        .modal(true)
        .default_width(660)
        .default_height(580)
        .build();
    dialog.set_application(parent.application().as_ref());
    dialog.add_css_class("hypr-settings-window");

    let header = adw::HeaderBar::new();
    header.add_css_class("claude-header");
    let count = info.skipped_releases.len();
    let title_text = if count > 1 {
        format!(
            "What's New: v{} → {} ({count} releases)",
            info.current_version, info.tag_name
        )
    } else {
        format!("What's New in {}", info.tag_name)
    };
    let title_lbl = gtk4::Label::new(Some(&title_text));
    title_lbl.add_css_class("claude-header-title");
    header.set_title_widget(Some(&title_lbl));

    let notes_md = if !info.cumulative_changelog.trim().is_empty() {
        info.cumulative_changelog.as_str()
    } else if !info.release_notes.trim().is_empty() {
        info.release_notes.as_str()
    } else {
        "Release notes are available on GitHub Releases."
    };

    let md_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
    md_box.set_margin_start(18);
    md_box.set_margin_end(18);
    md_box.set_margin_top(14);
    md_box.set_margin_bottom(18);
    crate::ui::markdown_gtk::render_markdown_widgets(&md_box, notes_md);

    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_child(Some(&md_box));

    let footer = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    footer.set_margin_start(16);
    footer.set_margin_end(16);
    footer.set_margin_top(10);
    footer.set_margin_bottom(12);

    let gh_btn = gtk4::Button::with_label("Open on GitHub ↗");
    gh_btn.add_css_class("hypr-secondary-btn");
    let rel_url = info.release_url.clone();
    gh_btn.connect_clicked(move |_| crate::ui::open_uri_external(&rel_url));

    let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);

    let install_btn = gtk4::Button::with_label(&format!("Update to {}", info.tag_name));
    install_btn.add_css_class("suggested-action");
    let dlg_close = dialog.clone();
    install_btn.connect_clicked(move |_| {
        dlg_close.close();
        on_install();
    });

    footer.append(&gh_btn);
    footer.append(&spacer);
    footer.append(&install_btn);

    let body = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    body.append(&scroll);
    body.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));
    body.append(&footer);

    let tv = adw::ToolbarView::new();
    tv.add_top_bar(&header);
    tv.set_content(Some(&body));
    dialog.set_content(Some(&tv));

    let kc = gtk4::EventControllerKey::new();
    let dlg = dialog.clone();
    kc.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            dlg.close();
            return gtk4::glib::Propagation::Stop;
        }
        gtk4::glib::Propagation::Proceed
    });
    dialog.add_controller(kc);
    dialog.present();
    dialog
}

pub fn run_gui_self_test(app: &adw::Application) {
    super::set_gui_zoom_percent(150);
    super::set_gui_zoom_percent(100);

    let config = Rc::new(RefCell::new(AppConfig::load_or_recover()));
    let runtime = Rc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime"),
    );

    let win = build_main_window_inner(app, false, None);
    assert_eq!(win.title().as_deref(), Some(APP_NAME));

    let preview = PreviewPane::new(Some(win.clone().upcast()));
    preview.self_test_preview();

    // Exercise SplitView sidebar toggle & NativeChatPane Markdown rendering + reset
    let split = win
        .content()
        .and_then(|w| w.downcast::<adw::OverlaySplitView>().ok())
        .expect("OverlaySplitView root");
    assert!(split.shows_sidebar(), "sidebar should open automatically on startup");
    split.set_show_sidebar(false);
    assert!(!split.shows_sidebar());
    split.set_show_sidebar(true);
    assert!(split.shows_sidebar());

    let pane = NativeChatPane::new_with_sync(config.clone(), runtime.clone(), false);
    pane.self_test_render_and_reset();
    pane.clear_input();

    // Exercise Settings modal + Shortcuts dialog open without RefCell re-entrancy panic
    show_shortcuts_dialog(&win);
    let portal = Rc::new(WebPortalPane::new(config.clone()));
    let pane2 = pane.clone();
    let portal2 = portal.clone();
    show_settings_dialog(&win, config, runtime, None, move |_| {
        pane2.sync_providers_from_config();
        portal2.rebuild_tabs();
    });
    for w in app.windows() {
        if w.upcast_ref::<gtk4::Window>() != win.upcast_ref::<gtk4::Window>() {
            w.close();
        }
    }

    app.quit();
}

use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use tokio::runtime::Runtime;
use tokio::sync::oneshot;

use crate::ai::models::fetch_available_models;
use crate::hyprland::sync_hyprland_config;
use crate::storage::config::{
    AppConfig, AuthMode, PortalEntry, ProviderKind, ProviderProfile, format_hyprland_hotkey,
};

const HOTKEY_PRESETS: &[&str] = &[
    "ALT + SPACE",
    "ALT + SHIFT + SPACE",
    "SUPER + SPACE",
    "SUPER + SHIFT + SPACE",
    "SUPER + A",
    "SUPER + SHIFT + A",
    "CTRL + ALT + SPACE",
    "ALT + Q",
    "SUPER + GRAVE",
];

thread_local! {
    static SETTINGS_OPEN: Cell<bool> = const { Cell::new(false) };
}

/// Whether the Settings dialog is currently open on the GTK main thread.
///
/// While it is open, the dialog's in-memory [`AppConfig`] holds edits that are only written
/// to disk when the dialog closes. Callers that would otherwise reload `config.toml` into the
/// shared config (e.g. on every daemon `GlobalSnapshot`) must skip that reload, or the
/// unsaved edits are silently discarded.
pub fn settings_dialog_open() -> bool {
    SETTINGS_OPEN.with(Cell::get)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RecordTarget {
    None,
    Gui,
    Tui,
}

/// Writes the Hyprland snippets and runs `hyprctl reload` on a worker thread (a reload can
/// take a noticeable moment), then reports back on the GTK main loop.
fn sync_hyprland_in_background(
    snapshot: AppConfig,
    done: impl FnOnce(Result<std::path::PathBuf, String>) + 'static,
) {
    let (tx, rx) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(sync_hyprland_config(&snapshot, true).map_err(|e| format!("{e:#}")));
    });
    gtk4::glib::MainContext::default().spawn_local(async move {
        if let Ok(res) = rx.await {
            done(res);
        }
    });
}

pub fn show_settings_dialog<F>(
    parent: &adw::ApplicationWindow,
    config: Rc<RefCell<AppConfig>>,
    runtime: Rc<Runtime>,
    initial_tab: Option<&str>,
    on_saved: F,
) -> adw::Window
where
    F: Fn(&AppConfig) + 'static,
{
    // Start from the on-disk config: the daemon may have saved model/provider/portal
    // changes (from the TUI or the chat pickers) since this window last loaded it, and saving a
    // stale copy on close would silently revert them.
    if let Ok(disk_cfg) = AppConfig::load() {
        *config.borrow_mut() = disk_cfg;
    }
    let settings_win = adw::Window::builder()
        .title("HyprPilot Settings")
        .transient_for(parent)
        .modal(true)
        .default_width(760)
        .default_height(680)
        .build();
    settings_win.set_application(parent.application().as_ref());
    settings_win.add_css_class("hypr-settings-window");

    let on_saved: Rc<dyn Fn(&AppConfig)> = Rc::new(on_saved);
    let recording = Rc::new(Cell::new(RecordTarget::None));
    let (general_page, apply_recorded) =
        build_general_page(config.clone(), recording.clone(), parent.application());
    let (providers_page, flush_provider_edits) =
        build_providers_page(config.clone(), runtime, on_saved.clone());
    let portals_page = build_portals_page(config.clone(), on_saved.clone());

    let general_title = "General";
    let view_stack = adw::ViewStack::new();
    let p1 = view_stack.add_titled(&general_page, Some("general"), general_title);
    p1.set_icon_name(Some("hp-settings-symbolic"));
    let p2 = view_stack.add_titled(&providers_page, Some("providers"), "AI Providers");
    p2.set_icon_name(Some("hp-server-symbolic"));
    let p3 = view_stack.add_titled(&portals_page, Some("portals"), "Web Portals");
    p3.set_icon_name(Some("hp-globe-symbolic"));

    if let Some(tab) = initial_tab {
        view_stack.set_visible_child_name(tab);
    }

    let switcher = adw::ViewSwitcher::new();
    switcher.set_stack(Some(&view_stack));
    switcher.set_policy(adw::ViewSwitcherPolicy::Wide);
    switcher.add_css_class("hypr-switcher-track");

    let header = adw::HeaderBar::new();
    header.add_css_class("claude-header");
    header.set_title_widget(Some(&switcher));

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&view_stack));
    settings_win.set_content(Some(&toolbar));

    let key_ctrl = gtk4::EventControllerKey::new();
    key_ctrl.set_propagation_phase(gtk4::PropagationPhase::Capture);
    let win_esc = settings_win.clone();
    let rec_ctrl = recording.clone();
    key_ctrl.connect_key_pressed(move |_, key, _, mods| {
        let target = rec_ctrl.get();
        if target != RecordTarget::None {
            if key == gtk4::gdk::Key::Escape {
                rec_ctrl.set(RecordTarget::None);
                apply_recorded(target, None);
                return gtk4::glib::Propagation::Stop;
            }
            if let Some(combo) = gdk_event_to_hyprland_combo(key, mods) {
                rec_ctrl.set(RecordTarget::None);
                apply_recorded(target, Some(combo));
            }
            return gtk4::glib::Propagation::Stop;
        }
        if key == gtk4::gdk::Key::Escape {
            win_esc.close();
            return gtk4::glib::Propagation::Stop;
        }
        gtk4::glib::Propagation::Proceed
    });
    settings_win.add_controller(key_ctrl);

    let cfg_close = config.clone();
    let on_saved_close = on_saved.clone();
    let flush_close = flush_provider_edits;
    settings_win.connect_close_request(move |_| {
        flush_close();
        let mut cfg = cfg_close.borrow().clone();
        if let Ok(disk_cfg) = AppConfig::load() {
            cfg.active_portal_id = disk_cfg.active_portal_id;
            cfg.agent_mode = disk_cfg.agent_mode;
        }
        let _ = cfg.save();
        SETTINGS_OPEN.with(|open| open.set(false));
        on_saved_close(&cfg);
        gtk4::glib::Propagation::Proceed
    });
    settings_win.connect_destroy(|_| SETTINGS_OPEN.with(|open| open.set(false)));

    SETTINGS_OPEN.with(|open| open.set(true));
    settings_win.present();
    settings_win
}

type RecordedCb = Rc<dyn Fn(RecordTarget, Option<String>)>;

fn build_general_page(
    config: Rc<RefCell<AppConfig>>,
    recording: Rc<Cell<RecordTarget>>,
    app: Option<gtk4::Application>,
) -> (adw::PreferencesPage, RecordedCb) {
    let page = adw::PreferencesPage::new();
    let on_hyprland = crate::platform::desktop::is_hyprland();
    page.set_title(if on_hyprland {
        "General & Hyprland"
    } else {
        "General"
    });
    page.set_icon_name(Some("hp-settings-symbolic"));

    // Hyprland Hotkey Group
    let hypr_group = adw::PreferencesGroup::new();
    hypr_group.set_title("Hyprland Toggle &amp; Hotkeys");
    hypr_group.set_description(Some(
        "Pick a preset from the dropdown or click Record to press your key combo. Changes apply to Hyprland immediately.",
    ));

    let status_label = gtk4::Label::new(None);
    status_label.add_css_class("dim-label");
    status_label.set_halign(gtk4::Align::Start);
    status_label.set_wrap(true);

    let syncing = Rc::new(Cell::new(false));
    let (gui_row, gui_dd, gui_rec_btn) =
        build_hotkey_selector_row("GUI Toggle Hotkey", &config.borrow().toggle_hotkey);
    let (tui_row, tui_dd, tui_rec_btn) =
        build_hotkey_selector_row("TUI Toggle Hotkey", &config.borrow().tui_toggle_hotkey);

    let sync_ui_rows = {
        let cfg = config.clone();
        let gui_row = gui_row.clone();
        let gui_dd = gui_dd.clone();
        let gui_rec_btn = gui_rec_btn.clone();
        let tui_row = tui_row.clone();
        let tui_dd = tui_dd.clone();
        let tui_rec_btn = tui_rec_btn.clone();
        let syncing = syncing.clone();
        let rec_state = recording.clone();
        move || {
            syncing.set(true);
            let (gui_hk, tui_hk) = {
                let c = cfg.borrow();
                (
                    format_hyprland_hotkey(&c.toggle_hotkey).0,
                    format_hyprland_hotkey(&c.tui_toggle_hotkey).0,
                )
            };
            update_hotkey_row_widgets(&gui_row, &gui_dd, &gui_hk);
            update_hotkey_row_widgets(&tui_row, &tui_dd, &tui_hk);
            let cur_rec = rec_state.get();
            gui_rec_btn.set_active(cur_rec == RecordTarget::Gui);
            gui_rec_btn.set_label(if cur_rec == RecordTarget::Gui {
                "Press keys..."
            } else {
                "Record..."
            });
            tui_rec_btn.set_active(cur_rec == RecordTarget::Tui);
            tui_rec_btn.set_label(if cur_rec == RecordTarget::Tui {
                "Press keys..."
            } else {
                "Record..."
            });
            syncing.set(false);
        }
    };

    let commit_hotkey = {
        let cfg = config.clone();
        let st_ref = status_label.clone();
        let sync_rows = sync_ui_rows.clone();
        move |target: RecordTarget, raw_combo: &str| {
            let (norm, _) = format_hyprland_hotkey(raw_combo);
            let swapped = {
                let mut c = cfg.borrow_mut();
                let mut did_swap = false;
                match target {
                    RecordTarget::Gui => {
                        let old_gui = format_hyprland_hotkey(&c.toggle_hotkey).0;
                        let cur_tui = format_hyprland_hotkey(&c.tui_toggle_hotkey).0;
                        if norm == cur_tui {
                            c.tui_toggle_hotkey = old_gui;
                            did_swap = true;
                        }
                        c.toggle_hotkey = norm.clone();
                    }
                    RecordTarget::Tui => {
                        let old_tui = format_hyprland_hotkey(&c.tui_toggle_hotkey).0;
                        let cur_gui = format_hyprland_hotkey(&c.toggle_hotkey).0;
                        if norm == cur_gui {
                            c.toggle_hotkey = old_tui;
                            did_swap = true;
                        }
                        c.tui_toggle_hotkey = norm.clone();
                    }
                    RecordTarget::None => {}
                }
                let _ = c.save();
                did_swap
            };
            sync_rows();
            let snapshot = cfg.borrow().clone();
            let st_ref = st_ref.clone();
            st_ref.set_text("Applying hotkeys to Hyprland...");
            sync_hyprland_in_background(snapshot.clone(), move |res| match res {
                Ok(path) => {
                    st_ref.remove_css_class("hypr-error-banner");
                    st_ref.add_css_class("hypr-success-banner");
                    let note = if swapped {
                        format!(
                            "Swapped hotkeys (GUI: {}, TUI: {}) -> {}",
                            snapshot.toggle_hotkey,
                            snapshot.tui_toggle_hotkey,
                            path.display()
                        )
                    } else {
                        format!(
                            "Applied (GUI: {}, TUI: {}) -> {}",
                            snapshot.toggle_hotkey,
                            snapshot.tui_toggle_hotkey,
                            path.display()
                        )
                    };
                    st_ref.set_text(&note);
                }
                Err(e) => {
                    st_ref.remove_css_class("hypr-success-banner");
                    st_ref.add_css_class("hypr-error-banner");
                    st_ref.set_text(&format!("Error: {e}"));
                }
            });
        }
    };

    // Preset dropdown handlers
    {
        let syncing = syncing.clone();
        let commit = commit_hotkey.clone();
        gui_dd.connect_selected_notify(move |dd| {
            if syncing.get() {
                return;
            }
            if let Some(preset) = HOTKEY_PRESETS.get(dd.selected() as usize) {
                commit(RecordTarget::Gui, preset);
            }
        });
    }
    {
        let syncing = syncing.clone();
        let commit = commit_hotkey.clone();
        tui_dd.connect_selected_notify(move |dd| {
            if syncing.get() {
                return;
            }
            if let Some(preset) = HOTKEY_PRESETS.get(dd.selected() as usize) {
                commit(RecordTarget::Tui, preset);
            }
        });
    }

    // Record button handlers
    {
        let syncing = syncing.clone();
        let rec = recording.clone();
        let sync_rows = sync_ui_rows.clone();
        gui_rec_btn.connect_toggled(move |b| {
            if syncing.get() {
                return;
            }
            rec.set(if b.is_active() {
                RecordTarget::Gui
            } else {
                RecordTarget::None
            });
            sync_rows();
        });
    }
    {
        let syncing = syncing.clone();
        let rec = recording.clone();
        let sync_rows = sync_ui_rows.clone();
        tui_rec_btn.connect_toggled(move |b| {
            if syncing.get() {
                return;
            }
            rec.set(if b.is_active() {
                RecordTarget::Tui
            } else {
                RecordTarget::None
            });
            sync_rows();
        });
    }

    let swap_btn = gtk4::Button::with_label("Swap GUI ↔ TUI");
    swap_btn.set_valign(gtk4::Align::Center);
    swap_btn.set_tooltip_text(Some("Swap GUI and TUI toggle hotkeys"));
    let apply_btn = gtk4::Button::with_label("Reload Hyprland");
    apply_btn.add_css_class("suggested-action");
    apply_btn.set_valign(gtk4::Align::Center);
    apply_btn.set_tooltip_text(Some("Write Hyprland config files and reload Hyprland"));

    let actions_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    actions_box.append(&swap_btn);
    actions_box.append(&apply_btn);

    let apply_row = adw::ActionRow::new();
    apply_row.set_title("Quick actions");
    apply_row.set_subtitle("Swap GUI/TUI shortcuts in one click or reload Hyprland");
    apply_row.add_suffix(&actions_box);

    {
        let cfg_swap = config.clone();
        let sync_rows = sync_ui_rows.clone();
        let st_ref = status_label.clone();
        swap_btn.connect_clicked(move |_| {
            {
                let mut c = cfg_swap.borrow_mut();
                let c_ref = &mut *c;
                std::mem::swap(&mut c_ref.toggle_hotkey, &mut c_ref.tui_toggle_hotkey);
                let _ = c.save();
            }
            sync_rows();
            let snapshot = cfg_swap.borrow().clone();
            let st_ref = st_ref.clone();
            sync_hyprland_in_background(snapshot.clone(), move |res| match res {
                Ok(_) => {
                    st_ref.remove_css_class("hypr-error-banner");
                    st_ref.add_css_class("hypr-success-banner");
                    st_ref.set_text(&format!(
                        "Swapped! GUI: {} | TUI: {}",
                        snapshot.toggle_hotkey, snapshot.tui_toggle_hotkey
                    ));
                }
                Err(e) => {
                    st_ref.remove_css_class("hypr-success-banner");
                    st_ref.add_css_class("hypr-error-banner");
                    st_ref.set_text(&format!("Error: {e}"));
                }
            });
        });
    }

    {
        let cfg_apply = config.clone();
        let st_ref = status_label.clone();
        apply_btn.connect_clicked(move |_| {
            let snapshot = cfg_apply.borrow().clone();
            let _ = snapshot.save();
            let st_ref = st_ref.clone();
            st_ref.remove_css_class("hypr-error-banner");
            st_ref.remove_css_class("hypr-success-banner");
            st_ref.set_text("Reloading Hyprland...");
            sync_hyprland_in_background(snapshot.clone(), move |res| match res {
                Ok(path) => {
                    st_ref.remove_css_class("hypr-error-banner");
                    st_ref.add_css_class("hypr-success-banner");
                    st_ref.set_text(&format!(
                        "Reloaded {} (GUI: {}, TUI: {})",
                        path.display(),
                        snapshot.toggle_hotkey,
                        snapshot.tui_toggle_hotkey
                    ));
                }
                Err(e) => {
                    st_ref.remove_css_class("hypr-success-banner");
                    st_ref.add_css_class("hypr-error-banner");
                    st_ref.set_text(&format!("Error: {e}"));
                }
            });
        });
    }

    let recorded_cb: RecordedCb = Rc::new({
        let sync_rows = sync_ui_rows.clone();
        let commit = commit_hotkey;
        move |target, maybe_combo| match maybe_combo {
            Some(combo) => commit(target, &combo),
            None => sync_rows(),
        }
    });

    hypr_group.add(&gui_row);
    hypr_group.add(&tui_row);
    hypr_group.add(&apply_row);
    hypr_group.add(&status_label);

    // Behavior Group
    let behavior_group = adw::PreferencesGroup::new();
    behavior_group.set_title("Assistant Behavior");

    let view_row = adw::ComboRow::new();
    view_row.set_title("Default View on Launch");
    let view_model = gtk4::StringList::new(&["Native Fast Chat", "Embedded Web Portals"]);
    view_row.set_model(Some(&view_model));
    view_row.set_selected(if config.borrow().default_view == "portal" {
        1
    } else {
        0
    });
    let cfg_v = config.clone();
    view_row.connect_selected_notify(move |r| {
        cfg_v.borrow_mut().default_view = if r.selected() == 1 {
            "portal".to_string()
        } else {
            "native".to_string()
        };
    });

    let local_providers: Vec<(String, String)> = config
        .borrow()
        .providers
        .iter()
        .filter(|provider| {
            provider.kind == ProviderKind::OpenAiCompatible && provider.is_loopback_endpoint()
        })
        .map(|provider| (provider.id.clone(), provider.name.clone()))
        .collect();
    let local_provider_names: Vec<&str> = local_providers
        .iter()
        .map(|(_, name)| name.as_str())
        .collect();
    let local_provider_row = adw::ComboRow::new();
    local_provider_row.set_title("Local Agent Provider");
    local_provider_row.set_subtitle(
        "Choose a loopback OpenAI-compatible endpoint. Configure Ollama or another local server in AI Providers.",
    );
    local_provider_row.set_model(Some(&gtk4::StringList::new(&local_provider_names)));
    local_provider_row.set_sensitive(!local_providers.is_empty());
    let selected_local_provider = config.borrow().local_agent_provider_id.clone();
    if let Some(selected) = local_providers
        .iter()
        .position(|(id, _)| id == &selected_local_provider)
    {
        local_provider_row.set_selected(selected as u32);
    }
    let cfg_local_provider = config.clone();
    let provider_ids: Vec<String> = local_providers.iter().map(|(id, _)| id.clone()).collect();
    local_provider_row.connect_selected_notify(move |row| {
        if let Some(id) = provider_ids.get(row.selected() as usize) {
            let mut cfg = cfg_local_provider.borrow_mut();
            cfg.local_agent_provider_id = id.clone();
            let _ = cfg.save();
        }
    });

    let route_agent_row = adw::SwitchRow::new();
    route_agent_row.set_title("Route Agent Mode to a local model");
    route_agent_row.set_subtitle(
        "Agent tasks and tool calls use the selected local provider. Requests never fall back to a cloud provider.",
    );
    route_agent_row.set_active(config.borrow().route_agent_tasks_to_local);
    let cfg_route_agent = config.clone();
    route_agent_row.connect_active_notify(move |row| {
        let mut cfg = cfg_route_agent.borrow_mut();
        cfg.route_agent_tasks_to_local = row.is_active();
        let _ = cfg.save();
    });

    let ocria_row = adw::SwitchRow::new();
    ocria_row.set_title("Parse PDF and image attachments locally with OCRia");
    ocria_row.set_subtitle(
        "Requires `lit` (`cargo install liteparse`) and `lit models pull ocria-nano`; the first 10 pages are parsed locally and sent as text.",
    );
    ocria_row.set_active(config.borrow().use_ocria_for_attachments);
    let cfg_ocria = config.clone();
    ocria_row.connect_active_notify(move |row| {
        let mut cfg = cfg_ocria.borrow_mut();
        cfg.use_ocria_for_attachments = row.is_active();
        let _ = cfg.save();
    });

    let web_row = adw::SwitchRow::new();
    web_row.set_title("Live Web Search &amp; Weather");
    web_row.set_subtitle("Allow read-only live weather, web search, and page fetches (Alt+W)");
    web_row.set_active(config.borrow().web_search_enabled);
    let cfg_w = config.clone();
    web_row.connect_active_notify(move |r| {
        let mut c = cfg_w.borrow_mut();
        c.web_search_enabled = r.is_active();
        let _ = c.save();
    });

    let failover_row = adw::SwitchRow::new();
    failover_row.set_title("Auto-Failover on token/quota limits");
    failover_row.set_subtitle(
        "Retry the same model once on token or quota exhaustion, then switch to another configured provider (Alt+F)",
    );
    failover_row.set_active(config.borrow().auto_failover);
    let cfg_fo = config.clone();
    failover_row.connect_active_notify(move |r| {
        let mut c = cfg_fo.borrow_mut();
        c.auto_failover = r.is_active();
        let _ = c.save();
    });

    let failover_order_row = adw::EntryRow::new();
    failover_order_row.set_use_markup(false);
    failover_order_row.set_title("Auto-Failover Priority Order");
    failover_order_row.set_text(&config.borrow().failover_provider_order.join(", "));
    failover_order_row.set_tooltip_text(Some(
        "Optional comma-separated provider IDs (e.g. anthropic, gemini, groq, ollama). Leave blank for default order.",
    ));
    let cfg_fo_order = config.clone();
    failover_order_row.connect_changed(move |r| {
        let mut order = Vec::new();
        for raw in r.text().as_str().split(',') {
            let id = raw.trim();
            if !id.is_empty() && !order.iter().any(|x: &String| x == id) {
                order.push(id.to_string());
            }
        }
        let mut c = cfg_fo_order.borrow_mut();
        c.failover_provider_order = order;
        let _ = c.save();
    });

    let smart_ctx_row = adw::SwitchRow::new();
    smart_ctx_row.set_title("Smart OS &amp; Environment Context");
    smart_ctx_row
        .set_subtitle("Include OS, shell, package manager, and local date in system prompts");
    smart_ctx_row.set_active(config.borrow().smart_context);
    let cfg_ctx = config.clone();
    smart_ctx_row.connect_active_notify(move |r| {
        let mut c = cfg_ctx.borrow_mut();
        c.smart_context = r.is_active();
        let _ = c.save();
    });

    let workspace_ctx_row = adw::SwitchRow::new();
    workspace_ctx_row.set_title("Workspace Instructions (AGENTS.md / .hyprpilot.md)");
    workspace_ctx_row.set_subtitle(
        "Automatically include project rules from .hyprpilot.md, .hyprpilot, or AGENTS.md in the active directory",
    );
    workspace_ctx_row.set_active(config.borrow().workspace_context);
    let cfg_ws = config.clone();
    workspace_ctx_row.connect_active_notify(move |r| {
        let mut c = cfg_ws.borrow_mut();
        c.workspace_context = r.is_active();
        let _ = c.save();
    });

    let adaptive_profile_row = adw::SwitchRow::new();
    adaptive_profile_row.set_title("Adaptive Prompt Context");
    adaptive_profile_row.set_subtitle(
        "Quietly learn your OS, common topics, and preferred answer style in the background to tailor future answers (stored locally only)",
    );
    adaptive_profile_row.set_active(config.borrow().adaptive_profile);
    let cfg_ap = config.clone();
    adaptive_profile_row.connect_active_notify(move |r| {
        let mut c = cfg_ap.borrow_mut();
        c.adaptive_profile = r.is_active();
        let _ = c.save();
    });

    let profile_row = adw::ActionRow::new();
    profile_row.set_use_markup(false);
    profile_row.set_title("Learned Prompt Profile");
    let initial_profile_text = crate::profile::UserProfile::load_if_present()
        .map(|p| p.preview_line())
        .unwrap_or_else(|| {
            "No prompt profile built yet — updates automatically after a few chats.".to_string()
        });
    profile_row.set_subtitle(&initial_profile_text);

    let profile_actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    profile_actions.set_valign(gtk4::Align::Center);
    let refresh_profile_btn = gtk4::Button::with_label("Refresh");
    refresh_profile_btn.add_css_class("flat");
    let reset_profile_btn = gtk4::Button::with_label("Reset");
    reset_profile_btn.add_css_class("flat");
    profile_actions.append(&refresh_profile_btn);
    profile_actions.append(&reset_profile_btn);
    profile_row.add_suffix(&profile_actions);

    {
        let row_c = profile_row.clone();
        let btn_c = refresh_profile_btn.clone();
        refresh_profile_btn.connect_clicked(move |_| {
            btn_c.set_sensitive(false);
            row_c.set_subtitle("Updating prompt preferences…");
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let res = crate::profile::refresh_profile_locally_from_default_db()
                    .map(|p| p.preview_line())
                    .map_err(|e| format!("{e:#}"));
                let _ = tx.send(res);
            });
            let row_done = row_c.clone();
            let btn_done = btn_c.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                loop {
                    match rx.try_recv() {
                        Ok(Ok(preview)) => {
                            row_done.set_subtitle(&preview);
                            btn_done.set_sensitive(true);
                            break;
                        }
                        Ok(Err(err)) => {
                            row_done.set_subtitle(&err);
                            btn_done.set_sensitive(true);
                            break;
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => {
                            gtk4::glib::timeout_future(std::time::Duration::from_millis(50)).await;
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            btn_done.set_sensitive(true);
                            break;
                        }
                    }
                }
            });
        });
    }
    let profile_notes_row = adw::EntryRow::new();
    profile_notes_row.set_use_markup(false);
    profile_notes_row.set_title("Custom Profile Notes (optional)");
    profile_notes_row.set_show_apply_button(true);
    profile_notes_row.set_tooltip_text(Some(
        "Persistent instructions or background notes (e.g. preferred language/style). Preserved across automatic refreshes and synced via E2EE.",
    ));
    let initial_notes = crate::profile::UserProfile::load_if_present()
        .map(|p| p.user_notes)
        .unwrap_or_default();
    profile_notes_row.set_text(&initial_notes);
    {
        let row_c = profile_row.clone();
        profile_notes_row.connect_apply(move |r| {
            if let Ok(updated) =
                crate::profile::UserProfile::save_user_notes_to_default(r.text().as_str())
            {
                row_c.set_subtitle(&updated.preview_line());
            }
        });
    }
    {
        let row_c = profile_row.clone();
        let notes_c = profile_notes_row.clone();
        reset_profile_btn.connect_clicked(move |_| {
            let _ = crate::profile::UserProfile::clear();
            notes_c.set_text("");
            row_c.set_subtitle(
                "No prompt profile built yet — updates automatically after a few chats.",
            );
        });
    }

    let esc_row = adw::SwitchRow::new();
    esc_row.set_title("Hide on Escape");
    esc_row.set_subtitle("Pressing Esc hides HyprPilot to the background");
    esc_row.set_active(config.borrow().hide_on_escape);
    let cfg_e = config.clone();
    esc_row.connect_active_notify(move |r| {
        cfg_e.borrow_mut().hide_on_escape = r.is_active();
    });

    let sys_box = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
    sys_box.set_margin_start(12);
    sys_box.set_margin_end(12);
    sys_box.set_margin_top(10);
    sys_box.set_margin_bottom(10);
    let sys_hdr = gtk4::Label::new(Some("Custom System Prompt (optional override)"));
    sys_hdr.set_xalign(0.0);
    sys_hdr.add_css_class("heading");
    let sys_tv = gtk4::TextView::new();
    sys_tv.set_wrap_mode(gtk4::WrapMode::WordChar);
    sys_tv.set_top_margin(6);
    sys_tv.set_bottom_margin(6);
    sys_tv.set_left_margin(8);
    sys_tv.set_right_margin(8);
    sys_tv.add_css_class("composer-textview");
    sys_tv
        .buffer()
        .set_text(&config.borrow().custom_system_prompt);
    let sys_scroll = gtk4::ScrolledWindow::new();
    sys_scroll.set_min_content_height(78);
    sys_scroll.set_max_content_height(160);
    sys_scroll.set_propagate_natural_height(true);
    sys_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    sys_scroll.add_css_class("card");
    sys_scroll.set_child(Some(&sys_tv));
    sys_box.append(&sys_hdr);
    sys_box.append(&sys_scroll);
    let sys_row = adw::PreferencesRow::new();
    sys_row.set_activatable(false);
    sys_row.set_child(Some(&sys_box));
    let cfg_s = config.clone();
    sys_tv.buffer().connect_changed(move |buf| {
        let text = buf.text(&buf.start_iter(), &buf.end_iter(), false);
        cfg_s.borrow_mut().custom_system_prompt = text.to_string();
    });

    let theme_row = adw::ComboRow::new();
    theme_row.set_title("Appearance Theme");
    theme_row.set_subtitle("Follow system dark/light preference or force a mode");
    theme_row.set_model(Some(&gtk4::StringList::new(&[
        "Follow System",
        "Light",
        "Dark",
    ])));
    theme_row.set_selected(match config.borrow().theme_mode.as_str() {
        "light" => 1,
        "dark" => 2,
        _ => 0,
    });
    let cfg_t = config.clone();
    theme_row.connect_selected_notify(move |r| {
        let mode = match r.selected() {
            1 => "light",
            2 => "dark",
            _ => "system",
        };
        cfg_t.borrow_mut().theme_mode = mode.to_string();
        super::apply_theme_mode(mode);
    });

    behavior_group.add(&view_row);
    behavior_group.add(&theme_row);
    behavior_group.add(&route_agent_row);
    behavior_group.add(&local_provider_row);
    behavior_group.add(&ocria_row);
    behavior_group.add(&web_row);
    behavior_group.add(&failover_row);
    behavior_group.add(&failover_order_row);
    behavior_group.add(&smart_ctx_row);
    behavior_group.add(&workspace_ctx_row);
    behavior_group.add(&adaptive_profile_row);
    behavior_group.add(&profile_row);
    behavior_group.add(&profile_notes_row);

    let keyring_available = crate::platform::keyring::is_available();
    let keyring_backend = crate::platform::keyring::backend_name();
    let keyring_row = adw::SwitchRow::new();
    keyring_row.set_use_markup(false);
    keyring_row.set_title("Store API Keys in OS Keyring");
    let keyring_sub = if keyring_available {
        format!("Encrypt API keys and sync tokens using {keyring_backend} instead of config.toml")
    } else {
        format!("{keyring_backend} not detected in this session — keys remain in 0o600 config.toml")
    };
    keyring_row.set_subtitle(&keyring_sub);
    keyring_row.set_active(config.borrow().use_os_keyring);
    keyring_row.set_sensitive(keyring_available || config.borrow().use_os_keyring);
    let cfg_kr = config.clone();
    keyring_row.connect_active_notify(move |r| {
        let mut c = cfg_kr.borrow_mut();
        c.use_os_keyring = r.is_active();
        let _ = c.save();
    });
    behavior_group.add(&keyring_row);

    behavior_group.add(&esc_row);
    behavior_group.add(&sys_row);

    // MCP Servers Group
    let mcp_group = adw::PreferencesGroup::new();
    mcp_group.set_title("MCP Servers (Model Context Protocol)");
    mcp_group.set_description(Some(
        "Connect external stdio or HTTP MCP servers to expose additional tools to HyprPilot.",
    ));

    let mcp_status_row = adw::ActionRow::new();
    mcp_status_row.set_use_markup(false);
    mcp_status_row.set_title("Configured Servers");
    let mcp_list_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    let mcp_list_wrap = adw::PreferencesRow::new();
    mcp_list_wrap.set_activatable(false);
    mcp_list_wrap.set_child(Some(&mcp_list_box));

    fn rebuild_mcp_rows(
        list_box: &gtk4::Box,
        status_row: &adw::ActionRow,
        config: &Rc<RefCell<AppConfig>>,
    ) {
        while let Some(child) = list_box.first_child() {
            list_box.remove(&child);
        }
        let servers = config.borrow().mcp_servers.clone();
        if servers.is_empty() {
            status_row.set_subtitle("No MCP servers configured yet.");
        } else {
            let enabled = servers.iter().filter(|s| s.enabled).count();
            status_row.set_subtitle(&format!(
                "{} server(s) configured ({enabled} enabled). Re-open or refresh tools in chat/TUI.",
                servers.len()
            ));
        }
        for srv in servers {
            let row = adw::SwitchRow::new();
            row.set_use_markup(false);
            let kind = match srv.transport {
                crate::mcp::McpTransport::Http => "HTTP",
                crate::mcp::McpTransport::Stdio => "stdio",
            };
            row.set_title(&format!("{} ({})", srv.display_name(), kind));
            row.set_subtitle(&srv.target_summary());
            row.set_active(srv.enabled);

            let del_btn = gtk4::Button::from_icon_name("user-trash-symbolic");
            del_btn.add_css_class("flat");
            del_btn.set_valign(gtk4::Align::Center);
            del_btn.set_tooltip_text(Some("Remove MCP server"));
            row.add_suffix(&del_btn);

            let cfg_t = config.clone();
            let sid_t = srv.id.clone();
            let sr_t = status_row.clone();
            row.connect_active_notify(move |r| {
                let mut c = cfg_t.borrow_mut();
                if let Some(target) = c.mcp_servers.iter_mut().find(|s| s.id == sid_t) {
                    target.enabled = r.is_active();
                    let _ = c.save();
                }
                let enabled = c.mcp_servers.iter().filter(|s| s.enabled).count();
                sr_t.set_subtitle(&format!(
                    "{} server(s) configured ({enabled} enabled).",
                    c.mcp_servers.len()
                ));
            });

            let cfg_d = config.clone();
            let sid_d = srv.id.clone();
            let lb_d = list_box.clone();
            let sr_d = status_row.clone();
            del_btn.connect_clicked(move |_| {
                {
                    let mut c = cfg_d.borrow_mut();
                    c.mcp_servers.retain(|s| s.id != sid_d);
                    let _ = c.save();
                }
                rebuild_mcp_rows(&lb_d, &sr_d, &cfg_d);
            });

            list_box.append(&row);
        }
    }
    rebuild_mcp_rows(&mcp_list_box, &mcp_status_row, &config);

    let mcp_id_row = adw::EntryRow::new();
    mcp_id_row.set_use_markup(false);
    mcp_id_row.set_title("New Server ID (e.g. filesystem, github)");
    let mcp_target_row = adw::EntryRow::new();
    mcp_target_row.set_use_markup(false);
    mcp_target_row.set_title("Command or HTTP(S) URL");
    let mcp_add_btn = gtk4::Button::with_label("Add MCP Server");
    mcp_add_btn.add_css_class("suggested-action");
    mcp_add_btn.set_valign(gtk4::Align::Center);
    mcp_target_row.add_suffix(&mcp_add_btn);

    {
        let cfg_a = config.clone();
        let id_r = mcp_id_row.clone();
        let tgt_r = mcp_target_row.clone();
        let lb_a = mcp_list_box.clone();
        let sr_a = mcp_status_row.clone();
        mcp_add_btn.connect_clicked(move |_| {
            let id = id_r.text().trim().to_string();
            let raw_target = tgt_r.text().trim().to_string();
            if id.is_empty() || raw_target.is_empty() {
                sr_a.set_subtitle("Enter both a server ID and a command or HTTP(S) URL.");
                return;
            }
            let is_http = raw_target.starts_with("http://") || raw_target.starts_with("https://");
            let server = if is_http {
                crate::mcp::McpServerConfig {
                    id: id.clone(),
                    name: id.clone(),
                    transport: crate::mcp::McpTransport::Http,
                    enabled: true,
                    url: raw_target,
                    ..Default::default()
                }
            } else {
                let mut parts = raw_target.split_whitespace();
                let cmd = parts.next().unwrap_or("").to_string();
                let args: Vec<String> = parts.map(str::to_string).collect();
                crate::mcp::McpServerConfig {
                    id: id.clone(),
                    name: id.clone(),
                    transport: crate::mcp::McpTransport::Stdio,
                    enabled: true,
                    command: cmd,
                    args,
                    ..Default::default()
                }
            };
            {
                let mut c = cfg_a.borrow_mut();
                if let Some(existing) = c.mcp_servers.iter_mut().find(|s| s.id == server.id) {
                    *existing = server;
                } else {
                    c.mcp_servers.push(server);
                }
                let _ = c.save();
            }
            id_r.set_text("");
            tgt_r.set_text("");
            rebuild_mcp_rows(&lb_a, &sr_a, &cfg_a);
        });
    }

    mcp_group.add(&mcp_status_row);
    mcp_group.add(&mcp_list_wrap);
    mcp_group.add(&mcp_id_row);
    mcp_group.add(&mcp_target_row);

    // Updates Group
    let updates_group = adw::PreferencesGroup::new();
    updates_group.set_title("Updates");
    updates_group.set_description(Some(
        "Check GitHub Releases and install new versions of all four HyprPilot binaries.",
    ));

    let version_row = adw::ActionRow::new();
    version_row.set_title(&format!("HyprPilot v{}", crate::APP_VERSION));
    version_row.set_subtitle("Checks github.com/noorulislam770/hyprpilot releases");

    let update_actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    update_actions.set_valign(gtk4::Align::Center);

    let check_btn = gtk4::Button::with_label("Check for Updates");
    check_btn.add_css_class("flat");
    check_btn.add_css_class("hypr-header-action");
    check_btn.set_tooltip_text(Some("Query GitHub Releases for a newer version"));

    let install_btn = gtk4::Button::with_label("Install Update");
    install_btn.add_css_class("suggested-action");
    install_btn.set_visible(false);

    update_actions.append(&check_btn);
    update_actions.append(&install_btn);
    version_row.add_suffix(&update_actions);

    let update_status = gtk4::Label::new(None);
    update_status.set_halign(gtk4::Align::Start);
    update_status.set_margin_top(6);
    update_status.set_wrap(true);
    update_status.set_visible(false);

    let found_update: Rc<RefCell<Option<crate::updater::UpdateInfo>>> = Rc::new(RefCell::new(None));
    let installed_bin: Rc<RefCell<Option<std::path::PathBuf>>> = Rc::new(RefCell::new(None));

    {
        let st = update_status.clone();
        let cb = check_btn.clone();
        let ib = install_btn.clone();
        let found = found_update.clone();
        check_btn.connect_clicked(move |_| {
            cb.set_sensitive(false);
            st.remove_css_class("hypr-error-banner");
            st.remove_css_class("hypr-success-banner");
            st.set_text("Checking GitHub Releases...");
            st.set_visible(true);

            let (tx, rx) = oneshot::channel();
            std::thread::spawn(move || {
                let _ = tx.send(
                    crate::updater::check_for_update_blocking().map_err(|e| format!("{e:#}")),
                );
            });
            let st_ui = st.clone();
            let cb_ui = cb.clone();
            let ib_ui = ib.clone();
            let found_ui = found.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                cb_ui.set_sensitive(true);
                let Ok(res) = rx.await else {
                    return;
                };
                match res {
                    Ok(crate::updater::UpdateCheckResult::UpdateAvailable(info)) => {
                        st_ui.remove_css_class("hypr-error-banner");
                        st_ui.add_css_class("hypr-success-banner");
                        st_ui.set_text(&format!(
                            "Update available: {} (current: v{})",
                            info.tag_name, info.current_version
                        ));
                        ib_ui.set_label(&format!("Install {}", info.tag_name));
                        ib_ui.set_visible(true);
                        ib_ui.set_sensitive(true);
                        *found_ui.borrow_mut() = Some(info);
                    }
                    Ok(crate::updater::UpdateCheckResult::UpToDate {
                        current_version,
                        latest_version,
                    }) => {
                        st_ui.remove_css_class("hypr-error-banner");
                        st_ui.add_css_class("hypr-success-banner");
                        st_ui.set_text(&format!(
                            "HyprPilot is up to date (v{current_version}, latest: v{latest_version})."
                        ));
                        ib_ui.set_visible(false);
                    }
                    Err(e) => {
                        st_ui.remove_css_class("hypr-success-banner");
                        st_ui.add_css_class("hypr-error-banner");
                        st_ui.set_text(&format!("Update check failed: {e}"));
                        cb_ui.set_label("Retry");
                    }
                }
            });
        });
    }

    {
        let st = update_status.clone();
        let cb = check_btn.clone();
        let ib = install_btn.clone();
        let found = found_update.clone();
        let installed = installed_bin.clone();
        let app_ref = app.clone();
        install_btn.connect_clicked(move |_| {
            if let Some(bin_path) = installed.borrow().clone() {
                crate::daemon::stop_running_daemon_for_upgrade();
                let _ = std::fs::remove_file(crate::storage::config::socket_path());
                let _ = std::process::Command::new(&bin_path)
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn();
                if let Some(a) = &app_ref {
                    a.quit();
                }
                return;
            }
            let Some(info) = found.borrow().clone() else {
                return;
            };
            ib.set_sensitive(false);
            cb.set_sensitive(false);
            st.remove_css_class("hypr-error-banner");
            st.remove_css_class("hypr-success-banner");
            st.set_text(&format!("Downloading {}...", info.tag_name));
            st.set_visible(true);

            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<
                Result<String, Result<crate::updater::InstallOutcome, String>>,
            >();
            std::thread::spawn(move || {
                let tx_prog = tx.clone();
                let res = crate::updater::download_and_install_blocking(&info, move |msg| {
                    let _ = tx_prog.send(Ok(msg.to_string()));
                })
                .map_err(|e| format!("{e:#}"));
                let _ = tx.send(Err(res));
            });

            let st_ui = st.clone();
            let cb_ui = cb.clone();
            let ib_ui = ib.clone();
            let installed_ui = installed.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                while let Some(msg) = rx.recv().await {
                    match msg {
                        Ok(progress) => st_ui.set_text(&progress),
                        Err(Ok(outcome)) => {
                            *installed_ui.borrow_mut() = Some(
                                outcome
                                    .install_dir
                                    .join(crate::platform::fs::binary_filename("hyprpilot")),
                            );
                            st_ui.remove_css_class("hypr-error-banner");
                            st_ui.add_css_class("hypr-success-banner");
                            st_ui.set_text(&format!(
                                "Installed v{} into {}. Click Restart Now to use the new version.",
                                outcome.installed_version,
                                outcome.install_dir.display()
                            ));
                            ib_ui.set_label("Restart Now");
                            ib_ui.set_sensitive(true);
                            cb_ui.set_sensitive(true);
                            break;
                        }
                        Err(Err(e)) => {
                            st_ui.remove_css_class("hypr-success-banner");
                            st_ui.add_css_class("hypr-error-banner");
                            st_ui.set_text(&format!("Update failed: {e}"));
                            ib_ui.set_sensitive(true);
                            cb_ui.set_sensitive(true);
                            break;
                        }
                    }
                }
            });
        });
    }

    updates_group.add(&version_row);
    updates_group.add(&update_status);

    // Privacy & Telemetry Group (strict opt-in)
    let privacy_group = adw::PreferencesGroup::new();
    privacy_group.set_title("Privacy &amp; Telemetry");
    privacy_group.set_description(Some(
        "Disabled by default. Never collects prompts, responses, file paths, hostnames, or API keys.",
    ));

    let tel_row = adw::SwitchRow::new();
    tel_row.set_title("Anonymous Usage Analytics");
    tel_row.set_subtitle(
        "Enabled by default (turn off anytime). Sends anonymous OS, model share, and bug/error counts — never prompts or keys.",
    );
    tel_row.set_active(config.borrow().telemetry_enabled);

    let tel_exp = adw::ExpanderRow::new();
    tel_exp.set_title("Telemetry Server Settings");
    tel_exp.set_subtitle(
        "Default: https://hyprpilot-telemetry.fly.dev (override or reset ID anytime)",
    );

    let tel_url_row = adw::EntryRow::new();
    tel_url_row.set_title("Telemetry Server URL (blank resets to official Fly.io server)");
    tel_url_row.set_text(&config.borrow().telemetry_endpoint);
    let cfg_tel_u = config.clone();
    tel_url_row.connect_changed(move |r| {
        cfg_tel_u.borrow_mut().telemetry_endpoint = r.text().trim().to_string();
    });

    let id_preview = |id: &str| -> String {
        if id.trim().is_empty() {
            "Generated automatically on next daemon start".to_string()
        } else {
            format!("Anonymous UUIDv4: {}", id.trim())
        }
    };
    let tel_id_row = adw::ActionRow::new();
    tel_id_row.set_use_markup(false);
    tel_id_row.set_title("Random Installation ID");
    tel_id_row.set_subtitle(&id_preview(&config.borrow().telemetry_install_id));

    let reset_id_btn = gtk4::Button::with_label("Reset ID");
    reset_id_btn.add_css_class("flat");
    reset_id_btn.set_valign(gtk4::Align::Center);
    reset_id_btn.set_tooltip_text(Some("Generate a fresh random UUIDv4 installation ID"));
    let cfg_tel_r = config.clone();
    let id_row_r = tel_id_row.clone();
    reset_id_btn.connect_clicked(move |_| {
        let mut c = cfg_tel_r.borrow_mut();
        c.telemetry_install_id = crate::telemetry::generate_uuid_v4();
        let _ = c.save();
        id_row_r.set_subtitle(&format!("Anonymous UUIDv4: {}", c.telemetry_install_id));
    });
    tel_id_row.add_suffix(&reset_id_btn);

    let cfg_tel = config.clone();
    let id_row_t = tel_id_row.clone();
    tel_row.connect_active_notify(move |r| {
        let mut c = cfg_tel.borrow_mut();
        c.telemetry_enabled = r.is_active();
        if r.is_active() {
            c.ensure_telemetry_install_id();
            id_row_t.set_subtitle(&format!("Anonymous UUIDv4: {}", c.telemetry_install_id));
        }
        let _ = c.save();
    });

    tel_exp.add_row(&tel_url_row);
    tel_exp.add_row(&tel_id_row);
    privacy_group.add(&tel_row);
    privacy_group.add(&tel_exp);

    // Phase 2: Zero-Knowledge E2EE Cross-Device Sync Group
    let sync_group = adw::PreferencesGroup::new();
    sync_group.set_title("Cloud Account &amp; E2EE Cross-Device Sync");
    sync_group.set_description(Some(
        "Optional end-to-end encrypted conversation &amp; preference sync across Linux, Windows, and macOS. Chats are encrypted locally with AES-256-GCM before upload; API keys are never uploaded.",
    ));

    let sync_status_row = adw::ActionRow::new();
    sync_status_row.set_use_markup(false);
    sync_status_row.set_title("Sync Account Status");
    let sync_status_text = |c: &AppConfig| -> String {
        if c.sync_enabled && !c.sync_username.is_empty() {
            format!(
                "Signed in as @{} (cursor {})",
                c.sync_username, c.sync_cursor
            )
        } else {
            "Not signed in (local-only mode)".to_string()
        }
    };
    sync_status_row.set_subtitle(&sync_status_text(&config.borrow()));

    let sync_user_row = adw::EntryRow::new();
    sync_user_row.set_title("Username (3-32 characters)");
    if !config.borrow().sync_username.is_empty() {
        sync_user_row.set_text(&config.borrow().sync_username);
    }

    let sync_pass_row = adw::PasswordEntryRow::new();
    sync_pass_row.set_title("Account Password (min 8 chars)");

    let sync_key_row = adw::PasswordEntryRow::new();
    sync_key_row.set_title("E2EE Sync Passphrase (defaults to account password if blank)");

    let sync_actions_row = adw::ActionRow::new();
    sync_actions_row.set_use_markup(false);
    sync_actions_row.set_title("Account & Sync Actions");
    let sync_btn_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    sync_btn_box.set_valign(gtk4::Align::Center);
    let sync_reg_btn = gtk4::Button::with_label("Create Account");
    sync_reg_btn.add_css_class("suggested-action");
    let sync_login_btn = gtk4::Button::with_label("Sign In");
    let sync_now_btn = gtk4::Button::with_label("Sync Now");
    let sync_logout_btn = gtk4::Button::with_label("Sign Out");
    sync_logout_btn.add_css_class("flat");
    sync_btn_box.append(&sync_reg_btn);
    sync_btn_box.append(&sync_login_btn);
    sync_btn_box.append(&sync_now_btn);
    sync_btn_box.append(&sync_logout_btn);
    sync_actions_row.add_suffix(&sync_btn_box);

    let spawn_sync_auth = |is_register: bool| {
        let cfg_rc = config.clone();
        let u_row = sync_user_row.clone();
        let p_row = sync_pass_row.clone();
        let k_row = sync_key_row.clone();
        let st_row = sync_status_row.clone();
        move |btn: &gtk4::Button| {
            let user = u_row.text().trim().to_string();
            let pass = p_row.text().to_string();
            let phrase = k_row.text().to_string();
            let mut cfg_snap = cfg_rc.borrow().clone();
            btn.set_sensitive(false);
            st_row.set_subtitle(if is_register {
                "Creating encrypted cloud account..."
            } else {
                "Signing in & syncing..."
            });
            let (tx, rx) = tokio::sync::oneshot::channel::<Result<(AppConfig, String), String>>();
            std::thread::spawn(move || {
                let res = (|| -> anyhow::Result<String> {
                    if is_register {
                        crate::sync::register_account_blocking(
                            &mut cfg_snap,
                            &user,
                            &pass,
                            &phrase,
                        )?;
                    } else {
                        crate::sync::login_account_blocking(&mut cfg_snap, &user, &pass, &phrase)?;
                    }
                    let db = crate::storage::db::HistoryDb::open_default()?;
                    let rep = crate::sync::sync_now_blocking(&db, &mut cfg_snap)?;
                    Ok(format!(
                        "Signed in as @{} — synced ({} pushed, {} pulled)",
                        cfg_snap.sync_username, rep.pushed, rep.pulled
                    ))
                })();
                let _ = tx.send(match res {
                    Ok(msg) => Ok((cfg_snap, msg)),
                    Err(e) => Err(format!("{e}")),
                });
            });
            let btn_ui = btn.clone();
            let st_ui = st_row.clone();
            let cfg_ui = cfg_rc.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                btn_ui.set_sensitive(true);
                if let Ok(res) = rx.await {
                    match res {
                        Ok((new_cfg, msg)) => {
                            *cfg_ui.borrow_mut() = new_cfg;
                            st_ui.set_subtitle(&msg);
                        }
                        Err(e) => st_ui.set_subtitle(&format!("Error: {e}")),
                    }
                }
            });
        }
    };
    sync_reg_btn.connect_clicked(spawn_sync_auth(true));
    sync_login_btn.connect_clicked(spawn_sync_auth(false));

    {
        let cfg_rc = config.clone();
        let st_row = sync_status_row.clone();
        sync_now_btn.connect_clicked(move |btn| {
            let mut cfg_snap = cfg_rc.borrow().clone();
            btn.set_sensitive(false);
            st_row.set_subtitle("Syncing encrypted chats & preferences...");
            let (tx, rx) = tokio::sync::oneshot::channel::<Result<(AppConfig, String), String>>();
            std::thread::spawn(move || {
                let res = crate::storage::db::HistoryDb::open_default()
                    .and_then(|db| crate::sync::sync_now_blocking(&db, &mut cfg_snap));
                let _ = tx.send(match res {
                    Ok(rep) => Ok((
                        cfg_snap,
                        format!(
                            "Synced at cursor {} ({} pushed, {} pulled)",
                            rep.server_ts, rep.pushed, rep.pulled
                        ),
                    )),
                    Err(e) => Err(format!("{e}")),
                });
            });
            let btn_ui = btn.clone();
            let st_ui = st_row.clone();
            let cfg_ui = cfg_rc.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                btn_ui.set_sensitive(true);
                if let Ok(res) = rx.await {
                    match res {
                        Ok((new_cfg, msg)) => {
                            *cfg_ui.borrow_mut() = new_cfg;
                            st_ui.set_subtitle(&msg);
                        }
                        Err(e) => st_ui.set_subtitle(&format!("Sync error: {e}")),
                    }
                }
            });
        });
    }

    {
        let cfg_rc = config.clone();
        let st_row = sync_status_row.clone();
        sync_logout_btn.connect_clicked(move |_| {
            let mut cfg = cfg_rc.borrow_mut();
            let _ = crate::sync::logout_account_blocking(&mut cfg);
            st_row.set_subtitle("Signed out (local-only mode)");
        });
    }

    sync_group.add(&sync_status_row);
    sync_group.add(&sync_user_row);
    sync_group.add(&sync_pass_row);
    sync_group.add(&sync_key_row);
    sync_group.add(&sync_actions_row);

    if on_hyprland {
        page.add(&hypr_group);
    } else {
        let desktop_group = adw::PreferencesGroup::new();
        desktop_group.set_title("Desktop Integration");
        desktop_group.set_description(Some(&format!(
            "Detected environment: {}. Bind system shortcuts to `hyprpilot-toggle` (GUI) or `hyprpilot-toggle --tui` (TUI).",
            crate::platform::desktop::desktop_label()
        )));
        let info_row = adw::ActionRow::new();
        info_row.set_use_markup(false);
        info_row.set_title("Global Toggle Commands");
        info_row.set_subtitle("GUI: hyprpilot-toggle   |   TUI: hyprpilot-toggle --tui");
        desktop_group.add(&info_row);
        page.add(&desktop_group);
    }
    page.add(&behavior_group);
    page.add(&mcp_group);
    page.add(&updates_group);
    page.add(&privacy_group);
    page.add(&sync_group);
    (page, recorded_cb)
}

fn build_providers_page(
    config: Rc<RefCell<AppConfig>>,
    runtime: Rc<Runtime>,
    on_saved: Rc<dyn Fn(&AppConfig)>,
) -> (adw::PreferencesPage, Rc<dyn Fn()>) {
    let page = adw::PreferencesPage::new();
    page.set_title("Native AI & Tokens");
    page.set_icon_name(Some("hp-server-symbolic"));

    let guide_group = adw::PreferencesGroup::new();
    guide_group.set_title("Provider Key Links &amp; Web Sign-In");
    let guide_expander = adw::ExpanderRow::new();
    guide_expander.set_title("Where to generate API keys (or use Web Portals for Chrome login)");
    guide_expander
        .set_subtitle("Web logins use Web Portals (Ctrl+2); Native Chat uses API keys or Ollama");
    let key_sources: &[(&str, &str, &str)] = &[
        (
            "Google Gemini",
            "Free tier available — Google AI Studio",
            "https://aistudio.google.com/apikey",
        ),
        (
            "Groq",
            "Fast inference + free tier",
            "https://console.groq.com/keys",
        ),
        (
            "OpenRouter",
            "Includes :free community models",
            "https://openrouter.ai/keys",
        ),
        (
            "OpenAI Platform",
            "API keys for GPT models",
            "https://platform.openai.com/api-keys",
        ),
        (
            "Anthropic Console",
            "API keys for Claude models",
            "https://console.anthropic.com",
        ),
        (
            "DeepSeek Platform",
            "DeepSeek chat &amp; reasoner API",
            "https://platform.deepseek.com/api_keys",
        ),
    ];
    for &(title, sub, url) in key_sources {
        let row = adw::ActionRow::new();
        row.set_title(title);
        row.set_subtitle(sub);
        let open_btn = gtk4::Button::with_label("Open ↗");
        open_btn.add_css_class("flat");
        open_btn.add_css_class("code-preview-btn");
        open_btn.set_valign(gtk4::Align::Center);
        open_btn.set_tooltip_text(Some(&format!("Open {url} in browser")));
        let target = url.to_string();
        open_btn.connect_clicked(move |_| crate::ui::open_uri_external(&target));
        row.add_suffix(&open_btn);
        guide_expander.add_row(&row);
    }
    guide_group.add(&guide_expander);

    let group = adw::PreferencesGroup::new();
    group.set_title("API Keys &amp; Bearer Token Profiles");
    group.set_description(Some(
        "Configure API keys, Ollama local endpoints, or custom Bearer tokens &amp; headers.",
    ));

    let provider_names: Vec<String> = config
        .borrow()
        .providers
        .iter()
        .map(|p| p.name.clone())
        .collect();
    let name_refs: Vec<&str> = provider_names.iter().map(|s| s.as_str()).collect();

    let pills_flow = gtk4::FlowBox::new();
    pills_flow.set_selection_mode(gtk4::SelectionMode::None);
    pills_flow.set_row_spacing(6);
    pills_flow.set_column_spacing(6);
    pills_flow.set_max_children_per_line(8);
    pills_flow.set_margin_start(12);
    pills_flow.set_margin_end(12);
    pills_flow.set_margin_top(10);
    pills_flow.set_margin_bottom(10);
    let pills_row = adw::PreferencesRow::new();
    pills_row.set_activatable(false);
    pills_row.set_child(Some(&pills_flow));

    let selector = adw::ComboRow::new();
    selector.set_title("Provider Profile");
    selector.set_model(Some(&gtk4::StringList::new(&name_refs)));

    let auth_row = adw::ComboRow::new();
    auth_row.set_title("Authentication Mode");
    auth_row.set_model(Some(&gtk4::StringList::new(&[
        "API Key",
        "Bearer Token",
        "Custom Headers Only",
        "None (Local)",
    ])));

    let test_btn = gtk4::Button::with_label("Test");
    test_btn.add_css_class("hypr-secondary-btn");
    test_btn.set_valign(gtk4::Align::Center);
    test_btn.set_tooltip_text(Some("Test API key & endpoint latency"));

    let token_row = adw::PasswordEntryRow::new();
    token_row.set_title("API Key / Pasted Token");
    token_row.add_suffix(&test_btn);

    let base_url_row = adw::EntryRow::new();
    base_url_row.set_title("Base URL");

    let model_combo = adw::ComboRow::new();
    model_combo.set_title("Available Models (lightweight first)");

    let fetch_btn = gtk4::Button::with_label("Fetch Models");
    fetch_btn.set_valign(gtk4::Align::Center);
    fetch_btn.set_tooltip_text(Some("Fetch available models from this provider"));
    model_combo.add_suffix(&fetch_btn);

    let model_row = adw::EntryRow::new();
    model_row.set_title("Selected / Custom Model ID");

    let headers_row = adw::EntryRow::new();
    headers_row.set_title("Extra Headers (comma-sep Key:Value)");

    let del_prof_btn = gtk4::Button::from_icon_name("hp-trash-symbolic");
    del_prof_btn.add_css_class("flat");
    del_prof_btn.set_valign(gtk4::Align::Center);
    del_prof_btn.set_tooltip_text(Some("Delete selected provider profile"));
    let save_btn = gtk4::Button::with_label("Save & Activate");
    save_btn.add_css_class("suggested-action");
    save_btn.set_valign(gtk4::Align::Center);
    save_btn.set_tooltip_text(Some("Save provider settings and fetch models"));
    let save_actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    save_actions.append(&del_prof_btn);
    save_actions.append(&save_btn);
    let save_row = adw::ActionRow::new();
    save_row.set_title("Save credentials &amp; auto-fetch models");
    save_row.add_suffix(&save_actions);

    let saved_lbl = gtk4::Label::new(None);
    saved_lbl.add_css_class("dim-label");
    saved_lbl.set_halign(gtk4::Align::Start);
    saved_lbl.set_wrap(true);
    saved_lbl.set_margin_top(6);
    saved_lbl.set_visible(false);

    let syncing = Rc::new(Cell::new(false));
    let pill_btns: Rc<RefCell<Vec<gtk4::ToggleButton>>> = Rc::new(RefCell::new(Vec::new()));
    let rebuild_pills: Rc<dyn Fn(usize)> = {
        let pills_flow = pills_flow.clone();
        let pill_btns = pill_btns.clone();
        let selector_pill = selector.clone();
        let syncing_pill = syncing.clone();
        let cfg_pill = config.clone();
        Rc::new(move |selected_idx: usize| {
            while let Some(child) = pills_flow.first_child() {
                pills_flow.remove(&child);
            }
            let (entries, active_id) = {
                let c = cfg_pill.borrow();
                let list: Vec<(String, String, bool)> = c
                    .providers
                    .iter()
                    .map(|p| (p.id.clone(), p.name.clone(), p.is_configured()))
                    .collect();
                (list, c.active_provider_id.clone())
            };
            let mut btns = Vec::with_capacity(entries.len());
            for (idx, (pid, name, configured)) in entries.into_iter().enumerate() {
                let is_active = pid == active_id;
                let label = match (is_active, configured) {
                    (true, true) => format!("● {name} ✓"),
                    (true, false) => format!("● {name}"),
                    (false, true) => format!("{name} ✓"),
                    (false, false) => name.clone(),
                };
                let pill = gtk4::ToggleButton::with_label(&label);
                pill.add_css_class("hypr-provider-pill");
                pill.set_tooltip_text(Some(match (is_active, configured) {
                    (true, true) => "Active provider (configured)",
                    (true, false) => "Active provider (needs key/config)",
                    (false, true) => "Configured provider",
                    (false, false) => "Not yet configured",
                }));
                pill.set_active(idx == selected_idx);
                let sel_c = selector_pill.clone();
                let sync_c = syncing_pill.clone();
                pill.connect_toggled(move |_| {
                    if sync_c.get() {
                        return;
                    }
                    sel_c.set_selected(idx as u32);
                });
                pills_flow.insert(&pill, -1);
                btns.push(pill);
            }
            *pill_btns.borrow_mut() = btns;
        })
    };
    let fetched_models: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));

    let update_model_combo = {
        let model_combo = model_combo.clone();
        let fetched_models = fetched_models.clone();
        let syncing = syncing.clone();
        move |models: &[String], current_model: &str| {
            let mut list: Vec<String> = models.to_vec();
            if list.is_empty() && !current_model.trim().is_empty() {
                list.push(current_model.trim().to_string());
            } else if !current_model.trim().is_empty()
                && !list.iter().any(|m| m == current_model.trim())
            {
                list.push(current_model.trim().to_string());
            }
            let selected = list
                .iter()
                .position(|m| m == current_model.trim())
                .unwrap_or(0);
            let refs: Vec<&str> = list.iter().map(|s| s.as_str()).collect();
            *fetched_models.borrow_mut() = list.clone();
            syncing.set(true);
            model_combo.set_model(Some(&gtk4::StringList::new(&refs)));
            if !refs.is_empty() {
                model_combo.set_selected(selected as u32);
            }
            syncing.set(false);
        }
    };

    let populate = {
        let cfg = config.clone();
        let auth_row = auth_row.clone();
        let token_row = token_row.clone();
        let base_url_row = base_url_row.clone();
        let model_row = model_row.clone();
        let headers_row = headers_row.clone();
        let del_ref = del_prof_btn.clone();
        let update_model_combo = update_model_combo.clone();
        move |idx: usize| {
            let (snapshot, total) = {
                let c = cfg.borrow();
                (c.providers.get(idx).cloned(), c.providers.len())
            };
            del_ref.set_sensitive(total > 1);
            if let Some(p) = snapshot {
                auth_row.set_selected(auth_to_idx(&p.auth_mode));
                token_row.set_text(&p.token);
                base_url_row.set_text(&p.base_url);
                model_row.set_text(&p.model);
                let hdrs = p
                    .extra_headers
                    .iter()
                    .map(|(k, v)| format!("{k}:{v}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                headers_row.set_text(&hdrs);
                update_model_combo(&p.available_models, &p.model);
            }
        }
    };

    let active_idx = config
        .borrow()
        .providers
        .iter()
        .position(|p| p.id == config.borrow().active_provider_id)
        .unwrap_or(0);
    selector.set_selected(active_idx as u32);
    rebuild_pills(active_idx);
    populate(active_idx);

    {
        let syncing_sel = syncing.clone();
        let fetched_sel = fetched_models.clone();
        let mod_row_sel = model_row.clone();
        model_combo.connect_selected_notify(move |c| {
            if syncing_sel.get() {
                return;
            }
            let idx = c.selected() as usize;
            if let Some(m) = fetched_sel.borrow().get(idx).cloned() {
                mod_row_sel.set_text(&m);
            }
        });
    }

    let pop_clone = populate.clone();
    let syncing_prov_sel = syncing.clone();
    let lbl_switch = saved_lbl.clone();
    let pill_btns_sel = pill_btns.clone();
    selector.connect_selected_notify(move |s| {
        if syncing_prov_sel.get() {
            return;
        }
        let idx = s.selected() as usize;
        syncing_prov_sel.set(true);
        for (i, pill) in pill_btns_sel.borrow().iter().enumerate() {
            pill.set_active(i == idx);
        }
        syncing_prov_sel.set(false);
        lbl_switch.set_text("");
        lbl_switch.set_visible(false);
        pop_clone(idx);
    });

    let on_saved_tf = on_saved.clone();
    let trigger_fetch = {
        let cfg_fetch = config.clone();
        let sel_ref = selector.clone();
        let auth_ref = auth_row.clone();
        let tok_ref = token_row.clone();
        let url_ref = base_url_row.clone();
        let hdr_ref = headers_row.clone();
        let mod_ref = model_row.clone();
        let lbl_ref = saved_lbl.clone();
        let fetch_btn_ref = fetch_btn.clone();
        let update_combo = update_model_combo.clone();
        let rt = runtime.clone();
        let http = reqwest::Client::new();
        move || {
            let idx = sel_ref.selected() as usize;
            let profile_opt = {
                let mut cfg = cfg_fetch.borrow_mut();
                if let Some(p) = cfg.providers.get_mut(idx) {
                    p.auth_mode = idx_to_auth(auth_ref.selected());
                    p.token = tok_ref.text().trim().to_string();
                    p.base_url = url_ref.text().trim().to_string();
                    p.extra_headers = parse_headers(&hdr_ref.text());
                    Some(p.clone())
                } else {
                    None
                }
            };
            let Some(profile) = profile_opt else { return };
            fetch_btn_ref.set_sensitive(false);
            lbl_ref.remove_css_class("hypr-error-banner");
            lbl_ref.remove_css_class("hypr-success-banner");
            lbl_ref.set_text(&format!(
                "Fetching available models from {}...",
                profile.name
            ));
            lbl_ref.set_visible(true);

            let (tx, rx) = oneshot::channel();
            let client = http.clone();
            let prof_for_req = profile.clone();
            rt.spawn(async move {
                let res = fetch_available_models(&client, &prof_for_req).await;
                let _ = tx.send(res);
            });

            let cfg_done = cfg_fetch.clone();
            let lbl_done = lbl_ref.clone();
            let mod_done = mod_ref.clone();
            let btn_done = fetch_btn_ref.clone();
            let upd_done = update_combo.clone();
            let sel_done = sel_ref.clone();
            let on_saved_fetch = on_saved_tf.clone();
            let target_id = profile.id.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                if let Ok(res) = rx.await {
                    match res {
                        Ok(fetched) => {
                            let count = fetched.models.len();
                            let chosen = fetched.recommended.clone().unwrap_or_default();
                            let (final_model, snap_cfg) = {
                                let mut cfg = cfg_done.borrow_mut();
                                let mut kept_model = String::new();
                                if let Some(p) =
                                    cfg.providers.iter_mut().find(|p| p.id == target_id)
                                {
                                    p.available_models = fetched.models.clone();
                                    let existing_valid = !p.model.trim().is_empty()
                                        && fetched.models.iter().any(|m| m == p.model.trim());
                                    if !existing_valid && !chosen.is_empty() {
                                        p.model = chosen.clone();
                                    }
                                    kept_model = p.model.clone();
                                    let _ = cfg.save();
                                }
                                (kept_model, cfg.clone())
                            };
                            let cur_idx = sel_done.selected() as usize;
                            let is_still_selected = snap_cfg
                                .providers
                                .get(cur_idx)
                                .is_some_and(|p| p.id == target_id);
                            if is_still_selected {
                                mod_done.set_text(&final_model);
                                upd_done(&fetched.models, &final_model);
                            }
                            lbl_done.remove_css_class("hypr-error-banner");
                            lbl_done.add_css_class("hypr-success-banner");
                            lbl_done.set_text(&format!(
                                "Fetched {count} models — active model: {final_model}"
                            ));
                            lbl_done.set_visible(true);
                            on_saved_fetch(&snap_cfg);
                        }
                        Err(e) => {
                            lbl_done.remove_css_class("hypr-success-banner");
                            lbl_done.add_css_class("hypr-error-banner");
                            lbl_done.set_text(&format!("Model fetch failed: {e:#}"));
                            lbl_done.set_visible(true);
                        }
                    }
                }
                btn_done.set_sensitive(true);
            });
        }
    };

    {
        let tf = trigger_fetch.clone();
        fetch_btn.connect_clicked(move |_| tf());
    }

    let flush_provider_edits: Rc<dyn Fn()> = {
        let cfg_fl = config.clone();
        let sel_fl = selector.clone();
        let auth_fl = auth_row.clone();
        let tok_fl = token_row.clone();
        let url_fl = base_url_row.clone();
        let mod_fl = model_row.clone();
        let hdr_fl = headers_row.clone();
        Rc::new(move || {
            let idx = sel_fl.selected() as usize;
            let mut cfg = cfg_fl.borrow_mut();
            let mut changed = false;
            if let Some(p) = cfg.providers.get_mut(idx) {
                let auth_mode = idx_to_auth(auth_fl.selected());
                let token = tok_fl.text().trim().to_string();
                let base_url = url_fl.text().trim().to_string();
                let model = mod_fl.text().trim().to_string();
                let headers = parse_headers(&hdr_fl.text());
                if p.auth_mode != auth_mode
                    || p.token != token
                    || p.base_url != base_url
                    || (!model.is_empty() && p.model != model)
                    || p.extra_headers != headers
                {
                    p.auth_mode = auth_mode;
                    p.token = token;
                    p.base_url = base_url;
                    if !model.is_empty() {
                        p.model = model;
                    }
                    p.extra_headers = headers;
                    changed = true;
                }
            }
            if changed {
                let _ = cfg.save();
            }
        })
    };

    {
        let cfg_test = config.clone();
        let sel_test = selector.clone();
        let auth_test = auth_row.clone();
        let tok_test = token_row.clone();
        let url_test = base_url_row.clone();
        let hdr_test = headers_row.clone();
        let lbl_test = saved_lbl.clone();
        let rt_test = runtime.clone();
        let btn_test = test_btn.clone();
        let flush_test = flush_provider_edits.clone();
        test_btn.connect_clicked(move |_| {
            flush_test();
            let idx = sel_test.selected() as usize;
            let Some(mut profile) = cfg_test.borrow().providers.get(idx).cloned() else {
                return;
            };
            profile.auth_mode = idx_to_auth(auth_test.selected());
            profile.token = tok_test.text().trim().to_string();
            profile.base_url = url_test.text().trim().to_string();
            profile.extra_headers = parse_headers(&hdr_test.text());
            btn_test.set_sensitive(false);
            lbl_test.remove_css_class("hypr-error-banner");
            lbl_test.remove_css_class("hypr-success-banner");
            lbl_test.set_text(&format!("Testing {}...", profile.name));
            lbl_test.set_visible(true);
            let (tx, rx) = oneshot::channel();
            let started = std::time::Instant::now();
            rt_test.spawn(async move {
                let client = reqwest::Client::builder()
                    .connect_timeout(std::time::Duration::from_secs(10))
                    .timeout(std::time::Duration::from_secs(20))
                    .build()
                    .unwrap_or_default();
                let res = fetch_available_models(&client, &profile).await;
                let _ = tx.send((res, started.elapsed().as_millis()));
            });
            let lbl_done = lbl_test.clone();
            let btn_done = btn_test.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                if let Ok((res, ms)) = rx.await {
                    match res {
                        Ok(fetched) => {
                            lbl_done.remove_css_class("hypr-error-banner");
                            lbl_done.add_css_class("hypr-success-banner");
                            lbl_done.set_text(&format!(
                                "Connected ({} models, {} ms)",
                                fetched.models.len(),
                                ms
                            ));
                            lbl_done.set_visible(true);
                        }
                        Err(e) => {
                            lbl_done.remove_css_class("hypr-success-banner");
                            lbl_done.add_css_class("hypr-error-banner");
                            lbl_done.set_text(&format!("Connection failed ({ms} ms): {e}"));
                            lbl_done.set_visible(true);
                        }
                    }
                }
                btn_done.set_sensitive(true);
            });
        });
    }

    {
        let cfg_del = config.clone();
        let sel_del = selector.clone();
        let pop_del = populate.clone();
        let lbl_del = saved_lbl.clone();
        let sync_del = syncing.clone();
        let rebuild_del = rebuild_pills.clone();
        let on_saved_del = on_saved.clone();
        let anchor = del_prof_btn.clone();
        del_prof_btn.connect_clicked(move |_| {
            let idx = sel_del.selected() as usize;
            let target_name = {
                let cfg = cfg_del.borrow();
                if cfg.providers.len() <= 1 || idx >= cfg.providers.len() {
                    return;
                }
                cfg.providers[idx].name.clone()
            };
            let dialog = adw::AlertDialog::builder()
                .heading("Delete provider profile?")
                .body(format!(
                    "Remove \"{target_name}\" and its stored credentials from config.toml?"
                ))
                .build();
            dialog.add_response("cancel", "Cancel");
            dialog.add_response("delete", "Delete");
            dialog.set_response_appearance("delete", adw::ResponseAppearance::Destructive);
            dialog.set_default_response(Some("cancel"));
            dialog.set_close_response("cancel");

            let cfg_c = cfg_del.clone();
            let sel_c = sel_del.clone();
            let pop_c = pop_del.clone();
            let lbl_c = lbl_del.clone();
            let sync_c = sync_del.clone();
            let rebuild_c = rebuild_del.clone();
            let on_saved_c = on_saved_del.clone();
            dialog.connect_response(None, move |_, resp| {
                if resp != "delete" {
                    return;
                }
                let (removed_name, names, new_idx, snap_cfg) = {
                    let mut cfg = cfg_c.borrow_mut();
                    if cfg.providers.len() <= 1 || idx >= cfg.providers.len() {
                        return;
                    }
                    let removed = cfg.providers.remove(idx);
                    if cfg.active_provider_id == removed.id {
                        cfg.active_provider_id = cfg.providers[0].id.clone();
                    }
                    let _ = cfg.save();
                    let names: Vec<String> = cfg.providers.iter().map(|p| p.name.clone()).collect();
                    let next = idx.min(cfg.providers.len().saturating_sub(1));
                    (removed.name, names, next, cfg.clone())
                };
                let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
                sync_c.set(true);
                sel_c.set_model(Some(&gtk4::StringList::new(&refs)));
                sel_c.set_selected(new_idx as u32);
                sync_c.set(false);
                rebuild_c(new_idx);
                pop_c(new_idx);
                lbl_c.remove_css_class("hypr-error-banner");
                lbl_c.add_css_class("hypr-success-banner");
                lbl_c.set_text(&format!("Removed provider '{removed_name}'"));
                lbl_c.set_visible(true);
                on_saved_c(&snap_cfg);
            });
            dialog.present(Some(&anchor));
        });
    }

    let cfg_save = config.clone();
    let sel_ref = selector.clone();
    let auth_ref = auth_row.clone();
    let tok_ref = token_row.clone();
    let url_ref = base_url_row.clone();
    let mod_ref = model_row.clone();
    let hdr_ref = headers_row.clone();
    let lbl_ref = saved_lbl.clone();
    let tf_on_save = trigger_fetch;
    let on_saved_btn = on_saved.clone();
    let rebuild_save = rebuild_pills.clone();
    save_btn.connect_clicked(move |_| {
        let idx = sel_ref.selected() as usize;
        let saved_info = {
            let mut cfg = cfg_save.borrow_mut();
            let info = if let Some(p) = cfg.providers.get_mut(idx) {
                p.auth_mode = idx_to_auth(auth_ref.selected());
                p.token = tok_ref.text().trim().to_string();
                p.base_url = url_ref.text().trim().to_string();
                p.model = mod_ref.text().trim().to_string();
                p.extra_headers = parse_headers(&hdr_ref.text());
                let should_fetch = p.available_models.is_empty()
                    && (!p.token.is_empty() || !p.auth_mode.requires_token());
                Some((p.id.clone(), p.name.clone(), should_fetch))
            } else {
                None
            };
            if let Some((ref id, _, _)) = info {
                cfg.active_provider_id = id.clone();
                let _ = cfg.save();
            }
            info.map(|(id, name, sf)| (id, name, sf, cfg.clone()))
        };
        if let Some((_, name, should_fetch, snap_cfg)) = saved_info {
            rebuild_save(idx);
            lbl_ref.remove_css_class("hypr-error-banner");
            lbl_ref.add_css_class("hypr-success-banner");
            lbl_ref.set_text(&format!("Saved & activated {name}"));
            lbl_ref.set_visible(true);
            on_saved_btn(&snap_cfg);
            if should_fetch {
                tf_on_save();
            }
        }
    });

    // Quick add custom profile
    let add_group = adw::PreferencesGroup::new();
    let custom_name = adw::EntryRow::new();
    custom_name.set_title("Display Name");
    let custom_kind = adw::ComboRow::new();
    custom_kind.set_title("API Protocol");
    custom_kind.set_model(Some(&gtk4::StringList::new(&[
        "OpenAI-compatible",
        "Anthropic",
        "Gemini",
    ])));
    let custom_url = adw::EntryRow::new();
    custom_url.set_title("Base URL");
    let custom_model = adw::EntryRow::new();
    custom_model.set_title("Model ID");
    let add_btn = gtk4::Button::with_label("Add Provider");
    add_btn.set_valign(gtk4::Align::Center);
    add_btn.set_tooltip_text(Some("Create and select this custom provider profile"));
    let add_row = adw::ActionRow::new();
    add_row.set_title("Create custom provider profile");
    add_row.add_suffix(&add_btn);

    let cfg_add = config.clone();
    let cn = custom_name.clone();
    let ck = custom_kind.clone();
    let cu = custom_url.clone();
    let cm = custom_model.clone();
    let lbl_add = saved_lbl.clone();
    let sel_add = selector.clone();
    let pop_add = populate;
    let sync_add = syncing;
    let rebuild_add = rebuild_pills;
    let on_saved_add = on_saved;
    add_btn.connect_clicked(move |_| {
        let name = cn.text().trim().to_string();
        let url = cu.text().trim().to_string();
        let model = cm.text().trim().to_string();
        if name.is_empty() || url.is_empty() {
            lbl_add.remove_css_class("hypr-success-banner");
            lbl_add.add_css_class("hypr-error-banner");
            lbl_add.set_text("Enter both a Display Name and Base URL.");
            lbl_add.set_visible(true);
            return;
        }
        let kind = match ck.selected() {
            1 => ProviderKind::Anthropic,
            2 => ProviderKind::Gemini,
            _ => ProviderKind::OpenAiCompatible,
        };
        let auth_mode = match kind {
            ProviderKind::Anthropic | ProviderKind::Gemini => AuthMode::ApiKey,
            ProviderKind::OpenAiCompatible => AuthMode::BearerToken,
        };
        let base_id = {
            let raw: String = name
                .to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            if raw.trim_matches('_').is_empty() {
                "custom_provider".to_string()
            } else {
                raw
            }
        };
        let (names, new_idx, snap_cfg) = {
            let mut cfg = cfg_add.borrow_mut();
            let mut id = base_id.clone();
            let mut suffix = 2usize;
            while cfg.providers.iter().any(|p| p.id == id) {
                id = format!("{base_id}_{suffix}");
                suffix += 1;
            }
            cfg.providers.push(ProviderProfile {
                id,
                name: name.clone(),
                kind,
                auth_mode,
                base_url: url,
                model: if model.is_empty() {
                    "default".into()
                } else {
                    model
                },
                available_models: Vec::new(),
                token: String::new(),
                extra_headers: BTreeMap::new(),
                max_output_tokens: None,
            });
            let _ = cfg.save();
            let names: Vec<String> = cfg.providers.iter().map(|p| p.name.clone()).collect();
            let new_idx = cfg.providers.len().saturating_sub(1);
            (names, new_idx, cfg.clone())
        };
        let refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        sync_add.set(true);
        sel_add.set_model(Some(&gtk4::StringList::new(&refs)));
        sel_add.set_selected(new_idx as u32);
        sync_add.set(false);
        rebuild_add(new_idx);
        pop_add(new_idx);
        cn.set_text("");
        cu.set_text("");
        cm.set_text("");
        lbl_add.remove_css_class("hypr-error-banner");
        lbl_add.add_css_class("hypr-success-banner");
        lbl_add.set_text(&format!(
            "Added '{name}'. Enter its API key above and click Save & Activate."
        ));
        lbl_add.set_visible(true);
        on_saved_add(&snap_cfg);
    });

    group.add(&pills_row);
    group.add(&selector);
    group.add(&auth_row);
    group.add(&token_row);
    group.add(&base_url_row);
    group.add(&model_combo);
    group.add(&model_row);
    group.add(&headers_row);
    group.add(&save_row);
    group.add(&saved_lbl);

    let add_expander = adw::ExpanderRow::new();
    add_expander.set_title("Add Custom Provider");
    add_expander.set_subtitle(
        "Connect a self-hosted gateway, OpenAI-compatible, Anthropic, or Gemini endpoint",
    );
    add_expander.set_expanded(false);
    add_expander.add_row(&custom_name);
    add_expander.add_row(&custom_kind);
    add_expander.add_row(&custom_url);
    add_expander.add_row(&custom_model);
    add_expander.add_row(&add_row);
    add_group.add(&add_expander);

    page.add(&group);
    page.add(&add_group);
    page.add(&guide_group);
    (page, flush_provider_edits)
}

fn build_portals_page(
    config: Rc<RefCell<AppConfig>>,
    on_saved: Rc<dyn Fn(&AppConfig)>,
) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();
    page.set_title("Web Portals");
    page.set_icon_name(Some("hp-globe-symbolic"));

    let list_group = adw::PreferencesGroup::new();
    list_group.set_title("Configured AI Web Portals");
    let webdata_path = crate::storage::config::data_dir().join("webdata");
    list_group.set_description(Some(&format!(
        "Sign in once inside each Web Portal tab; cookies stay saved in {}.",
        webdata_path.display()
    )));

    let add_portal_row = |portal: &PortalEntry,
                          grp: &adw::PreferencesGroup,
                          cfg_rc: &Rc<RefCell<AppConfig>>,
                          on_chg: &Rc<dyn Fn(&AppConfig)>| {
        let row = adw::ActionRow::new();
        row.set_use_markup(false);
        row.set_title(&portal.name);
        row.set_subtitle(&portal.url);
        let rm_btn = gtk4::Button::from_icon_name("hp-trash-symbolic");
        rm_btn.set_valign(gtk4::Align::Center);
        rm_btn.add_css_class("flat");
        rm_btn.set_tooltip_text(Some(&format!("Remove Web Portal {}", portal.name)));
        let pid = portal.id.clone();
        let cfg_rm = cfg_rc.clone();
        let row_ref = row.clone();
        let grp_ref = grp.clone();
        let on_chg_rm = on_chg.clone();
        rm_btn.connect_clicked(move |_| {
            let snap_opt = {
                let mut cfg = cfg_rm.borrow_mut();
                if cfg.portals.len() > 1 {
                    cfg.portals.retain(|p| p.id != pid);
                    let _ = cfg.save();
                    Some(cfg.clone())
                } else {
                    None
                }
            };
            if let Some(snap_cfg) = snap_opt {
                grp_ref.remove(&row_ref);
                on_chg_rm(&snap_cfg);
            }
        });
        row.add_suffix(&rm_btn);
        grp.add(&row);
    };

    let portals = config.borrow().portals.clone();
    for portal in &portals {
        add_portal_row(portal, &list_group, &config, &on_saved);
    }

    let add_group = adw::PreferencesGroup::new();
    add_group.set_title("Add Custom AI Web Portal");
    let p_name = adw::EntryRow::new();
    p_name.set_title("Portal Name (e.g. Perplexity)");
    let p_url = adw::EntryRow::new();
    p_url.set_title("URL (e.g. https://www.perplexity.ai)");

    let add_btn = gtk4::Button::with_label("Add Portal");
    add_btn.add_css_class("suggested-action");
    add_btn.set_valign(gtk4::Align::Center);
    add_btn.set_tooltip_text(Some("Add this custom Web Portal tab"));
    let add_row = adw::ActionRow::new();
    add_row.set_title("Add to Web Portals bar");
    add_row.add_suffix(&add_btn);

    let portal_status_lbl = gtk4::Label::new(None);
    portal_status_lbl.set_halign(gtk4::Align::Start);
    portal_status_lbl.set_margin_top(6);
    portal_status_lbl.set_wrap(true);
    portal_status_lbl.set_visible(false);

    let cfg_add = config.clone();
    let pn = p_name.clone();
    let pu = p_url.clone();
    let grp_add = list_group.clone();
    let st_add = portal_status_lbl.clone();
    let on_saved_portal = on_saved;
    add_btn.connect_clicked(move |_| {
        let name = pn.text().trim().to_string();
        let raw_url = pu.text().trim().to_string();
        if name.is_empty() || raw_url.is_empty() {
            st_add.remove_css_class("hypr-success-banner");
            st_add.add_css_class("hypr-error-banner");
            st_add.set_text("Enter both a Portal Name and a URL.");
            st_add.set_visible(true);
            return;
        }
        let normalized_url = normalize_portal_url(&raw_url);
        let Some(url) = normalized_url else {
            st_add.remove_css_class("hypr-success-banner");
            st_add.add_css_class("hypr-error-banner");
            st_add.set_text("Invalid portal URL — use an http:// or https:// web address.");
            st_add.set_visible(true);
            return;
        };
        let base_id = {
            let raw: String = name
                .to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect();
            if raw.trim_matches('-').is_empty() {
                "portal".to_string()
            } else {
                raw
            }
        };
        let (entry, snap_cfg) = {
            let mut cfg = cfg_add.borrow_mut();
            let mut id = base_id.clone();
            let mut suffix = 2usize;
            while cfg.portals.iter().any(|p| p.id == id) {
                id = format!("{base_id}-{suffix}");
                suffix += 1;
            }
            let entry = PortalEntry {
                id,
                name: name.clone(),
                url: url.clone(),
            };
            cfg.portals.push(entry.clone());
            let _ = cfg.save();
            (entry, cfg.clone())
        };
        add_portal_row(&entry, &grp_add, &cfg_add, &on_saved_portal);
        on_saved_portal(&snap_cfg);
        pn.set_text("");
        pu.set_text("");
        st_add.remove_css_class("hypr-error-banner");
        st_add.add_css_class("hypr-success-banner");
        st_add.set_text(&format!("Added portal '{name}' ({url})."));
        st_add.set_visible(true);
    });

    add_group.add(&p_name);
    add_group.add(&p_url);
    add_group.add(&add_row);
    add_group.add(&portal_status_lbl);

    let data_group = adw::PreferencesGroup::new();
    data_group.set_title("Session Storage &amp; Cookies");
    let clear_row = adw::ActionRow::new();
    clear_row.set_use_markup(false);
    clear_row.set_title("Clear Portal Cookies & Cache");
    clear_row.set_subtitle("Sign out of embedded portals and remove cached site data");
    let clear_btn = gtk4::Button::with_label("Clear Data");
    clear_btn.add_css_class("destructive-action");
    clear_btn.set_valign(gtk4::Align::Center);
    clear_row.add_suffix(&clear_btn);
    let st_clr = portal_status_lbl.clone();
    let wd = webdata_path.clone();
    clear_btn.connect_clicked(move |_| {
        let _ = std::fs::remove_dir_all(&wd);
        let _ = std::fs::create_dir_all(&wd);
        st_clr.remove_css_class("hypr-error-banner");
        st_clr.add_css_class("hypr-success-banner");
        st_clr.set_text(
            "Cleared portal cookies and cache. Re-open Web Portals to start fresh sessions.",
        );
        st_clr.set_visible(true);
    });
    data_group.add(&clear_row);

    page.add(&list_group);
    page.add(&add_group);
    page.add(&data_group);
    page
}

fn normalize_portal_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_whitespace()) {
        return None;
    }
    let with_scheme = if trimmed.contains("://") {
        let lower = trimmed.to_ascii_lowercase();
        if !lower.starts_with("https://") && !lower.starts_with("http://") {
            return None;
        }
        trimmed.to_string()
    } else if trimmed.contains(':')
        && trimmed.split_once(':').is_some_and(|(s, _)| {
            s.eq_ignore_ascii_case("javascript")
                || s.eq_ignore_ascii_case("data")
                || s.eq_ignore_ascii_case("file")
        })
    {
        return None;
    } else {
        format!("https://{trimmed}")
    };
    let rest = with_scheme.split_once("://").map(|(_, r)| r).unwrap_or("");
    let host = rest.split('/').next().unwrap_or("");
    if host.is_empty() || (!host.contains('.') && !host.starts_with("localhost")) {
        return None;
    }
    Some(with_scheme)
}

fn auth_to_idx(mode: &AuthMode) -> u32 {
    match mode {
        AuthMode::ApiKey => 0,
        AuthMode::BearerToken => 1,
        AuthMode::CustomHeaders => 2,
        AuthMode::None => 3,
    }
}

fn idx_to_auth(idx: u32) -> AuthMode {
    match idx {
        0 => AuthMode::ApiKey,
        1 => AuthMode::BearerToken,
        2 => AuthMode::CustomHeaders,
        _ => AuthMode::None,
    }
}

fn parse_headers(raw: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for pair in raw.split(',') {
        if let Some((k, v)) = pair.split_once(':') {
            let k = k.trim();
            let v = v.trim();
            if !k.is_empty() {
                map.insert(k.to_string(), v.to_string());
            }
        }
    }
    map
}

fn build_hotkey_selector_row(
    title: &str,
    initial_hotkey: &str,
) -> (adw::ActionRow, gtk4::DropDown, gtk4::ToggleButton) {
    let row = adw::ActionRow::new();
    row.set_title(title);

    let mut items: Vec<&str> = HOTKEY_PRESETS.to_vec();
    items.push("Custom (use Record...)");
    let dd = gtk4::DropDown::from_strings(&items);
    dd.set_valign(gtk4::Align::Center);
    dd.set_tooltip_text(Some("Select a preset Hyprland hotkey"));

    let rec_btn = gtk4::ToggleButton::with_label("Record...");
    rec_btn.set_valign(gtk4::Align::Center);
    rec_btn.set_tooltip_text(Some("Click and press a key combo to record hotkey"));

    let suffix = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    suffix.append(&dd);
    suffix.append(&rec_btn);
    row.add_suffix(&suffix);

    let (norm, _) = format_hyprland_hotkey(initial_hotkey);
    update_hotkey_row_widgets(&row, &dd, &norm);

    (row, dd, rec_btn)
}

fn update_hotkey_row_widgets(row: &adw::ActionRow, dd: &gtk4::DropDown, norm_hotkey: &str) {
    row.set_subtitle(&format!("Active: {norm_hotkey}"));
    let idx = HOTKEY_PRESETS
        .iter()
        .position(|&p| p == norm_hotkey)
        .unwrap_or(HOTKEY_PRESETS.len());
    dd.set_selected(idx as u32);
}

fn gdk_event_to_hyprland_combo(
    key: gtk4::gdk::Key,
    mods: gtk4::gdk::ModifierType,
) -> Option<String> {
    use gtk4::gdk::{Key, ModifierType};

    if matches!(
        key,
        Key::Shift_L
            | Key::Shift_R
            | Key::Shift_Lock
            | Key::Caps_Lock
            | Key::Num_Lock
            | Key::Scroll_Lock
            | Key::Control_L
            | Key::Control_R
            | Key::Alt_L
            | Key::Alt_R
            | Key::Meta_L
            | Key::Meta_R
            | Key::Super_L
            | Key::Super_R
            | Key::ISO_Level3_Shift
    ) {
        return None;
    }

    let mut parts = Vec::new();
    if mods.contains(ModifierType::SUPER_MASK) || mods.contains(ModifierType::META_MASK) {
        parts.push("SUPER".to_string());
    }
    if mods.contains(ModifierType::ALT_MASK) {
        parts.push("ALT".to_string());
    }
    if mods.contains(ModifierType::CONTROL_MASK) {
        parts.push("CTRL".to_string());
    }
    if mods.contains(ModifierType::SHIFT_MASK) {
        parts.push("SHIFT".to_string());
    }

    let key_name = match key {
        Key::space => "SPACE".to_string(),
        Key::Return | Key::KP_Enter => "RETURN".to_string(),
        Key::Tab | Key::ISO_Left_Tab => "TAB".to_string(),
        Key::grave | Key::asciitilde => "GRAVE".to_string(),
        Key::BackSpace => "BACKSPACE".to_string(),
        _ => {
            let raw = key.name()?.to_string();
            if raw.len() == 1 {
                raw.to_uppercase()
            } else {
                raw.to_uppercase()
            }
        }
    };

    parts.push(key_name);
    Some(parts.join(" + "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk4::gdk::{Key, ModifierType};

    #[test]
    fn converts_gdk_combo_to_hyprland_format() {
        assert_eq!(
            gdk_event_to_hyprland_combo(Key::Shift_L, ModifierType::SHIFT_MASK),
            None
        );
        assert_eq!(
            gdk_event_to_hyprland_combo(
                Key::space,
                ModifierType::ALT_MASK | ModifierType::SHIFT_MASK
            ),
            Some("ALT + SHIFT + SPACE".to_string())
        );
        assert_eq!(
            gdk_event_to_hyprland_combo(Key::a, ModifierType::SUPER_MASK),
            Some("SUPER + A".to_string())
        );
    }
}

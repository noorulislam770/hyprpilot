use gtk4::prelude::*;
use std::cell::RefCell;
#[cfg(any(feature = "web-portal", target_os = "windows"))]
use std::collections::HashMap;
use std::rc::Rc;

use crate::storage::config::{AppConfig, PortalEntry};

pub struct WebPortalPane {
    pub root: gtk4::Box,
    config: Rc<RefCell<AppConfig>>,
    #[cfg(feature = "web-portal")]
    inner: Rc<RefCell<PortalState>>,
    #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
    win_inner: Rc<RefCell<WinPortalState>>,
    #[cfg(not(any(feature = "web-portal", target_os = "windows")))]
    fallback_list: gtk4::ListBox,
    #[cfg(any(feature = "web-portal", target_os = "windows"))]
    on_portal_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>,
}

#[cfg(any(feature = "web-portal", target_os = "windows"))]
fn normalize_nav_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_whitespace()) {
        return None;
    }
    if trimmed.contains("://") {
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("https://") || lower.starts_with("http://") {
            return Some(trimmed.to_string());
        }
        return None;
    }
    if trimmed
        .split_once(':')
        .is_some_and(|(s, _)| s.eq_ignore_ascii_case("javascript") || s.eq_ignore_ascii_case("data"))
    {
        return None;
    }
    Some(format!("https://{trimmed}"))
}

#[cfg(all(target_os = "windows", not(feature = "web-portal")))]
struct WinPortalState {
    data_dir: std::path::PathBuf,
    stack: gtk4::Stack,
    views: HashMap<String, crate::ui::win_webview::WinWebViewHost>,
    urls: HashMap<String, String>,
    buttons: HashMap<String, gtk4::ToggleButton>,
    tab_bar: gtk4::Box,
    active_id: String,
    url_entry: gtk4::Entry,
    syncing: bool,
    overlay_suppressed: bool,
    copied_flash: bool,
}

#[cfg(feature = "web-portal")]
struct PortalState {
    session: webkit6::NetworkSession,
    stack: gtk4::Stack,
    views: HashMap<String, webkit6::WebView>,
    urls: HashMap<String, String>,
    buttons: HashMap<String, gtk4::ToggleButton>,
    tab_bar: gtk4::Box,
    active_id: String,
    url_entry: gtk4::Entry,
    load_spinner: gtk4::Spinner,
    back_btn: gtk4::Button,
    fwd_btn: gtk4::Button,
    syncing: bool,
}

impl WebPortalPane {
    pub fn new(config: Rc<RefCell<AppConfig>>) -> Self {
        let root = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        root.set_vexpand(true);
        root.set_hexpand(true);

        #[cfg(feature = "web-portal")]
        {
            let web_dir = crate::storage::config::data_dir().join("webdata");
            let cache_dir = web_dir.join("cache");
            let _ = std::fs::create_dir_all(&web_dir);
            let _ = std::fs::create_dir_all(&cache_dir);

            let session = webkit6::NetworkSession::new(
                Some(&web_dir.to_string_lossy()),
                Some(&cache_dir.to_string_lossy()),
            );

            let top_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
            top_bar.add_css_class("portal-tab-bar");

            let tab_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
            let scroller = gtk4::ScrolledWindow::new();
            scroller.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Never);
            scroller.set_hexpand(true);
            scroller.set_child(Some(&tab_bar));

            let back_btn = gtk4::Button::from_icon_name("hp-chevron-left-symbolic");
            back_btn.set_tooltip_text(Some("Back"));
            back_btn.add_css_class("flat");
            back_btn.add_css_class("hypr-header-action");
            back_btn.set_sensitive(false);

            let fwd_btn = gtk4::Button::from_icon_name("hp-chevron-right-symbolic");
            fwd_btn.set_tooltip_text(Some("Forward"));
            fwd_btn.add_css_class("flat");
            fwd_btn.add_css_class("hypr-header-action");
            fwd_btn.set_sensitive(false);

            let reload_btn = gtk4::Button::from_icon_name("hp-refresh-symbolic");
            reload_btn.set_tooltip_text(Some("Reload Portal"));
            reload_btn.add_css_class("flat");
            reload_btn.add_css_class("hypr-header-action");

            let open_ext_btn = gtk4::Button::from_icon_name("hp-external-link-symbolic");
            open_ext_btn.set_tooltip_text(Some("Open current URL in external browser"));
            open_ext_btn.add_css_class("flat");
            open_ext_btn.add_css_class("hypr-header-action");

            let load_spinner = gtk4::Spinner::new();
            load_spinner.set_size_request(14, 14);
            load_spinner.set_visible(false);

            let url_entry = gtk4::Entry::new();
            url_entry.add_css_class("claude-sidebar-search");
            url_entry.set_width_chars(24);
            url_entry.set_max_width_chars(38);
            url_entry.set_placeholder_text(Some("https://..."));
            url_entry.set_tooltip_text(Some("Enter URL to navigate (press Enter)"));

            let copy_url_btn = gtk4::Button::from_icon_name("hp-copy-symbolic");
            copy_url_btn.add_css_class("flat");
            copy_url_btn.add_css_class("hypr-header-action");
            copy_url_btn.set_tooltip_text(Some("Copy current URL"));

            top_bar.append(&back_btn);
            top_bar.append(&fwd_btn);
            top_bar.append(&reload_btn);
            top_bar.append(&scroller);
            top_bar.append(&load_spinner);
            top_bar.append(&url_entry);
            top_bar.append(&copy_url_btn);
            top_bar.append(&open_ext_btn);

            let stack = gtk4::Stack::new();
            stack.set_vexpand(true);
            stack.set_hexpand(true);

            root.append(&top_bar);
            root.append(&stack);

            let active_id = config.borrow().active_portal_id.clone();
            let inner = Rc::new(RefCell::new(PortalState {
                session,
                stack,
                views: HashMap::new(),
                urls: HashMap::new(),
                buttons: HashMap::new(),
                tab_bar,
                active_id,
                url_entry: url_entry.clone(),
                load_spinner,
                back_btn: back_btn.clone(),
                fwd_btn: fwd_btn.clone(),
                syncing: false,
            }));

            let on_portal_change: Rc<RefCell<Option<Rc<dyn Fn(&str)>>>> =
                Rc::new(RefCell::new(None));

            {
                let st_nav = inner.clone();
                url_entry.connect_activate(move |entry| {
                    use webkit6::prelude::*;
                    let Some(target_url) = normalize_nav_url(&entry.text()) else {
                        return;
                    };
                    entry.set_text(&target_url);
                    if let Some(view) = st_nav.borrow().current_view() {
                        view.load_uri(&target_url);
                    }
                });
            }
            {
                let st_url = inner.clone();
                copy_url_btn.connect_clicked(move |btn| {
                    use webkit6::prelude::*;
                    let uri_opt = st_url
                        .borrow()
                        .current_view()
                        .and_then(|v| v.uri().map(|u| u.to_string()));
                    if let Some(uri) = uri_opt {
                        super::copy_to_clipboard(&uri);
                        btn.set_tooltip_text(Some("Copied URL ✓"));
                        let btn_reset = btn.clone();
                        gtk4::glib::timeout_add_local_once(
                            std::time::Duration::from_millis(1200),
                            move || {
                                btn_reset.set_tooltip_text(Some("Copy current URL"));
                            },
                        );
                    }
                });
            }

            let pane = Self {
                root,
                config: config.clone(),
                inner: inner.clone(),
                on_portal_change: on_portal_change.clone(),
            };
            pane.rebuild_tabs();

            // Navigation button handlers
            {
                let st = inner.clone();
                back_btn.connect_clicked(move |_| {
                    use webkit6::prelude::*;
                    if let Some(view) = st.borrow().current_view() {
                        view.go_back();
                    }
                });
            }
            {
                let st = inner.clone();
                fwd_btn.connect_clicked(move |_| {
                    use webkit6::prelude::*;
                    if let Some(view) = st.borrow().current_view() {
                        view.go_forward();
                    }
                });
            }
            {
                let st = inner.clone();
                reload_btn.connect_clicked(move |_| {
                    use webkit6::prelude::*;
                    if let Some(view) = st.borrow().current_view() {
                        view.reload();
                    }
                });
            }
            {
                let st = inner.clone();
                open_ext_btn.connect_clicked(move |_| {
                    use webkit6::prelude::*;
                    if let Some(view) = st.borrow().current_view() {
                        if let Some(uri) = view.uri() {
                            crate::ui::open_uri_external(uri.as_str());
                        }
                    }
                });
            }

            pane
        }

        #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
        {
            let data_dir = crate::storage::config::data_dir().join("webdata").join("webview2");
            let _ = std::fs::create_dir_all(&data_dir);

            let top_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
            top_bar.add_css_class("portal-tab-bar");

            let tab_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
            let scroller = gtk4::ScrolledWindow::new();
            scroller.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Never);
            scroller.set_hexpand(true);
            scroller.set_child(Some(&tab_bar));

            let back_btn = gtk4::Button::from_icon_name("hp-chevron-left-symbolic");
            back_btn.set_tooltip_text(Some("Back"));
            back_btn.add_css_class("flat");
            back_btn.add_css_class("hypr-header-action");

            let fwd_btn = gtk4::Button::from_icon_name("hp-chevron-right-symbolic");
            fwd_btn.set_tooltip_text(Some("Forward"));
            fwd_btn.add_css_class("flat");
            fwd_btn.add_css_class("hypr-header-action");

            let reload_btn = gtk4::Button::from_icon_name("hp-refresh-symbolic");
            reload_btn.set_tooltip_text(Some("Reload Portal"));
            reload_btn.add_css_class("flat");
            reload_btn.add_css_class("hypr-header-action");

            let open_ext_btn = gtk4::Button::from_icon_name("hp-external-link-symbolic");
            open_ext_btn.set_tooltip_text(Some("Open current URL in external browser"));
            open_ext_btn.add_css_class("flat");
            open_ext_btn.add_css_class("hypr-header-action");

            let url_entry = gtk4::Entry::new();
            url_entry.add_css_class("claude-sidebar-search");
            url_entry.set_width_chars(24);
            url_entry.set_max_width_chars(38);
            url_entry.set_placeholder_text(Some("https://..."));
            url_entry.set_tooltip_text(Some("Enter URL to navigate (press Enter)"));

            let copy_url_btn = gtk4::Button::from_icon_name("hp-copy-symbolic");
            copy_url_btn.add_css_class("flat");
            copy_url_btn.add_css_class("hypr-header-action");
            copy_url_btn.set_tooltip_text(Some("Copy current URL"));

            top_bar.append(&back_btn);
            top_bar.append(&fwd_btn);
            top_bar.append(&reload_btn);
            top_bar.append(&scroller);
            top_bar.append(&url_entry);
            top_bar.append(&copy_url_btn);
            top_bar.append(&open_ext_btn);

            let stack = gtk4::Stack::new();
            stack.set_vexpand(true);
            stack.set_hexpand(true);

            root.append(&top_bar);
            root.append(&stack);

            let active_id = {
                let cfg = config.borrow();
                if cfg.portals.iter().any(|p| p.id == cfg.active_portal_id) {
                    cfg.active_portal_id.clone()
                } else {
                    cfg.portals.first().map(|p| p.id.clone()).unwrap_or_default()
                }
            };

            let win_inner = Rc::new(RefCell::new(WinPortalState {
                data_dir,
                stack,
                views: HashMap::new(),
                urls: HashMap::new(),
                buttons: HashMap::new(),
                tab_bar,
                active_id,
                url_entry: url_entry.clone(),
                syncing: false,
                overlay_suppressed: false,
                copied_flash: false,
            }));

            let pane = Self {
                root: root.clone(),
                config,
                win_inner: win_inner.clone(),
                on_portal_change: Rc::new(RefCell::new(None)),
            };
            pane.rebuild_tabs();

            {
                let st_nav = win_inner.clone();
                url_entry.connect_activate(move |entry| {
                    let Some(target_url) = normalize_nav_url(&entry.text()) else {
                        return;
                    };
                    entry.set_text(&target_url);
                    let st = st_nav.borrow();
                    if let Some(host) = st.views.get(&st.active_id) {
                        host.load_url(&target_url);
                    }
                });
            }

            {
                let st_ref = win_inner.clone();
                let root_weak = root.downgrade();
                gtk4::glib::timeout_add_local(std::time::Duration::from_millis(500), move || {
                    if root_weak.upgrade().is_none() {
                        return gtk4::glib::ControlFlow::Break;
                    }
                    let (copied, active_url, shown_url, entry, editing) = {
                        let st = st_ref.borrow();
                        let cur = st
                            .views
                            .get(&st.active_id)
                            .and_then(|h| h.current_url())
                            .or_else(|| st.urls.get(&st.active_id).cloned())
                            .unwrap_or_default();
                        (
                            st.copied_flash,
                            cur,
                            st.url_entry.text().to_string(),
                            st.url_entry.clone(),
                            st.url_entry.has_focus(),
                        )
                    };
                    if !copied && !editing && !active_url.is_empty() && active_url != shown_url {
                        entry.set_text(&active_url);
                        let mut st = st_ref.borrow_mut();
                        let aid = st.active_id.clone();
                        if let Some(host_url_entry) = st.urls.get_mut(&aid) {
                            *host_url_entry = active_url;
                        }
                    }
                    gtk4::glib::ControlFlow::Continue
                });
            }

            {
                let st_ref = win_inner.clone();
                copy_url_btn.connect_clicked(move |btn| {
                    let current = {
                        let mut st = st_ref.borrow_mut();
                        let url = st
                            .views
                            .get(&st.active_id)
                            .and_then(|h| h.current_url())
                            .or_else(|| st.urls.get(&st.active_id).cloned());
                        if url.is_some() {
                            st.copied_flash = true;
                        }
                        url
                    };
                    if let Some(url) = current {
                        crate::ui::copy_to_clipboard(&url);
                        btn.set_tooltip_text(Some("Copied URL ✓"));
                        btn.add_css_class("hypr-copied");
                        let st_reset = st_ref.clone();
                        let btn_w = btn.downgrade();
                        gtk4::glib::timeout_add_local_once(
                            std::time::Duration::from_millis(1500),
                            move || {
                                st_reset.borrow_mut().copied_flash = false;
                                if let Some(b) = btn_w.upgrade() {
                                    b.set_tooltip_text(Some("Copy current URL"));
                                    b.remove_css_class("hypr-copied");
                                }
                            },
                        );
                    }
                });
            }
            {
                let st_ref = win_inner.clone();
                back_btn.connect_clicked(move |_| {
                    let st = st_ref.borrow();
                    if let Some(host) = st.views.get(&st.active_id) {
                        host.go_back();
                    }
                });
            }
            {
                let st_ref = win_inner.clone();
                fwd_btn.connect_clicked(move |_| {
                    let st = st_ref.borrow();
                    if let Some(host) = st.views.get(&st.active_id) {
                        host.go_forward();
                    }
                });
            }
            {
                let st_ref = win_inner.clone();
                reload_btn.connect_clicked(move |_| {
                    let st = st_ref.borrow();
                    if let Some(host) = st.views.get(&st.active_id) {
                        host.reload();
                    }
                });
            }
            {
                let st_ref = win_inner.clone();
                open_ext_btn.connect_clicked(move |_| {
                    let st = st_ref.borrow();
                    let url = st
                        .views
                        .get(&st.active_id)
                        .and_then(|h| h.current_url())
                        .or_else(|| st.urls.get(&st.active_id).cloned());
                    if let Some(u) = url {
                        crate::ui::open_uri_external(&u);
                    }
                });
            }

            pane
        }

        #[cfg(not(any(feature = "web-portal", target_os = "windows")))]
        {
            use libadwaita::prelude::*;
            let scroller = gtk4::ScrolledWindow::new();
            scroller.set_vexpand(true);
            scroller.set_hexpand(true);

            let clamp = libadwaita::Clamp::new();
            clamp.set_maximum_size(560);
            clamp.set_margin_top(36);
            clamp.set_margin_bottom(36);
            clamp.set_margin_start(24);
            clamp.set_margin_end(24);

            let col = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
            let title = gtk4::Label::new(Some("Web Portals"));
            title.add_css_class("title-2");
            title.set_halign(gtk4::Align::Start);
            let desc = gtk4::Label::new(Some(
                "Embedded WebKitGTK portals are Linux-only. On this platform, launch any portal directly in your default browser:",
            ));
            desc.set_wrap(true);
            desc.set_xalign(0.0);
            desc.add_css_class("dim-label");

            let list = gtk4::ListBox::new();
            list.add_css_class("boxed-list");
            list.set_selection_mode(gtk4::SelectionMode::None);

            col.append(&title);
            col.append(&desc);
            col.append(&list);
            clamp.set_child(Some(&col));
            scroller.set_child(Some(&clamp));
            root.append(&scroller);
            let pane = Self {
                root,
                config,
                fallback_list: list,
            };
            pane.rebuild_tabs();
            pane
        }
    }

    pub fn set_on_portal_change<F: Fn(&str) + 'static>(&self, cb: F) {
        #[cfg(any(feature = "web-portal", target_os = "windows"))]
        {
            *self.on_portal_change.borrow_mut() = Some(Rc::new(cb));
        }
        #[cfg(not(any(feature = "web-portal", target_os = "windows")))]
        {
            let _ = cb;
        }
    }

    pub fn ensure_active_loaded(&self) {
        #[cfg(feature = "web-portal")]
        {
            let active = self.inner.borrow().active_id.clone();
            Self::activate_portal(&self.inner, &self.config, &self.on_portal_change, &active);
        }
        #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
        {
            let active = self.win_inner.borrow().active_id.clone();
            Self::activate_win_portal(&self.win_inner, &self.config, &self.on_portal_change, &active);
        }
    }

    pub fn rebuild_tabs(&self) {
        #[cfg(feature = "web-portal")]
        {
            let portals = self.config.borrow().portals.clone();
            {
                let mut st = self.inner.borrow_mut();
                while let Some(child) = st.tab_bar.first_child() {
                    st.tab_bar.remove(&child);
                }
                st.buttons.clear();
                st.urls.clear();
                for p in &portals {
                    st.urls.insert(p.id.clone(), p.url.clone());
                }
                let removed: Vec<String> = st
                    .views
                    .keys()
                    .filter(|k| !st.urls.contains_key(*k))
                    .cloned()
                    .collect();
                for dead_id in removed {
                    if let Some(wv) = st.views.remove(&dead_id) {
                        st.stack.remove(&wv);
                    }
                }
            }

            for portal in portals {
                let btn = gtk4::ToggleButton::with_label(&portal.name);
                btn.add_css_class("flat");
                btn.add_css_class("hypr-portal-tab");
                btn.set_tooltip_text(Some(&format!("Switch to {} ({})", portal.name, portal.url)));
                let pid = portal.id.clone();
                let st_ref = self.inner.clone();
                let cfg_ref = self.config.clone();
                let cb_ref = self.on_portal_change.clone();
                btn.connect_clicked(move |b| {
                    if st_ref.borrow().syncing {
                        return;
                    }
                    if b.is_active() {
                        Self::activate_portal(&st_ref, &cfg_ref, &cb_ref, &pid);
                    } else if st_ref.borrow().active_id == pid {
                        b.set_active(true);
                    }
                });
                let mut st = self.inner.borrow_mut();
                st.tab_bar.append(&btn);
                st.buttons.insert(portal.id, btn);
            }

            let (target, had_views) = {
                let st = self.inner.borrow();
                let t = if st.urls.contains_key(&st.active_id) {
                    st.active_id.clone()
                } else {
                    st.urls.keys().next().cloned().unwrap_or_default()
                };
                (t, !st.views.is_empty())
            };
            if had_views && !target.is_empty() {
                Self::activate_portal(&self.inner, &self.config, &self.on_portal_change, &target);
            }
        }
        #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
        {
            let portals = self.config.borrow().portals.clone();
            {
                let mut st = self.win_inner.borrow_mut();
                while let Some(child) = st.tab_bar.first_child() {
                    st.tab_bar.remove(&child);
                }
                st.buttons.clear();
                st.urls.clear();
                for p in &portals {
                    st.urls.insert(p.id.clone(), p.url.clone());
                }
                let removed: Vec<String> = st
                    .views
                    .keys()
                    .filter(|k| !st.urls.contains_key(*k))
                    .cloned()
                    .collect();
                for dead_id in removed {
                    if let Some(host) = st.views.remove(&dead_id) {
                        host.set_visible(false);
                        st.stack.remove(&host.widget);
                    }
                }
            }

            for portal in portals {
                let btn = gtk4::ToggleButton::with_label(&portal.name);
                btn.add_css_class("flat");
                btn.add_css_class("hypr-portal-tab");
                btn.set_tooltip_text(Some(&format!("Switch to {} ({})", portal.name, portal.url)));
                let pid = portal.id.clone();
                let st_ref = self.win_inner.clone();
                let cfg_ref = self.config.clone();
                let cb_ref = self.on_portal_change.clone();
                btn.connect_clicked(move |b| {
                    if st_ref.borrow().syncing {
                        return;
                    }
                    if b.is_active() {
                        Self::activate_win_portal(&st_ref, &cfg_ref, &cb_ref, &pid);
                    } else if st_ref.borrow().active_id == pid {
                        b.set_active(true);
                    }
                });
                let mut st = self.win_inner.borrow_mut();
                st.tab_bar.append(&btn);
                st.buttons.insert(portal.id, btn);
            }

            let (target, had_views) = {
                let st = self.win_inner.borrow();
                let t = if st.urls.contains_key(&st.active_id) {
                    st.active_id.clone()
                } else {
                    st.urls.keys().next().cloned().unwrap_or_default()
                };
                (t, !st.views.is_empty())
            };
            if had_views && !target.is_empty() {
                Self::activate_win_portal(&self.win_inner, &self.config, &self.on_portal_change, &target);
            }
        }
        #[cfg(not(any(feature = "web-portal", target_os = "windows")))]
        {
            use libadwaita::prelude::*;
            while let Some(child) = self.fallback_list.first_child() {
                self.fallback_list.remove(&child);
            }
            for portal in self.config.borrow().portals.iter() {
                let row = libadwaita::ActionRow::new();
                row.set_use_markup(false);
                row.set_title(&portal.name);
                row.set_subtitle(&portal.url);
                let open_btn = gtk4::Button::from_icon_name("hp-external-link-symbolic");
                open_btn.add_css_class("flat");
                open_btn.set_valign(gtk4::Align::Center);
                open_btn.set_tooltip_text(Some(&format!("Open {} in browser", portal.name)));
                let url = portal.url.clone();
                open_btn.connect_clicked(move |_| crate::ui::open_uri_external(&url));
                row.add_suffix(&open_btn);
                row.set_activatable_widget(Some(&open_btn));
                self.fallback_list.append(&row);
            }
        }
    }

    #[cfg(feature = "web-portal")]
    fn activate_portal(
        inner: &Rc<RefCell<PortalState>>,
        config: &Rc<RefCell<AppConfig>>,
        on_portal_change: &Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>,
        id: &str,
    ) {
        use webkit6::prelude::*;

        let need_create = {
            let st = inner.borrow();
            !st.views.contains_key(id)
        };

        if need_create {
            let (session, url, stack, url_entry, spinner) = {
                let st = inner.borrow();
                (
                    st.session.clone(),
                    st.urls.get(id).cloned().unwrap_or_default(),
                    st.stack.clone(),
                    st.url_entry.clone(),
                    st.load_spinner.clone(),
                )
            };
            let settings = webkit6::Settings::new();
            settings.set_enable_javascript(true);
            settings.set_enable_webgl(true);
            settings.set_enable_developer_extras(false);

            let webview = webkit6::WebView::builder()
                .network_session(&session)
                .settings(&settings)
                .build();
            webview.set_vexpand(true);
            webview.set_hexpand(true);

            let entry_clone = url_entry.clone();
            let id_uri = id.to_string();
            let st_uri = inner.clone();
            webview.connect_uri_notify(move |wv| {
                let st = st_uri.borrow();
                if st.active_id == id_uri {
                    if let Some(uri) = wv.uri() {
                        if !entry_clone.has_focus() {
                            entry_clone.set_text(uri.as_str());
                        }
                    }
                    st.back_btn.set_sensitive(wv.can_go_back());
                    st.fwd_btn.set_sensitive(wv.can_go_forward());
                }
            });
            let spn_clone = spinner.clone();
            let id_owned = id.to_string();
            let st_loading = inner.clone();
            webview.connect_is_loading_notify(move |wv| {
                let st = st_loading.borrow();
                if st.active_id == id_owned {
                    let loading = wv.is_loading();
                    spn_clone.set_visible(loading);
                    if loading {
                        spn_clone.start();
                    } else {
                        spn_clone.stop();
                    }
                    st.back_btn.set_sensitive(wv.can_go_back());
                    st.fwd_btn.set_sensitive(wv.can_go_forward());
                }
            });

            if !url.is_empty() {
                webview.load_uri(&url);
            }
            stack.add_named(&webview, Some(id));
            inner.borrow_mut().views.insert(id.to_string(), webview);
        }

        let button_updates: Vec<(gtk4::ToggleButton, bool)> = {
            let mut st = inner.borrow_mut();
            st.syncing = true;
            st.active_id = id.to_string();
            st.stack.set_visible_child_name(id);
            if let Some(view) = st.views.get(id) {
                if !st.url_entry.has_focus() {
                    if let Some(uri) = view.uri() {
                        st.url_entry.set_text(uri.as_str());
                    } else if let Some(u) = st.urls.get(id) {
                        st.url_entry.set_text(u);
                    }
                }
                let loading = view.is_loading();
                st.load_spinner.set_visible(loading);
                if loading {
                    st.load_spinner.start();
                } else {
                    st.load_spinner.stop();
                }
                st.back_btn.set_sensitive(view.can_go_back());
                st.fwd_btn.set_sensitive(view.can_go_forward());
            } else {
                st.back_btn.set_sensitive(false);
                st.fwd_btn.set_sensitive(false);
            }
            st.buttons
                .iter()
                .map(|(btn_id, btn)| (btn.clone(), btn_id == id))
                .collect()
        };

        for (btn, should_be_active) in button_updates {
            if btn.is_active() != should_be_active {
                btn.set_active(should_be_active);
            }
        }
        inner.borrow_mut().syncing = false;
        config.borrow_mut().active_portal_id = id.to_string();
        if let Some(cb) = on_portal_change.borrow().as_ref() {
            cb(id);
        }
    }

    #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
    fn activate_win_portal(
        inner: &Rc<RefCell<WinPortalState>>,
        config: &Rc<RefCell<AppConfig>>,
        on_portal_change: &Rc<RefCell<Option<Rc<dyn Fn(&str)>>>>,
        id: &str,
    ) {
        let need_create = {
            let st = inner.borrow();
            !st.views.contains_key(id) && st.urls.contains_key(id)
        };
        if need_create {
            let (url, data_dir) = {
                let st = inner.borrow();
                (
                    st.urls.get(id).cloned().unwrap_or_default(),
                    st.data_dir.clone(),
                )
            };
            let host = crate::ui::win_webview::WinWebViewHost::new(Some(data_dir), false);
            host.load_url(&url);
            let mut st = inner.borrow_mut();
            st.stack.add_named(&host.widget, Some(id));
            st.views.insert(id.to_string(), host);
        }

        let button_updates: Vec<(gtk4::ToggleButton, bool)> = {
            let mut st = inner.borrow_mut();
            st.syncing = true;
            st.active_id = id.to_string();
            st.stack.set_visible_child_name(id);
            let allow_visible = !st.overlay_suppressed;
            for (vid, host) in &st.views {
                host.set_visible(allow_visible && vid == id);
            }
            let display_url = st
                .views
                .get(id)
                .and_then(|h| h.current_url())
                .or_else(|| st.urls.get(id).cloned())
                .unwrap_or_default();
            st.url_entry.set_text(&display_url);
            st.buttons
                .iter()
                .map(|(bid, btn)| (btn.clone(), bid == id))
                .collect()
        };

        for (btn, should_be_active) in button_updates {
            if btn.is_active() != should_be_active {
                btn.set_active(should_be_active);
            }
        }
        inner.borrow_mut().syncing = false;
        config.borrow_mut().active_portal_id = id.to_string();
        if let Some(cb) = on_portal_change.borrow().as_ref() {
            cb(id);
        }
    }

    /// Shows or hides native child WebView2 surfaces so GTK popovers/dialogs are never occluded.
    pub fn set_native_overlays_visible(&self, visible: bool) {
        #[cfg(all(target_os = "windows", not(feature = "web-portal")))]
        {
            let mapped = self.root.is_mapped();
            let mut st = self.win_inner.borrow_mut();
            st.overlay_suppressed = !visible;
            let active = st.active_id.clone();
            for (vid, host) in &st.views {
                host.set_visible(visible && mapped && vid == &active);
            }
        }
        #[cfg(not(all(target_os = "windows", not(feature = "web-portal"))))]
        {
            let _ = visible;
        }
    }
}

#[cfg(feature = "web-portal")]
impl PortalState {
    fn current_view(&self) -> Option<&webkit6::WebView> {
        self.views.get(&self.active_id)
    }
}

#[allow(dead_code)]
fn _keep_portal_entry_used(_: PortalEntry) {}

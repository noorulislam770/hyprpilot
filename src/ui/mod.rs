//! GTK4 / Libadwaita desktop GUI visual engine: chat surface, Markdown widgets with inline
//! artifacts, the in-chat preview viewer, bundled icons, and WebKit portals.

pub mod icons;
pub mod markdown_gtk;
pub mod native_chat;
pub mod preview;
pub mod settings;
pub mod web_portal;
#[cfg(all(target_os = "windows", not(feature = "web-portal")))]
pub mod win_webview;
pub mod window;

use gtk4::gdk;
use gtk4::prelude::*;
use libadwaita as adw;

const DARK_CSS: &str = include_str!("../../assets/style.css");
const LIGHT_CSS: &str = include_str!("../../assets/style_light.css");

pub fn apply_theme_mode(mode: &str) {
    let style_mgr = adw::StyleManager::default();
    let scheme = match mode {
        "light" => adw::ColorScheme::ForceLight,
        "dark" => adw::ColorScheme::ForceDark,
        _ => adw::ColorScheme::Default,
    };
    style_mgr.set_color_scheme(scheme);
}

pub fn load_css() {
    icons::install();
    let provider = gtk4::CssProvider::new();
    let style_mgr = adw::StyleManager::default();
    let apply_palette = |prov: &gtk4::CssProvider, is_dark: bool| {
        prov.load_from_string(if is_dark { DARK_CSS } else { LIGHT_CSS });
    };
    apply_palette(&provider, style_mgr.is_dark());
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    let prov_clone = provider.clone();
    style_mgr.connect_dark_notify(move |mgr| {
        prov_clone.load_from_string(if mgr.is_dark() { DARK_CSS } else { LIGHT_CSS });
    });
}

/// Opens `uri` in the user's default handler through GTK (portal-aware, no child process left to
/// reap, works outside Hyprland/xdg-utils setups).
pub fn open_uri_external(uri: &str) {
    gtk4::UriLauncher::new(uri).launch(
        None::<&gtk4::Window>,
        None::<&gtk4::gio::Cancellable>,
        |_| {},
    );
}

/// Writes an HTML document to a temporary `.html` file and opens it in the user's default browser.
pub fn open_html_in_browser(html: &str, stem: &str) {
    let dir = std::env::temp_dir().join("hyprpilot-previews");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let safe_stem: String = stem
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .take(40)
        .collect();
    let ts = chrono::Utc::now().timestamp_millis();
    let path = dir.join(format!("{}-{ts}.html", if safe_stem.is_empty() { "preview" } else { &safe_stem }));
    if std::fs::write(&path, html).is_ok() {
        let normalized = path.to_string_lossy().replace('\\', "/");
        let uri = if normalized.starts_with('/') {
            format!("file://{normalized}")
        } else {
            format!("file:///{normalized}")
        };
        open_uri_external(&uri);
    }
}

pub fn copy_to_clipboard(text: &str) {
    if let Some(display) = gdk::Display::default() {
        display.clipboard().set_text(text);
    }
    // Mirror to OS clipboard helper so copied text persists even if the window hides.
    let owned = text.to_string();
    std::thread::spawn(move || {
        let _ = crate::platform::clipboard::copy_text_native(&owned);
    });
}

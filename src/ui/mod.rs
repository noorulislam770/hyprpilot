//! GTK4 / Libadwaita desktop GUI visual engine: chat surface, Markdown widgets with inline
//! artifacts, the in-chat preview viewer, bundled icons, and WebKit portals.

pub mod holotable;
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
use std::cell::{Cell, RefCell};

const DARK_CSS: &str = include_str!("../../assets/style.css");
const LIGHT_CSS: &str = include_str!("../../assets/style_light.css");

pub const GUI_ZOOM_MIN_PERCENT: u16 = 70;
pub const GUI_ZOOM_MAX_PERCENT: u16 = 180;
pub const GUI_ZOOM_STEP_PERCENT: u16 = 10;

thread_local! {
    static APP_CSS_PROVIDER: RefCell<Option<gtk4::CssProvider>> = const { RefCell::new(None) };
    static GUI_ZOOM_PERCENT: Cell<u16> = const { Cell::new(100) };
}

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
    apply_palette(&provider, style_mgr.is_dark(), GUI_ZOOM_PERCENT.get());
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    let prov_clone = provider.clone();
    style_mgr.connect_dark_notify(move |mgr| {
        apply_palette(&prov_clone, mgr.is_dark(), GUI_ZOOM_PERCENT.get());
    });
    APP_CSS_PROVIDER.with(|slot| *slot.borrow_mut() = Some(provider));
}

pub fn normalize_gui_zoom_percent(percent: u16) -> u16 {
    percent.clamp(GUI_ZOOM_MIN_PERCENT, GUI_ZOOM_MAX_PERCENT)
}

pub fn step_gui_zoom_percent(current: u16, increase: bool) -> u16 {
    let current = normalize_gui_zoom_percent(current);
    if increase {
        current
            .saturating_add(GUI_ZOOM_STEP_PERCENT)
            .min(GUI_ZOOM_MAX_PERCENT)
    } else {
        current
            .saturating_sub(GUI_ZOOM_STEP_PERCENT)
            .max(GUI_ZOOM_MIN_PERCENT)
    }
}

pub fn set_gui_zoom_percent(percent: u16) {
    let percent = normalize_gui_zoom_percent(percent);
    GUI_ZOOM_PERCENT.set(percent);
    APP_CSS_PROVIDER.with(|slot| {
        if let Some(provider) = slot.borrow().as_ref() {
            apply_palette(provider, adw::StyleManager::default().is_dark(), percent);
        }
    });
}

fn apply_palette(provider: &gtk4::CssProvider, is_dark: bool, zoom_percent: u16) {
    let css = if is_dark { DARK_CSS } else { LIGHT_CSS };
    if zoom_percent == 100 {
        provider.load_from_string(css);
    } else {
        provider.load_from_string(&scale_css_pixel_lengths(css, zoom_percent));
    }
}

fn scale_css_pixel_lengths(css: &str, zoom_percent: u16) -> String {
    if zoom_percent == 100 {
        return css.to_string();
    }

    let bytes = css.as_bytes();
    let mut output = String::with_capacity(css.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"/*") {
            let end = bytes[index + 2..]
                .windows(2)
                .position(|window| window == b"*/")
                .map(|offset| index + 2 + offset + 2)
                .unwrap_or(bytes.len());
            output.push_str(&css[index..end]);
            index = end;
            continue;
        }
        if bytes[index] == b'\'' || bytes[index] == b'"' {
            let quote = bytes[index];
            let start = index;
            index += 1;
            while index < bytes.len() {
                if bytes[index] == b'\\' {
                    index += 1;
                    if index < bytes.len() {
                        index += css[index..]
                            .chars()
                            .next()
                            .expect("index is in bounds")
                            .len_utf8();
                    }
                } else if bytes[index] == quote {
                    index += 1;
                    break;
                } else {
                    index += 1;
                }
            }
            output.push_str(&css[start..index]);
            continue;
        }

        let start = index;
        let has_sign = bytes[index] == b'-'
            && index + 1 < bytes.len()
            && (bytes[index + 1].is_ascii_digit()
                || (bytes[index + 1] == b'.'
                    && index + 2 < bytes.len()
                    && bytes[index + 2].is_ascii_digit()));
        let number_start = if has_sign { index + 1 } else { index };
        let number_can_start = bytes[number_start].is_ascii_digit()
            || (bytes[number_start] == b'.'
                && number_start + 1 < bytes.len()
                && bytes[number_start + 1].is_ascii_digit());
        let preceded_by_identifier = start > 0
            && (bytes[start - 1].is_ascii_alphanumeric()
                || matches!(bytes[start - 1], b'_' | b'#' | b'.'));

        if number_can_start && !preceded_by_identifier {
            let mut end = number_start;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if end < bytes.len() && bytes[end] == b'.' {
                end += 1;
                while end < bytes.len() && bytes[end].is_ascii_digit() {
                    end += 1;
                }
            }
            if bytes[end..].starts_with(b"px")
                && (end + 2 == bytes.len()
                    || !bytes[end + 2].is_ascii_alphanumeric() && bytes[end + 2] != b'_')
            {
                let value = css[start..end].parse::<f64>().unwrap_or(0.0);
                let scaled = value * f64::from(zoom_percent) / 100.0;
                output.push_str(&format_css_px(scaled));
                index = end + 2;
                continue;
            }
        }

        let ch = css[index..].chars().next().expect("index is in bounds");
        output.push(ch);
        index += ch.len_utf8();
    }
    output
}

fn format_css_px(value: f64) -> String {
    let formatted = format!("{value:.2}");
    let formatted = formatted.trim_end_matches('0').trim_end_matches('.');
    format!("{formatted}px")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gui_zoom_steps_clamp_to_supported_range() {
        assert_eq!(step_gui_zoom_percent(100, true), 110);
        assert_eq!(step_gui_zoom_percent(100, false), 90);
        assert_eq!(
            step_gui_zoom_percent(GUI_ZOOM_MAX_PERCENT, true),
            GUI_ZOOM_MAX_PERCENT
        );
        assert_eq!(
            step_gui_zoom_percent(GUI_ZOOM_MIN_PERCENT, false),
            GUI_ZOOM_MIN_PERCENT
        );
        assert_eq!(normalize_gui_zoom_percent(0), GUI_ZOOM_MIN_PERCENT);
        assert_eq!(normalize_gui_zoom_percent(u16::MAX), GUI_ZOOM_MAX_PERCENT);
    }

    #[test]
    fn css_zoom_scales_pixel_lengths_without_touching_comments_or_strings() {
        let css = ".card { padding: 10px 2.5px; margin-left: -4px; color: #123456; }\n\
                   /* keep 12px */ .label { font-size: 13px; content: '12px'; }";
        let scaled = scale_css_pixel_lengths(css, 120);
        assert!(scaled.contains("padding: 12px 3px"));
        assert!(scaled.contains("margin-left: -4.8px"));
        assert!(scaled.contains("color: #123456"));
        assert!(scaled.contains("/* keep 12px */"));
        assert!(scaled.contains("font-size: 15.6px"));
        assert!(scaled.contains("content: '12px'"));
    }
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

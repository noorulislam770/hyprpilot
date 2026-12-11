//! Bundled symbolic icons.
//!
//! The GUI must look identical under every icon theme (Breeze, Papirus, Adwaita, ...). GTK only
//! falls back from the user's theme to `hicolor`, so Adwaita-only names such as
//! `chat-message-new-symbolic` render as broken images under Breeze. HyprPilot therefore ships
//! its own small `hp-*-symbolic` set: fill-only 16×16 SVGs that GTK recolors with the current
//! foreground color. [`install`] writes them to the user cache once and registers that directory
//! as an icon search path.

use gtk4::gdk;
use std::fs;
use std::path::PathBuf;

/// `(icon name, SVG path data)`; every icon is a 16×16 viewBox filled with the foreground color.
const ICONS: &[(&str, &str)] = &[
    (
        "hp-chat-symbolic",
        r#"<path fill-rule="evenodd" d="M3 2h10a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H7.2l-3.4 2.7A.5.5 0 0 1 3 14.3V12a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2zm0 1.5a.5.5 0 0 0-.5.5v6a.5.5 0 0 0 .5.5h1.5v1.7l2.15-1.7H13a.5.5 0 0 0 .5-.5V4a.5.5 0 0 0-.5-.5z"/>"#,
    ),
    (
        "hp-globe-symbolic",
        r#"<path fill-rule="evenodd" d="M8 1a7 7 0 1 1 0 14A7 7 0 0 1 8 1zm0 1.4a5.6 5.6 0 1 0 0 11.2A5.6 5.6 0 0 0 8 2.4z"/><path fill-rule="evenodd" d="M8 1c1.6 0 2.8 3.1 2.8 7S9.6 15 8 15 5.2 11.9 5.2 8 6.4 1 8 1zm0 1.5c-.6 0-1.4 2.2-1.4 5.5s.8 5.5 1.4 5.5 1.4-2.2 1.4-5.5S8.6 2.5 8 2.5z"/><path d="M1.5 7.3h13v1.4h-13z"/>"#,
    ),
    (
        "hp-sidebar-symbolic",
        r#"<path fill-rule="evenodd" d="M2.5 2h11A1.5 1.5 0 0 1 15 3.5v9a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 1 12.5v-9A1.5 1.5 0 0 1 2.5 2zm0 1.4a.1.1 0 0 0-.1.1v9c0 .06.04.1.1.1h3.1V3.4zm4.5 0v9.2h6.5a.1.1 0 0 0 .1-.1v-9a.1.1 0 0 0-.1-.1z"/>"#,
    ),
    (
        "hp-send-symbolic",
        r#"<path d="M8 1.5l5.3 5.3-1.06 1.06L8.75 4.37V14h-1.5V4.37L3.76 7.86 2.7 6.8z"/>"#,
    ),
    (
        "hp-stop-symbolic",
        r#"<rect x="4" y="4" width="8" height="8" rx="1.5"/>"#,
    ),
    (
        "hp-copy-symbolic",
        r#"<path d="M1 2.5A1.5 1.5 0 0 1 2.5 1h6A1.5 1.5 0 0 1 10 2.5V4H8.6V2.5a.1.1 0 0 0-.1-.1h-6a.1.1 0 0 0-.1.1v6c0 .06.04.1.1.1H4V10H2.5A1.5 1.5 0 0 1 1 8.5z"/><path fill-rule="evenodd" d="M6.5 5h7A1.5 1.5 0 0 1 15 6.5v7a1.5 1.5 0 0 1-1.5 1.5h-7A1.5 1.5 0 0 1 5 13.5v-7A1.5 1.5 0 0 1 6.5 5zm0 1.4a.1.1 0 0 0-.1.1v7c0 .06.04.1.1.1h7a.1.1 0 0 0 .1-.1v-7a.1.1 0 0 0-.1-.1z"/>"#,
    ),
    (
        "hp-check-symbolic",
        r#"<path d="M13.3 3.9l1.06 1.06L6.2 13.1 1.65 8.55 2.7 7.5l3.5 3.5z"/>"#,
    ),
    (
        "hp-retry-symbolic",
        r#"<path d="M8 2a6 6 0 1 0 5.66 4h-1.6A4.5 4.5 0 1 1 8 3.5z"/><path d="M7.6 .3l3.6 2.5-3.6 2.5z"/>"#,
    ),
    (
        "hp-expand-symbolic",
        r#"<path d="M9 1.5h5.5V7H13V4.06L9.53 7.53 8.47 6.47 11.94 3H9z"/><path d="M7 14.5H1.5V9H3v2.94l3.47-3.47 1.06 1.06L4.06 13H7z"/>"#,
    ),
    (
        "hp-close-symbolic",
        r#"<path d="M3.47 4.53l1.06-1.06L8 6.94l3.47-3.47 1.06 1.06L9.06 8l3.47 3.47-1.06 1.06L8 9.06l-3.47 3.47-1.06-1.06L6.94 8z"/>"#,
    ),
    (
        "hp-arrow-down-symbolic",
        r#"<path d="M8 14.5L2.7 9.2l1.06-1.06 3.49 3.49V2h1.5v9.63l3.49-3.49 1.06 1.06z"/>"#,
    ),
    (
        "hp-edit-symbolic",
        r#"<path fill-rule="evenodd" d="M11.1 1.6a1.2 1.2 0 0 1 1.7 0l1.6 1.6a1.2 1.2 0 0 1 0 1.7L5.6 13.7l-4.1 1 1-4.1zm.85 1.2L4 10.75l-.55 1.8 1.8-.55 7.95-7.95z"/>"#,
    ),
    (
        "hp-code-symbolic",
        r#"<path d="M5.03 3.97l1.06 1.06L3.12 8l2.97 2.97-1.06 1.06L1 8z"/><path d="M10.97 3.97L15 8l-4.03 4.03-1.06-1.06L12.88 8 9.91 5.03z"/>"#,
    ),
    (
        "hp-eye-symbolic",
        r#"<path fill-rule="evenodd" d="M8 3c3.5 0 6 2.6 7 5-1 2.4-3.5 5-7 5S2 10.4 1 8c1-2.4 3.5-5 7-5zm0 1.5C5.6 4.5 3.7 6.2 2.65 8 3.7 9.8 5.6 11.5 8 11.5s4.3-1.7 5.35-3.5C12.3 6.2 10.4 4.5 8 4.5z"/><circle cx="8" cy="8" r="2"/>"#,
    ),
    (
        "hp-file-symbolic",
        r#"<path fill-rule="evenodd" d="M3 1.5h6.6L13 4.9v9.6H3zm1.4 1.4v10.2h7.2V6H8.5V2.9z"/>"#,
    ),
    (
        "hp-new-chat-symbolic",
        r#"<path d="M2.5 2H9v1.4H2.5a.1.1 0 0 0-.1.1v10c0 .06.04.1.1.1h10a.1.1 0 0 0 .1-.1V7H14v6.5a1.5 1.5 0 0 1-1.5 1.5h-10A1.5 1.5 0 0 1 1 13.5v-10A1.5 1.5 0 0 1 2.5 2z"/><path fill-rule="evenodd" d="M12.4 1.2a1.1 1.1 0 0 1 1.55 0l.85.85a1.1 1.1 0 0 1 0 1.55L8.6 9.8l-2.9.7.7-2.9zm.78 1.13L7.65 7.86l-.25 1.04 1.04-.25 5.53-5.53z"/>"#,
    ),
    (
        "hp-trash-symbolic",
        r#"<path d="M6 1h4l.5 1H14v1.4H2V2h3.5z"/><path fill-rule="evenodd" d="M3 4.5h10l-.8 9.6a1.5 1.5 0 0 1-1.5 1.4H5.3a1.5 1.5 0 0 1-1.5-1.4zm1.52 1.4l.68 8.1c0 .05.05.1.1.1h5.4a.1.1 0 0 0 .1-.1l.68-8.1z"/>"#,
    ),
    (
        "hp-menu-symbolic",
        r#"<circle cx="3" cy="8" r="1.5"/><circle cx="8" cy="8" r="1.5"/><circle cx="13" cy="8" r="1.5"/>"#,
    ),
    (
        "hp-hide-symbolic",
        r#"<path d="M2 11.5h12V13H2z"/><path d="M8 9.6L3.7 5.3l1.06-1.06L8 7.48l3.24-3.24 1.06 1.06z"/>"#,
    ),
    (
        "hp-power-symbolic",
        r#"<path d="M7.25 1h1.5v7h-1.5z"/><path d="M4.4 3.1l.9 1.2A4.5 4.5 0 1 0 10.7 4.3l.9-1.2A6 6 0 1 1 4.4 3.1z"/>"#,
    ),
    (
        "hp-settings-symbolic",
        r#"<path fill-rule="evenodd" d="M6.7 1h2.6l.4 2.1a5.3 5.3 0 0 1 1.3.7l2-.8 1.3 2.2-1.6 1.4c.1.4.1.9.1 1.4s0 1-.1 1.4l1.6 1.4-1.3 2.2-2-.8a5.3 5.3 0 0 1-1.3.7L9.3 15H6.7l-.4-2.1a5.3 5.3 0 0 1-1.3-.7l-2 .8-1.3-2.2 1.6-1.4A5.5 5.5 0 0 1 3.2 8c0-.5 0-1 .1-1.4L1.7 5.2 3 3l2 .8c.4-.3.8-.5 1.3-.7zM8 5.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z"/>"#,
    ),
    (
        "hp-chevron-left-symbolic",
        r#"<path d="M10.8 2.4L5.2 8l5.6 5.6-1.1 1.1L3 8l6.7-6.7z"/>"#,
    ),
    (
        "hp-chevron-right-symbolic",
        r#"<path d="M5.2 2.4L10.8 8l-5.6 5.6 1.1 1.1L13 8 6.3 1.3z"/>"#,
    ),
    (
        "hp-refresh-symbolic",
        r#"<path d="M8 2a6 6 0 1 0 5.66 4h-1.6A4.5 4.5 0 1 1 8 3.5v2.2l3.8-2.6L8 .5z"/>"#,
    ),
    (
        "hp-external-link-symbolic",
        r#"<path d="M9 2h5v5h-1.5V4.56L7.53 9.53 6.47 8.47 11.44 3.5H9z"/><path d="M3.5 3H7v1.5H3.5v8h8V9H13v3.5A1.5 1.5 0 0 1 11.5 14h-8A1.5 1.5 0 0 1 2 12.5v-8A1.5 1.5 0 0 1 3.5 3z"/>"#,
    ),
    (
        "hp-server-symbolic",
        r#"<path fill-rule="evenodd" d="M2.5 2h11A1.5 1.5 0 0 1 15 3.5v3A1.5 1.5 0 0 1 13.5 8h-11A1.5 1.5 0 0 1 1 6.5v-3A1.5 1.5 0 0 1 2.5 2zm0 1.4a.1.1 0 0 0-.1.1v3c0 .06.04.1.1.1h11a.1.1 0 0 0 .1-.1v-3a.1.1 0 0 0-.1-.1z"/><circle cx="4.5" cy="5" r=".9"/><path fill-rule="evenodd" d="M2.5 9h11a1.5 1.5 0 0 1 1.5 1.5v3a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 1 13.5v-3A1.5 1.5 0 0 1 2.5 9zm0 1.4a.1.1 0 0 0-.1.1v3c0 .06.04.1.1.1h11a.1.1 0 0 0 .1-.1v-3a.1.1 0 0 0-.1-.1z"/><circle cx="4.5" cy="12" r=".9"/>"#,
    ),
    (
        "hp-pin-symbolic",
        r#"<path d="M9.8 1.4l4.8 4.8-1.1 1.1-1.1-.6-2.7 2.7.5 2.4-1.1 1.1-2.5-2.5-3.9 3.9-1.1-1.1 3.9-3.9-2.5-2.5 1.1-1.1 2.4.5 2.7-2.7-.6-1.1z"/>"#,
    ),
    (
        "hp-plus-symbolic",
        r#"<path d="M7.25 2.5h1.5v4.75h4.75v1.5H8.75v4.75h-1.5V8.75H2.5v-1.5h4.75z"/>"#,
    ),
    (
        "hp-sparkle-symbolic",
        r#"<path d="M8 1l1.7 5.3L15 8l-5.3 1.7L8 15l-1.7-5.3L1 8l5.3-1.7z"/>"#,
    ),
    (
        "hp-warning-symbolic",
        r#"<path fill-rule="evenodd" d="M7.13 2.1a1 1 0 0 1 1.74 0l5.45 9.54A1 1 0 0 1 13.45 13H2.55a1 1 0 0 1-.87-1.36zM7.25 5.5v4h1.5v-4zm0 5.1v1.4h1.5v-1.4z"/>"#,
    ),
    (
        "hp-terminal-symbolic",
        r#"<path fill-rule="evenodd" d="M2 3h12a1.5 1.5 0 0 1 1.5 1.5v7A1.5 1.5 0 0 1 14 13H2a1.5 1.5 0 0 1-1.5-1.5v-7A1.5 1.5 0 0 1 2 3zm0 1.4a.1.1 0 0 0-.1.1v7c0 .06.04.1.1.1h12a.1.1 0 0 0 .1-.1v-7a.1.1 0 0 0-.1-.1z"/><path d="M4.2 6.2l2.1 1.8-2.1 1.8.95 1.1L8.4 8 5.15 5.1z"/><path d="M8.5 9.8h3.3V11H8.5z"/>"#,
    ),
    (
        "hp-chevron-down-symbolic",
        r#"<path d="M2.4 5.2L8 10.8l5.6-5.6 1.1 1.1L8 13 1.3 6.3z"/>"#,
    ),
    (
        "hp-lock-symbolic",
        r#"<path fill-rule="evenodd" d="M5 6V4.5a3 3 0 1 1 6 0V6h1a1.5 1.5 0 0 1 1.5 1.5v5.5a1.5 1.5 0 0 1-1.5 1.5H4A1.5 1.5 0 0 1 2.5 13V7.5A1.5 1.5 0 0 1 4 6zm1.4-1.5V6h3.2V4.5a1.6 1.6 0 1 0-3.2 0zM4 7.4a.1.1 0 0 0-.1.1V13c0 .06.04.1.1.1h8a.1.1 0 0 0 .1-.1V7.5a.1.1 0 0 0-.1-.1z"/>"#,
    ),
];

const APP_ICON_SVG: &str = include_str!("../../assets/dev.noor.HyprPilot.svg");

/// Writes the bundled icons and app icon to `~/.cache/hyprpilot/icons/` (only when changed) and
/// registers the directory with the default display's icon theme. Safe to call more than once.
pub fn install() {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let dir = icon_dir();
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let app_icon_path = dir.join(format!("{}.svg", crate::APP_ID));
    if fs::read_to_string(&app_icon_path).ok().as_deref() != Some(APP_ICON_SVG) {
        let _ = fs::write(&app_icon_path, APP_ICON_SVG);
    }
    for (name, body) in ICONS {
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><g fill="#000">{body}</g></svg>"##
        );
        let path = dir.join(format!("{name}.svg"));
        if fs::read_to_string(&path).ok().as_deref() != Some(svg.as_str()) {
            let _ = fs::write(&path, svg);
        }
    }
    let theme = gtk4::IconTheme::for_display(&display);
    let dir_str = dir.to_string_lossy().to_string();
    if !theme
        .search_path()
        .iter()
        .any(|p| p.to_string_lossy() == dir_str)
    {
        theme.add_search_path(&dir);
    }
}

fn icon_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("hyprpilot")
        .join("icons")
}

#[cfg(test)]
mod tests {
    use super::ICONS;

    #[test]
    fn bundled_icons_are_symbolic_and_well_formed() {
        let mut names = std::collections::HashSet::new();
        for (name, body) in ICONS {
            assert!(name.starts_with("hp-") && name.ends_with("-symbolic"), "{name}");
            assert!(names.insert(*name), "duplicate icon {name}");
            assert!(!body.contains("stroke"), "{name} must be fill-only for recoloring");
            let opens = body.matches('<').count();
            let closes = body.matches("/>").count();
            assert_eq!(opens, closes, "{name} must use self-closing elements only");
        }
    }
}

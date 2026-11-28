# GTK4 / Libadwaita GUI Visual Engine

The desktop GUI (`hyprpilot`, built from `src/main.rs` and [`crate::ui`]) is a persistent Libadwaita application (`app.hold()`, `hide_on_close(true)`) that stays warm in memory for instant Hyprland toggling and persistent WebKitGTK web logins.

## Window Shell & Layout ([`crate::ui::window`])

- **Root Container**: `adw::ApplicationWindow` (`default_width: 980`, `default_height: 640`, CSS class `.hyprpilot-window`) containing an `adw::OverlaySplitView` (`split`) with a collapsible left sidebar (`235..290 px`, initially collapsed).
- **View Switcher (`adw::ViewStack`)**:
  - `"native"` (`Ctrl+1`): `gtk4::Paned` splitting [`NativeChatPane`](crate::ui::native_chat::NativeChatPane) on the left and [`PreviewPane`](crate::ui::preview::PreviewPane) on the right (hidden until `Ctrl+3`, `Ctrl+P`, `--preview`, or a `Preview ↗` artifact click).
  - `"portal"` (`Ctrl+2`): [`WebPortalPane`](crate::ui::web_portal::WebPortalPane), lazy-loaded only when first opened.
- **Headerbar Activity Pill**: When `active_streams` contains conversations other than `active_conversation_id`, `bg_activity_btn` (`.claude-bg-activity-pill` with a spinning `gtk4::Spinner` and `"N live"` label) becomes visible next to the sidebar toggle button; clicking it opens the sidebar.
- **GUI Control IPC (`hyprpilot.sock`)**: `start_ipc_server` listens for single-line commands:
  - `SHOW` -> reveals & presents the window
  - `HIDE` -> saves geometry via [`snapshot_and_save_geometry`](crate::hyprland::snapshot_and_save_geometry) and hides window
  - `PREVIEW:<path>` -> opens file in `PreviewPane`, expands split pane, and presents window
  - `QUIT` -> removes `hyprpilot.sock` and quits `adw::Application`

## Native Chat Engine ([`crate::ui::native_chat`])

[`NativeChatPane`](crate::ui::native_chat::NativeChatPane) connects via `connect_or_spawn_daemon(ClientKind::Gui)` (unless `enable_daemon == false` for `--self-test`) and drives a `glib::MainContext::default().spawn_local` event loop reading `DaemonEvent`s:

- **Sidebar History & Live Animations (`refresh_history`)**:
  - Uses `state.history` for default listing and falls back to read-only `db_search` (`HistoryDb::list_conversations`) when the search box (`Ctrl+K`) is non-empty so full-text message search stays fast.
  - Any conversation present in `active_streams` receives `.claude-history-row-streaming`, a pulsing `●` indicator (`.claude-history-live-dot`), `"Generating… • <model>"` subtitle (`.claude-history-subtitle-live`), and an active `gtk4::Spinner` (`.claude-history-spinner`).
- **Scroll-Follow Guard (`scroll_to_bottom_if_following`)**:
  - During `StreamDelta`, auto-scrolls only when `adj.value() + adj.page_size() >= adj.upper() - 48.0`, preventing the viewport from fighting the user if they scroll up to read earlier output.
- **Config Sync**:
  - Dropdown changes (`provider_dropdown`, `model_dropdown`, `linux_btn`) guard against echo loops with `st.syncing` and dispatch `DaemonCmd::SelectProvider`, `DaemonCmd::SelectModel`, and `DaemonCmd::SetLinuxQuick`.
  - Saving Settings (`Ctrl+,`, [`show_settings_dialog`](crate::ui::settings::show_settings_dialog)) invokes `notify_config_reloaded()` (`DaemonCmd::ReloadConfig`).

## Markdown Widget Renderer ([`crate::ui::markdown_gtk`])

[`parse_markdown_blocks`](crate::ui::markdown_gtk::parse_markdown_blocks) converts `pulldown-cmark` events into structured [`MdBlock`](crate::ui::markdown_gtk::MdBlock) items (`Heading`, `Paragraph`, `ListItem`, `Quote`, `Code`, `Table`, `Rule`):
- Inline spans (`**bold**`, `*italic*`, `` `code` ``, `~~strike~~`, `[links](url)`) are escaped for Pango markup (`escape_pango`).
- Code blocks render inside `.code-card` containers with a language label, one-click `Copy` button (`wl-copy` + GDK clipboard), and a **`Preview ↗`** button whenever the fence language is `html`, `htm`, `svg`, `md`, `markdown`, or `mermaid`.

## Preview Pane & Web Portals

- **[`PreviewPane`](crate::ui::preview::PreviewPane)**: Renders `PreviewKind::Html` / `Svg` (via `wrap_svg_as_html`) in a dedicated `webkit6::WebView` (with source fallback when compiled without `web-portal`), `PreviewKind::Pdf` via Poppler (`inspect_pdf` + `render_pdf_page_png` + `extract_pdf_text` toggle + zoom controls), `PreviewKind::Markdown` via `render_markdown_widgets`, `PreviewKind::Image` via `gtk4::Picture`, and `PreviewKind::CodeOrText` in a monospace `gtk4::TextView`.
- **[`WebPortalPane`](crate::ui::web_portal::WebPortalPane)**: Shares a persistent `webkit6::NetworkSession` backed by `~/.local/share/hyprpilot/webdata/` so cookies and logins for ChatGPT, Claude, Copilot, Gemini, and DeepSeek persist across restarts.

## Theme System ([`crate::ui::load_css`])

- Embeds `assets/style.css` (dark) and `assets/style_light.css` (light) at compile time and binds to `adw::StyleManager::default().connect_dark_notify(...)` for live theme switching (`system`, `dark`, or `light` via [`apply_theme_mode`](crate::ui::apply_theme_mode)).
- Both stylesheets define `@keyframes hyprpilot-row-pulse` and `@keyframes hyprpilot-dot-pulse` for streaming sidebar rows and header activity pills.

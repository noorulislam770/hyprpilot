# GTK4 / Libadwaita GUI Visual Engine

The desktop GUI (`hyprpilot`, built from `src/main.rs` and [`crate::ui`]) is a persistent Libadwaita application (`app.hold()`, `hide_on_close(true)`) that stays warm in memory for instant Hyprland toggling and persistent WebKitGTK web logins.

## Window Shell & Layout ([`crate::ui::window`])

- **Root Container**: `adw::ApplicationWindow` (`default_width: 980`, `default_height: 640`, CSS class `.hyprpilot-window`) containing an `adw::OverlaySplitView` (`split`) with a collapsible left sidebar (`235..290 px`, open on startup and auto-opened on fullscreen).
- **View Switcher (`adw::ViewStack`)**:
  - `"native"` (`Ctrl+1`): a `gtk4::Overlay` (`chat_area`) holding [`NativeChatPane`](crate::ui::native_chat::NativeChatPane), with [`PreviewPane`](crate::ui::preview::PreviewPane) as a full-area **viewer sheet** (`gtk4::Revealer` + opaque `.hypr-preview-backdrop`) shown by an artifact's Expand button, `Ctrl+E` / `Ctrl+3`, `Ctrl+O` (file chooser), the header file button, or `--preview`. There is no side panel; `Esc` closes the sheet.
  - `"portal"` (`Ctrl+2`): [`WebPortalPane`](crate::ui::web_portal::WebPortalPane), lazy-loaded only when first opened.
- **Header**: sidebar toggle, collapsed `✦ HyprPilot` brand mark (shown whenever the sidebar is closed), chat title, `Chat` / `Web Portals` switcher, a file-preview button, and one overflow menu (`hp-menu-symbolic`) holding Settings, Keyboard Shortcuts (`F1`), interface zoom controls, Fullscreen, Hide to background, and Quit.
- **Interface zoom**: `Ctrl` (`Cmd` on macOS) + `+` / `-` steps the GTK UI between 70% and 180%; `Ctrl/Cmd + 0` resets it to 100%. Holding the modifier while scrolling the mouse wheel also zooms. The preference is persisted as `gui_zoom_percent` in `config.toml`; preview content keeps its independent zoom controls.
- **Narrow windows (`adw::Breakpoint`, `max-width: 720sp`)**: the sidebar switches to overlay mode (`collapsed`), the switcher becomes icon-only (`ViewSwitcherPolicy::Narrow`), and the chat title is capped at 10 characters (20 otherwise), so the header never overflows.
- **Bundled icons ([`crate::ui::icons`])**: `hp-*-symbolic` fill-only SVGs installed to `~/.cache/hyprpilot/icons/` (together with the `dev.noor.HyprPilot` app icon, so the window icon resolves even without `make install`) and added to the icon search path, so the UI renders identically under any icon theme (GTK falls back only to `hicolor`, not Adwaita).
- **Headerbar Activity Pill**: When `active_streams` contains conversations other than `active_conversation_id`, `bg_activity_btn` (`.claude-bg-activity-pill` with a spinning `gtk4::Spinner` and `"N live"` label) becomes visible next to the sidebar toggle button; clicking it opens the sidebar.
- **GUI Control IPC (`hyprpilot.sock`)**: `start_ipc_server` listens for single-line commands:
  - `SHOW` -> reveals & presents the window
  - `HIDE` -> saves geometry via [`snapshot_and_save_geometry`](crate::hyprland::snapshot_and_save_geometry) and hides window
  - `PREVIEW:<path>` -> opens file in `PreviewPane`, reveals the viewer sheet, and presents window
  - `QUIT` -> removes `hyprpilot.sock` and quits `adw::Application`
  - Each connection is read on its own short-lived thread with a 2 s read timeout and a 16 KiB cap, so a client that connects and never writes cannot block later `SHOW`/toggle requests.
  - `hyprpilot --preview <path>` canonicalizes the path before forwarding it, so a relative path works against a GUI started from another directory.
- **Desktop integration**: the window uses the `dev.noor.HyprPilot` icon (`gtk4::Window::set_default_icon_name`). `sync_hyprland_config` installs `dev.noor.HyprPilot.desktop` / `dev.noor.HyprPilotTui.desktop` (named after the Wayland app IDs, with `StartupWMClass`) and the scalable icon `assets/dev.noor.HyprPilot.svg` into `~/.local/share/icons/hicolor/scalable/apps/`, replacing the pre-0.5 `hyprpilot*.desktop` files.
- **External links**: opened with `gtk4::UriLauncher` ([`open_uri_external`](crate::ui::open_uri_external)), which needs no `xdg-open` child process.

## Native Chat Engine ([`crate::ui::native_chat`])

[`NativeChatPane`](crate::ui::native_chat::NativeChatPane) connects via `connect_or_spawn_daemon(ClientKind::Gui)` (unless `enable_daemon == false` for `--self-test`). The first connection and every reconnect run on a worker thread (`connect_daemon_in_background`, with exponential backoff), so the window paints immediately even while `hyprpilotd` is being spawned; the status line shows "Connecting to hyprpilotd..." meanwhile. The pane drives a `glib::MainContext::default().spawn_local` event loop reading `DaemonEvent`s:

- **Sidebar History & Live Animations (`refresh_history`)**:
  - Uses `state.history` for default listing and falls back to read-only `db_search` (`HistoryDb::list_conversations`) when the search box (`Ctrl+K`) is non-empty so full-text message search stays fast.
  - Rows are single-line `ListBoxRow`s in `.hypr-recents`, grouped under recency headers (`recency_group`: Today, Yesterday, Previous 7 days, Previous 30 days, Older). Activation goes through `connect_row_activated`, so mouse and keyboard behave the same.
  - The open chat gets `.hypr-recent-active`. A conversation present in `active_streams` gets `.hypr-recent-streaming` and a pulsing Terracotta dot (`.hypr-recent-live-dot`). Model and last-activity time are in the row tooltip, and delete appears on hover or focus.
  - Opening a chat calls `set_on_conversation_opened` (the window switches to the Chat view and closes an overlaid sidebar). Without a daemon connection the thread is rendered from SQLite (`conversation_view_from_local_db`) while a reconnect runs.
- **Chat Surface Layout**:
  - New chat: up to 3 recent chats (`hypr-welcome-recent`) above the time-of-day greeting, the composer re-parented into the centered welcome slot, and suggestion chips (inside a vertical `ScrolledWindow`). Once a thread is shown, `connect_visible_child_name_notify` moves the composer to the bottom dock.
  - User turns: right-aligned bubbles (`.hypr-user-bubble`) with hover actions: Copy, and **Edit**. Edit loads the prompt into the composer and arms branch mode (`set_branch_target`), shown by the `.hypr-edit-banner` above the composer ("Send starts a new branch; the original chat is kept", with Cancel). Send then issues `DaemonCmd::BranchFrom` with the number of messages before that prompt; switching chats clears the mode.
  - Assistant turns: unboxed reading text under an avatar + name + model chip row, with an action bar (Copy, Regenerate on the newest reply only, response stats). `demote_previous_latest_reply` hides older Regenerate buttons.
  - Streaming: animated "Thinking" dots until the first token. Markdown is then re-rendered live into the reply (`schedule_live_render`, throttled to ~90 ms, 300 ms past 12k chars); a hidden anchor label marks the card for `StreamFinished`. Agent and web tool calls render inside the Cairo vector Tactical Holotable ([`crate::ui::holotable`]) with domain-colored emitters, animated conduits, sonar pulses, and an interactive inline Engineering Telemetry Inspector Deck (`Ctrl+T` / `Cmd+T` opens the expandable `960×640` pan/zoom modal).
  - A floating "jump to latest" button appears when scrolled more than 160 px above the bottom.
  - The thread and composer column width is proportional (`thread_column_width`): 84% of the chat viewport, clamped to 760–1200 px. It updates from the scroller's horizontal adjustment `changed` signal, with no tick callback.
  - A `Request failed` status is not repeated above the composer when the thread already shows the error card.
- **Scroll-Follow Guard (`scroll_to_bottom_if_following`)**:
  - During `StreamDelta`, auto-scrolls only when `adj.value() + adj.page_size() >= adj.upper() - 48.0`, preventing the viewport from fighting the user if they scroll up to read earlier output.
- **Config Sync**:
  - Dropdown changes (`provider_dropdown`, `model_dropdown`, `linux_btn`) guard against echo loops with `st.syncing` and dispatch `DaemonCmd::SelectProvider`, `DaemonCmd::SelectModel`, and `DaemonCmd::SetLinuxQuick`.
  - Saving Settings (`Ctrl+,`, [`show_settings_dialog`](crate::ui::settings::show_settings_dialog)) invokes `notify_config_reloaded()` (`DaemonCmd::ReloadConfig`). The dialog reloads `config.toml` from disk when it opens, so it never saves over model/provider/portal changes the daemon made in the meantime. Without a daemon, the pickers write through `update_config_offline` (reload, apply, save).
  - Applying hotkeys runs `sync_hyprland_config` + `hyprctl reload` on a worker thread (`sync_hyprland_in_background`); the Settings window stays responsive.

## Markdown Widget Renderer ([`crate::ui::markdown_gtk`])

[`parse_markdown_blocks`](crate::ui::markdown_gtk::parse_markdown_blocks) converts `pulldown-cmark` events into structured [`MdBlock`](crate::ui::markdown_gtk::MdBlock) items (`Heading`, `Paragraph`, `ListItem`, `Quote`, `Code`, `ToolTraceGraph`, `Table`, `Rule`):
- Inline spans (`**bold**`, `*italic*`, `` `code` ``, `~~strike~~`, `[links](url)`) are escaped for Pango markup (`escape_pango`).
- Code blocks render inside `.code-card` containers with a language label and a Copy button (`wl-copy` + GDK clipboard) that briefly shows a check mark.
- Fences in `html`, `htm`, `svg`, `md`, or `markdown` become **inline artifact cards** (`build_artifact_card`) when an expand callback is supplied. Each card has a Preview / Code segmented switch, Copy, and Expand (opens the viewer sheet).
  - Previews are built lazily: HTML in a sandboxed `webkit6::WebView` ([`sandboxed_preview_webview`](crate::ui::markdown_gtk::sandboxed_preview_webview): ephemeral `NetworkSession` with no cookies or storage shared with Web Portals, no automatic popups, no cross-file reads from `file://` pages, and clicked `http(s)` links opened in the default browser instead of navigating the preview; JavaScript stays on for interactive artifacts), SVG as a scale-down-only `gdk::Texture`, and Markdown as rendered widgets.
  - Only the newest reply (`live_artifacts = true`) opens on Preview; older replies start on Code, so long histories don't spawn a web view per artifact.

## Preview Pane & Web Portals

- **[`PreviewPane`](crate::ui::preview::PreviewPane)** (the in-chat viewer sheet; its web view uses the same sandbox): Renders `PreviewKind::Html` / `Svg` (via `wrap_svg_as_html`) in a dedicated `webkit6::WebView` (with source fallback when compiled without `web-portal`), `PreviewKind::Pdf` via Poppler (`inspect_pdf` + `render_pdf_page_png` + `extract_pdf_text` toggle + zoom controls), `PreviewKind::Markdown` via `render_markdown_widgets`, `PreviewKind::Image` via `gtk4::Picture`, and `PreviewKind::CodeOrText` in a monospace `gtk4::TextView`.
- **[`WebPortalPane`](crate::ui::web_portal::WebPortalPane)**: Shares a persistent `webkit6::NetworkSession` backed by `~/.local/share/hyprpilot/webdata/` so cookies and logins for ChatGPT, Claude, Copilot, Gemini, and DeepSeek persist across restarts.

## Theme System ([`crate::ui::load_css`])

- Embeds `assets/style.css` (dark) and `assets/style_light.css` (light) at compile time and binds to `adw::StyleManager::default().connect_dark_notify(...)` for live theme switching (`system`, `dark`, or `light` via [`apply_theme_mode`](crate::ui::apply_theme_mode)).
- The active stylesheet's pixel dimensions are scaled per application window zoom setting, without changing system-wide GTK settings.
- Both stylesheets define `@keyframes hyprpilot-row-pulse` and `@keyframes hyprpilot-dot-pulse` for streaming sidebar rows and header activity pills.

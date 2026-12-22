//! Rich, user-friendly CLI `--help` documentation for all four HyprPilot binaries.

use crate::APP_VERSION;
use crate::storage::config::{
    config_path, daemon_log_dir, daemon_socket_path, data_dir, state_dir, tui_config_path,
};

/// Returns the formatted `--help` text for `hyprpilot` (GTK4/Libadwaita GUI).
pub fn gui_help() -> String {
    let cfg_path = config_path().display().to_string();
    let db_path = data_dir().join("history.db").display().to_string();
    let web_path = data_dir().join("webdata").display().to_string();
    let win_state = state_dir().join("window.json").display().to_string();
    format!(
        "\
HyprPilot v{APP_VERSION} — Native GTK4/Libadwaita AI Assistant & Preview Engine

WHAT IT DOES:
  Launches the HyprPilot desktop window with Native Fast Chat (OpenAI, Anthropic,
  Gemini, DeepSeek, Groq, OpenRouter, Ollama, and custom endpoints), System-Interactive
  Agent Mode (local/SSH read tools, remote diffs, 3-tier safety & approval prompts),
  embedded web portals (WebKitGTK on Linux, Edge WebView2 on Windows), multimodal
  image/PDF/file attachments, conversation export/import, and a multi-format preview sheet.
  All conversations and live streams are shared with `hyprpilot-tui` through the
  background session daemon (`hyprpilotd`).

USAGE:
  hyprpilot [OPTION]

OPTIONS:
  (no arguments)          Launch the GUI, or show & focus it if already running
  --preview <file>        Open an HTML, SVG, PDF, Markdown, image, or code file
                          in the built-in Preview sheet
  --toggle                Toggle show/hide on Hyprland (same as `hyprpilot-toggle`)
  --hide                  Hide the running GUI window to `special:hyprpilot`
  --quit                  Gracefully exit the background GUI process
  --install-hyprland      Write ~/.config/hypr/hyprpilot.lua & .conf and reload
  --check-update          Check GitHub Releases for a newer HyprPilot version
  --update                Download, SHA-256 verify, and install the latest release
  --report-bug <title>    Capture sanitized diagnostics and file a GitHub bug issue
  --daemon                Run the shared session daemon in this process
  --self-test             Run non-interactive GTK4 widget verification and exit
  -V, --version           Print version and build hash
  -h, --help              Show this help message and exit

EXAMPLES:
  hyprpilot                        Open or focus the desktop assistant
  hyprpilot --preview report.pdf   Preview a PDF inside the HyprPilot sheet
  hyprpilot --install-hyprland     Install/refresh Hyprland hotkeys & window rules
  hyprpilot --update               Update all four HyprPilot binaries in place

CONFIGURATION & DATA FILES:
  {cfg_path}    Providers, API keys, hotkeys, theme
  {db_path}     Shared SQLite chat history (WAL)
  {web_path}    Persistent WebKitGTK / WebView2 portal sessions
  {win_state}   Saved floating geometry & fullscreen state

ENVIRONMENT:
  HYPRPILOT_INSTALL_DIR   Override target directory used by `--update`

RELATED BINARIES:
  hyprpilot-tui           Terminal TUI, one-shot CLI streamer, and file renderer
  hyprpilot-toggle        Fast Hyprland hotkey toggle (GUI & `--tui`)
  hyprpilotd              Shared background multi-chat session daemon"
    )
}

/// Returns the formatted `--help` text for `hyprpilot-tui` (Ratatui TUI & CLI).
pub fn tui_help() -> String {
    let cfg_path = config_path().display().to_string();
    let tui_path = tui_config_path().display().to_string();
    let db_path = data_dir().join("history.db").display().to_string();
    format!(
        "\
HyprPilot TUI v{APP_VERSION} — Terminal AI Assistant, One-Shot Streamer & Previewer

WHAT IT DOES:
  Connects to the shared `hyprpilotd` daemon for persistent, multi-chat terminal
  conversations with Neovim/Emacs modal editing, live Markdown rendering, inline
  artifact previews, and shared SQLite history with the GTK4 GUI. Also works as
  a fast one-shot CLI AI streamer and terminal file viewer/renderer.

USAGE:
  hyprpilot-tui [OPTION | FILE | PROMPT...]

MODES & OPTIONS:
  (no arguments)          Attach to the interactive TUI (auto-starts `hyprpilotd`)
  <prompt...>             Stream a single AI reply to stdout and exit
  -- <prompt...>          Same as above, for prompts starting with `-`
  <file.md>               Render an existing Markdown file with ANSI colors
  --render <file | ->     Render Markdown/HTML/PDF/code to stdout with ANSI colors
  --preview <file>        Preview file in terminal (Kitty icat for images & PDFs)
  --view <file | ->       Open a file or stdin in the interactive scrollable pager
  --check-update          Check GitHub Releases for a newer HyprPilot version
  --update                Download, SHA-256 verify, and install the latest release
  --report-bug <title>    Capture sanitized diagnostics and file a GitHub bug issue
  --daemon                Run the shared session daemon in this process
  --quit                  Stop the background `hyprpilotd` daemon
  -V, --version           Print version and build hash
  -h, --help              Show this help message and exit

INTERACTIVE TUI COMMANDS (press `:` in Normal mode, or `Ctrl+K` for API Keys):
  :keys / :apikey         Open interactive API Key Manager (shows config.toml path)
  :agent                  Toggle System-Interactive Agent Mode (local/SSH tools & diffs)
  :help                   Open the 5-tab Help & TUI Configurator modal
  :guide                  Open the Onboarding & API Key Setup Guide
  :attach <file|image>    Attach a code/text/PDF file or image to your next prompt
  :export [path.md|html|json]  Export the active conversation
  :import <path.json>     Import a conversation from JSON
  :update                 Check for and install the latest HyprPilot release
  :bug <title>            Report a bug with sanitized diagnostics to GitHub Issues
  :bugs                   Check status of your previously reported bugs
  :rename <title>         Rename the active conversation
  :pin                    Pin or unpin the active conversation
  :edit [N]               Edit and branch from an earlier user prompt
  :layout save|load <n>   Save, load, or list named pane layout presets
  :tips                   Toggle the footer tips bar on or off
  :quit                   Detach the TUI (keeps background streams running)

EXAMPLES:
  hyprpilot-tui                           Launch the full interactive TUI
  hyprpilot-tui \"explain systemd timers\"  Stream a one-shot answer to stdout
  hyprpilot-tui --view README.md          Browse README.md in the TUI pager
  hyprpilot-tui --preview diagram.png     Render image inline (Kitty graphics)
  hyprpilot-tui --update                  Update all four HyprPilot binaries

CONFIGURATION & DATA FILES:
  {cfg_path}    Providers, models, API keys, hotkeys
  {tui_path}    TUI keybindings, layout presets, tips
  {db_path}     Shared SQLite chat history (WAL)

RELATED BINARIES:
  hyprpilot               Native GTK4/Libadwaita desktop GUI
  hyprpilot-toggle        Fast Hyprland hotkey toggle (`hyprpilot-toggle --tui`)
  hyprpilotd              Shared background multi-chat session daemon"
    )
}

/// Returns the formatted `--help` text for `hyprpilot-toggle` (Hyprland hotkey launcher).
pub fn toggle_help() -> String {
    let cfg_path = config_path().display().to_string();
    let win_state = state_dir().join("window.json").display().to_string();
    format!(
        "\
HyprPilot Toggle v{APP_VERSION} — Instant Hotkey Launcher

WHAT IT DOES:
  Lightweight binary designed to be bound directly to Hyprland keybinds.
  Toggles the HyprPilot GUI (or floating TUI terminal) between your active
  workspace and the hidden `special:hyprpilot` workspace so chats and logged-in
  web portals stay warm in memory with zero reload. Automatically remembers and
  restores your floating position, size, monitor bounds, fullscreen state, and
  Kitty font zoom.

USAGE:
  hyprpilot-toggle [OPTION]

OPTIONS:
  (no arguments)          Toggle the HyprPilot GTK4 GUI window
                          (Linux: Super+Space / Windows: Win+Space / macOS: Cmd+Shift+Space)
  --tui                   Toggle the floating HyprPilot TUI terminal window
                          (default: Alt+Space; uses kitty/foot/alacritty/wezterm/wt)
  -V, --version           Print version
  -h, --help              Show this help message and exit

HYPRLAND INTEGRATION:
  Run `hyprpilot --install-hyprland` to generate `~/.config/hypr/hyprpilot.conf`
  and `~/.config/hypr/hyprpilot.lua` with your configured hotkeys and window rules.

STATE & CONFIG FILES:
  {cfg_path}    Hotkey and terminal preferences
  {win_state}   Saved floating geometry & fullscreen state

RELATED BINARIES:
  hyprpilot               Native GTK4/Libadwaita desktop GUI
  hyprpilot-tui           Terminal TUI and CLI streamer
  hyprpilotd              Shared background multi-chat session daemon"
    )
}

/// Returns the formatted `--help` text for `hyprpilotd` (shared session daemon).
pub fn daemon_help() -> String {
    let sock_path = daemon_socket_path().display().to_string();
    let cfg_path = config_path().display().to_string();
    let tui_path = tui_config_path().display().to_string();
    let db_path = data_dir().join("history.db").display().to_string();
    let log_dir = daemon_log_dir().display().to_string();
    format!(
        "\
HyprPilot Daemon (hyprpilotd) v{APP_VERSION} — Shared Multi-Chat Session Hub

WHAT IT DOES:
  Background Unix-socket daemon that owns all active AI SSE streams, SQLite chat
  history (`history.db`), provider model discovery, and config synchronization
  for both `hyprpilot` (GUI) and `hyprpilot-tui` (TUI).

  You rarely need to start `hyprpilotd` manually: the first GUI or TUI client
  auto-starts it, and clients automatically detect and upgrade to newer builds
  after an update without interrupting active streams.

USAGE:
  hyprpilotd [OPTION]

OPTIONS:
  (no arguments)          Run the HyprPilot session daemon
  -V, --version           Print version and build hash
  -h, --help              Show this help message and exit

CONTROL & LIFECYCLE:
  hyprpilot-tui --quit    Gracefully stop the running `hyprpilotd` daemon

RUNTIME & STORAGE FILES:
  {sock_path}   IPC socket (daemon.sock on Unix, named pipe on Windows)
  {cfg_path}    Provider & application configuration
  {tui_path}    TUI preferences & layout presets
  {db_path}     SQLite WAL conversation database
  {log_dir}     Rotating GZIP daemon logs (30-day retention)

RELATED BINARIES:
  hyprpilot               Native GTK4/Libadwaita desktop GUI
  hyprpilot-tui           Terminal TUI and CLI streamer
  hyprpilot-toggle        Fast Hyprland hotkey toggle"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_binary_help_messages_include_version_usage_and_options() {
        for (name, text) in [
            ("hyprpilot", gui_help()),
            ("hyprpilot-tui", tui_help()),
            ("hyprpilot-toggle", toggle_help()),
            ("hyprpilotd", daemon_help()),
        ] {
            assert!(text.contains(APP_VERSION), "{name} help missing version");
            assert!(text.contains("USAGE:"), "{name} help missing USAGE");
            assert!(text.contains("WHAT IT DOES:"), "{name} help missing WHAT IT DOES");
            assert!(text.contains("--help"), "{name} help missing --help");
            assert!(text.contains("--version"), "{name} help missing --version");
        }
        assert!(gui_help().contains("--update"));
        assert!(tui_help().contains("--update"));
        assert!(tui_help().contains(":update"));
        assert!(toggle_help().contains("--tui"));
        assert!(daemon_help().contains("daemon.sock"));
    }
}

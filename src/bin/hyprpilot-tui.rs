use anyhow::{Context, Result};
use crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event, KeyCode, KeyEventKind, KeyModifiers, KeyboardEnhancementFlags, MouseButton, MouseEvent,
    MouseEventKind, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::symbols::Marker;
use ratatui::text::{Line, Span};
use ratatui::widgets::canvas::{Canvas, Circle as CanvasCircle, Line as CanvasLine, Points};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Scrollbar,
    ScrollbarOrientation, ScrollbarState, Wrap,
};

/// Semantic color palette shared across HyprPilot TUI chrome, panes, and cards.
#[allow(dead_code)]
mod theme {
    use ratatui::style::Color;

    // Surface & border hierarchy
    pub const BG_CANVAS: Color = Color::Rgb(20, 24, 34);
    pub const BG_SURFACE: Color = Color::Rgb(15, 19, 27);
    pub const BG_SURFACE_SUBTLE: Color = Color::Rgb(24, 30, 44);
    pub const BG_MODAL: Color = Color::Rgb(22, 27, 39);

    pub const BORDER_IDLE: Color = Color::Rgb(58, 70, 92);
    pub const BORDER_ACTIVE: Color = Color::Rgb(105, 190, 225);
    pub const BORDER_WARN: Color = Color::Rgb(217, 152, 74);
    pub const RULE_SUBTLE: Color = Color::Rgb(52, 62, 82);

    // Brand & role accents (aligned with HyprPilot GUI terracotta/slate theme)
    pub const ACCENT_BRAND: Color = Color::Rgb(217, 119, 87);
    pub const ACCENT_BRAND_BG: Color = Color::Rgb(166, 78, 52);
    pub const ACCENT_PRIMARY: Color = Color::Rgb(105, 190, 225);
    pub const ACCENT_SECONDARY: Color = Color::Rgb(196, 148, 232);
    pub const ACCENT_WARM: Color = Color::Rgb(232, 186, 98);
    pub const ACCENT_OK: Color = Color::Rgb(118, 208, 152);
    pub const ACCENT_ERR: Color = Color::Rgb(244, 168, 142);

    // Typography & subtle fills
    pub const TEXT_PRIMARY: Color = Color::Rgb(236, 240, 246);
    pub const TEXT_SECONDARY: Color = Color::Rgb(168, 180, 198);
    pub const TEXT_MUTED: Color = Color::Rgb(124, 138, 162);

    pub const BG_SELECT: Color = Color::Rgb(36, 58, 92);
    pub const BG_COPY_PILL: Color = Color::Rgb(26, 78, 58);
    pub const BG_BADGE_INFO: Color = Color::Rgb(28, 66, 98);
    pub const BG_BADGE_LIVE: Color = Color::Rgb(116, 56, 30);
    pub const BG_MODE_INSERT: Color = Color::Rgb(28, 66, 98);
    pub const BG_MODE_NORMAL: Color = Color::Rgb(116, 56, 30);
    pub const BG_CHIP_KEY: Color = Color::Rgb(40, 48, 66);
    pub const BG_CHIP_LABEL: Color = Color::Rgb(26, 32, 44);
    pub const BG_HEADER: Color = Color::Rgb(16, 20, 29);

    pub const SCROLL_TRACK: Color = Color::Rgb(42, 50, 66);
    pub const SCROLL_THUMB: Color = Color::Rgb(110, 140, 182);
}

/// Truncate `s` to at most `max_chars` display characters, appending `'…'` when clipped.
/// Truncates `s` to `max_cols` terminal columns, ending in `…` when shortened. Wide (CJK,
/// emoji) characters count as two columns.
fn truncate_ellipsis(s: &str, max_cols: usize) -> String {
    if max_cols == 0 {
        return String::new();
    }
    if s.width() <= max_cols {
        return s.to_string();
    }
    let mut out = hyprpilot::markdown::truncate_to_width(s, max_cols - 1);
    out.push('…');
    out
}

/// Render a vertical right scrollbar directly along the right edge of `inner_area`.
fn render_inner_scrollbar(
    frame: &mut ratatui::Frame<'_>,
    inner_area: Rect,
    total_items: usize,
    viewport_len: usize,
    position: usize,
    thumb_color: Color,
) {
    if total_items <= viewport_len || inner_area.height < 2 || inner_area.width < 3 {
        return;
    }
    let max_pos = total_items.saturating_sub(viewport_len);
    let mut state = ScrollbarState::new(max_pos.saturating_add(1)).position(position.min(max_pos));
    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(None)
        .end_symbol(None)
        .track_symbol(Some("│"))
        .thumb_symbol("┃")
        .track_style(Style::default().fg(theme::SCROLL_TRACK))
        .thumb_style(Style::default().fg(thumb_color));
    frame.render_stateful_widget(scrollbar, inner_area, &mut state);
}

/// Render a vertical right scrollbar inside a bordered `Block` (`area` includes top/bottom border rows).
fn render_scrollbar(
    frame: &mut ratatui::Frame<'_>,
    area: Rect,
    total_items: usize,
    viewport_len: usize,
    position: usize,
    thumb_color: Color,
) {
    if area.height < 3 {
        return;
    }
    let inner_area = Rect {
        x: area.x,
        y: area.y.saturating_add(1),
        width: area.width,
        height: area.height.saturating_sub(2),
    };
    render_inner_scrollbar(
        frame,
        inner_area,
        total_items,
        viewport_len,
        position,
        thumb_color,
    );
}

fn key_matches(code: KeyCode, binding: &str) -> bool {
    let b = binding.trim();
    if b.is_empty() {
        return false;
    }
    if let Some(rest) = b.strip_prefix('F').or_else(|| b.strip_prefix('f')) {
        if let Ok(n) = rest.parse::<u8>() {
            return code == KeyCode::F(n);
        }
    }
    match b.to_ascii_lowercase().as_str() {
        "tab" => code == KeyCode::Tab,
        "enter" => code == KeyCode::Enter,
        "esc" => code == KeyCode::Esc,
        "space" => code == KeyCode::Char(' '),
        _ => {
            let mut chars = b.chars();
            if let (Some(c), None) = (chars.next(), chars.next()) {
                code == KeyCode::Char(c)
            } else {
                false
            }
        }
    }
}

fn extract_fenced_blocks(content: &str) -> Vec<String> {
    let content = hyprpilot::agent::strip_tool_trace_blocks(content);
    let mut out = Vec::new();
    let mut in_code = false;
    let mut buf = String::new();
    for line in content.lines() {
        let t = line.trim_start();
        if t.starts_with("```") {
            if in_code {
                in_code = false;
                out.push(buf.trim_end_matches('\n').to_string());
                buf.clear();
            } else {
                in_code = true;
            }
            continue;
        }
        if in_code {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    if in_code && !buf.trim().is_empty() {
        out.push(buf.trim_end_matches('\n').to_string());
    }
    out
}

/// Clear a modal region, draw its single outer rounded frame, and return the inner rect.
fn render_modal_shell(
    frame: &mut ratatui::Frame<'_>,
    area: Rect,
    title: &str,
    border_color: Color,
    title_color: Color,
) -> Rect {
    frame.render_widget(Clear, area);
    let safe_title = truncate_ellipsis(title, area.width.saturating_sub(2) as usize);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(theme::BG_MODAL))
        .title(Span::styled(
            safe_title,
            Style::default()
                .fg(title_color)
                .add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
}

/// Build width-aware two-tone keycap spans (` key ` + `:label `) that never clip mid-chip.
fn build_keycap_spans(defs: &[(&str, &str)], max_width: u16) -> Vec<Span<'static>> {
    let mut spans = Vec::with_capacity(defs.len() * 3);
    let mut used = 0u16;
    for &(k, l) in defs {
        let chip_w = (k.width() + l.width() + 3) as u16;
        let sep_w = if spans.is_empty() { 0 } else { 1 };
        if used.saturating_add(sep_w + chip_w) > max_width {
            break;
        }
        if sep_w > 0 {
            spans.push(Span::raw(" "));
            used += 1;
        }
        used += chip_w;
        spans.push(Span::styled(
            format!(" {k}"),
            Style::default()
                .bg(theme::BG_CHIP_KEY)
                .fg(theme::ACCENT_PRIMARY)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            format!(":{l} "),
            Style::default()
                .bg(theme::BG_CHIP_LABEL)
                .fg(theme::TEXT_SECONDARY),
        ));
    }
    spans
}

/// Render a 1-row hairline rule and 1-row keycap bar inside a modal's bottom 2 rows.
fn render_modal_footer(
    frame: &mut ratatui::Frame<'_>,
    rule_area: Rect,
    bar_area: Rect,
    chips: &[(&str, &str)],
) {
    let rule = Paragraph::new(Line::from(Span::styled(
        "─".repeat(rule_area.width as usize),
        Style::default().fg(theme::RULE_SUBTLE),
    )))
    .style(Style::default().bg(theme::BG_MODAL));
    frame.render_widget(rule, rule_area);
    let bar = Paragraph::new(Line::from(build_keycap_spans(chips, bar_area.width)))
        .style(Style::default().bg(theme::BG_MODAL));
    frame.render_widget(bar, bar_area);
}
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::process::Command;
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

use hyprpilot::platform::ipc::LocalStream;

use hyprpilot::ai::{AiMessage, ResponseStats, StreamEvent, stream_chat};
use hyprpilot::daemon::{
    ClientKind, DaemonCmd, DaemonEvent, DaemonHandle, WireConversation, WireMessage,
    connect_or_spawn_daemon, run_daemon,
};
use hyprpilot::markdown::{
    render_markdown_ansi, render_markdown_lines, render_markdown_lines_cached_with_options,
    render_markdown_lines_with_trace_anim,
};
use hyprpilot::preview::{
    PreviewKind, detect_preview_kind, expand_user_path, extract_pdf_text,
    html_to_readable_markdown, inspect_pdf, render_pdf_page_png,
};
use hyprpilot::storage::config::{
    AppConfig, TuiKeybinds, daemon_socket_path, state_dir, tui_config_path,
};
use hyprpilot::storage::db::{HistoryDb, derive_title_from_prompt};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

fn default_true_tui() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SessionSnapshot {
    provider_id: String,
    provider_name: String,
    provider_kind: String,
    provider_auth: String,
    provider_base_url: String,
    model: String,
    linux_quick_mode: bool,
    agent_mode: bool,
    web_search_enabled: bool,
    #[serde(default)]
    auto_failover: bool,
    #[serde(default)]
    failover_provider_order: Vec<String>,
    #[serde(default = "default_true_tui")]
    workspace_context: bool,
    #[serde(default = "default_true_tui")]
    adaptive_profile: bool,
    #[serde(default)]
    user_profile_summary: String,
    #[serde(default)]
    user_profile_notes: String,
    #[serde(default)]
    use_os_keyring: bool,
    #[serde(default)]
    mcp_servers_count: usize,
    #[serde(default)]
    mcp_tools_count: usize,
    preview_side: String,
    pane_ratios: [u16; 3],
    keybinds: TuiKeybinds,
    auto_preview_md: bool,
    zen_mode: bool,
    start_mode: String,
    show_tips: bool,
    /// Saved `:layout` preset names (from tui.toml).
    layout_names: Vec<String>,
    active_conversation_id: Option<i64>,
    messages: Vec<WireMessage>,
    streaming: bool,
    streaming_reply: String,
    #[serde(default)]
    tool_trace: Vec<hyprpilot::agent::ToolTraceNode>,
    status: String,
    providers: Vec<(String, String, String)>, // (id, name, model)
    models: Vec<String>,
    history: Vec<WireConversation>,
    active_chat_ids: Vec<i64>,
}

// ---------------------------------------------------------------------------
// Interactive Ratatui TUI Client
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct CopySection {
    label: String,
    kind: &'static str,
    content: String,
}

fn extract_copy_sections(markdown: &str) -> Vec<CopySection> {
    let mut sections = Vec::new();
    let clean_markdown = hyprpilot::agent::strip_tool_trace_blocks(markdown);
    let trimmed_full = clean_markdown.trim();
    if trimmed_full.is_empty() {
        return sections;
    }

    sections.push(CopySection {
        label: "Full Reply (Clean Markdown)".to_string(),
        kind: "ALL",
        content: trimmed_full.to_string(),
    });

    let mut in_code = false;
    let mut code_lang = String::new();
    let mut code_buf = String::new();
    let mut para_buf = String::new();

    let flush_para = |buf: &mut String, out: &mut Vec<CopySection>| {
        let p = buf.trim();
        if !p.is_empty() {
            let first_line = p.lines().next().unwrap_or("").trim();
            let preview: String = first_line.chars().take(54).collect();
            let ellipsis = if first_line.chars().count() > 54 {
                "…"
            } else {
                ""
            };
            let kind = if first_line.starts_with('#') {
                "HEAD"
            } else {
                "TEXT"
            };
            out.push(CopySection {
                label: format!("{preview}{ellipsis}"),
                kind,
                content: p.to_string(),
            });
        }
        buf.clear();
    };

    for line in trimmed_full.lines() {
        let t = line.trim_start();
        if t.starts_with("```") {
            if in_code {
                in_code = false;
                let lang = if code_lang.is_empty() {
                    "code"
                } else {
                    &code_lang
                };
                let code_trimmed = code_buf.trim_end_matches('\n').to_string();
                if !code_trimmed.is_empty() {
                    let first = code_trimmed
                        .lines()
                        .next()
                        .unwrap_or("")
                        .trim()
                        .chars()
                        .take(40)
                        .collect::<String>();
                    sections.push(CopySection {
                        label: format!("[{lang}] {first}"),
                        kind: "CODE",
                        content: code_trimmed,
                    });
                }
                code_buf.clear();
                code_lang.clear();
            } else {
                flush_para(&mut para_buf, &mut sections);
                in_code = true;
                code_lang = t.trim_start_matches('`').trim().to_string();
            }
            continue;
        }
        if in_code {
            code_buf.push_str(line);
            code_buf.push('\n');
        } else if line.trim().is_empty() {
            flush_para(&mut para_buf, &mut sections);
        } else {
            if !para_buf.is_empty() {
                para_buf.push('\n');
            }
            para_buf.push_str(line);
        }
    }
    if in_code && !code_buf.trim().is_empty() {
        let lang = if code_lang.is_empty() {
            "code"
        } else {
            &code_lang
        };
        sections.push(CopySection {
            label: format!("[{lang}] (unclosed)"),
            kind: "CODE",
            content: code_buf.trim_end_matches('\n').to_string(),
        });
    } else {
        flush_para(&mut para_buf, &mut sections);
    }

    sections
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VimMode {
    Insert,
    Normal,
    Search,
    Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MouseAction {
    ToggleMode,
    OpenProvider,
    OpenModel,
    OpenApiKeys,
    ToggleWeb,
    ToggleAgent,
    ToggleFailover,
    TogglePreview,
    SwapSide,
    OpenHistory,
    OpenCopy,
    OpenHelp,
    EnterInsert,
    EnterSearch,
    EnterCommand,
    StopStream,
    CheckOrInstallUpdate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResizeDivider {
    LeftCenter,
    CenterRight,
    PreviewSplit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusPane {
    Chat,
    History,
    Inspector,
}

#[derive(Clone)]
struct TuiArtifact {
    title: String,
    kind: String, // "markdown", "html", "svg", "code"
    content: String,
}

fn extract_artifacts(messages: &[WireMessage]) -> Vec<TuiArtifact> {
    let Some(last) = messages.iter().rev().find(|m| m.role == "assistant") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut in_code = false;
    let mut lang = String::new();
    let mut buf = String::new();

    let content = hyprpilot::agent::strip_tool_trace_blocks(&last.content);
    for line in content.lines() {
        let t = line.trim_start();
        if t.starts_with("```") {
            if in_code {
                in_code = false;
                let norm = lang.trim().to_ascii_lowercase();
                let body = buf.trim_end_matches('\n').to_string();
                let is_rich = matches!(norm.as_str(), "md" | "markdown" | "html" | "htm" | "svg");
                if !body.trim().is_empty() && (is_rich || body.lines().count() >= 4) {
                    let kind = match norm.as_str() {
                        "md" | "markdown" => "markdown",
                        "html" | "htm" => "html",
                        "svg" => "svg",
                        _ => "code",
                    }
                    .to_string();
                    let label_lang = if norm.is_empty() { "snippet" } else { &norm };
                    out.push(TuiArtifact {
                        title: format!("Artifact #{} ({label_lang})", out.len() + 1),
                        kind,
                        content: body,
                    });
                }
                lang.clear();
                buf.clear();
            } else {
                in_code = true;
                lang = t.trim_start_matches('`').trim().to_string();
            }
            continue;
        }
        if in_code {
            buf.push_str(line);
            buf.push('\n');
        }
    }

    // Fallback: if no fenced artifact, offer full assistant markdown reply as an on-demand artifact
    if out.is_empty() && !content.trim().is_empty() {
        out.push(TuiArtifact {
            title: "Reply Markdown".to_string(),
            kind: "markdown".to_string(),
            content,
        });
    }
    out
}

fn has_rich_md_artifact(messages: &[WireMessage]) -> bool {
    let Some(last) = messages.iter().rev().find(|m| m.role == "assistant") else {
        return false;
    };
    let lc = last.content.to_ascii_lowercase();
    lc.contains("```markdown")
        || lc.contains("```md")
        || lc.contains("```html")
        || lc.contains("```svg")
}

fn infer_model_specs(
    model: &str,
    provider_kind: &str,
) -> (&'static str, &'static str, &'static str) {
    let m = model.to_ascii_lowercase();
    let ctx = if m.contains("gemini") {
        "1M tokens"
    } else if m.contains("claude") {
        "200K tokens"
    } else if m.contains("gpt-4") || m.contains("o1") || m.contains("o3") || m.contains("o4") {
        "128K tokens"
    } else if m.contains("deepseek") || m.contains("llama") || m.contains("qwen") {
        "128K tokens"
    } else {
        "Standard"
    };

    let tier = if m.contains("free") {
        "Free Tier"
    } else if m.contains("flash-lite")
        || m.contains("mini")
        || m.contains("nano")
        || m.contains("haiku")
        || m.contains("8b")
        || m.contains("instant")
        || m.contains("flash")
    {
        "Fast / Low-Token"
    } else if m.contains("opus") || m.contains("pro") || m.contains("sonnet") || m.contains("r1") {
        "Reasoning / Pro"
    } else {
        "Balanced"
    };

    let api = match provider_kind {
        "Anthropic" => "Anthropic Messages",
        "Gemini" => "Gemini GenerateContent",
        _ => "OpenAI Chat Completions",
    };

    (ctx, tier, api)
}

enum TuiUpdateEvent {
    CheckFinished(Result<hyprpilot::updater::UpdateCheckResult, String>),
    InstallProgress(String),
    InstallFinished(Result<hyprpilot::updater::InstallOutcome, String>),
}

enum UpdateModalState {
    Checking,
    UpToDate {
        current: String,
        latest: String,
    },
    Available(hyprpilot::updater::UpdateInfo),
    Installing {
        version: String,
        progress: String,
    },
    Installed {
        version: String,
        install_dir: String,
        bin_path: std::path::PathBuf,
    },
    Error(String),
}

enum Modal {
    None,
    Provider(ListState),
    Model(ListState),
    History(ListState),
    Help {
        tab: usize,
        selected: usize,
        scroll: u16,
        awaiting_key: bool,
    },
    MarkdownPicker {
        files: Vec<String>,
        list_state: ListState,
        path_input: String,
    },
    MarkdownViewer {
        title: String,
        lines: Vec<Line<'static>>,
        scroll: u16,
    },
    PreviewFull {
        title: String,
        content: String,
        lines: Vec<Line<'static>>,
        scroll: u16,
    },
    ModelSpecs {
        scroll: u16,
    },
    CopyPicker {
        sections: Vec<CopySection>,
        list_state: ListState,
        raw_reply: String,
    },
    CopyLines {
        lines: Vec<String>,
        cursor: usize,
        anchor: Option<usize>,
        scroll: u16,
    },
    EditPicker {
        prompts: Vec<(usize, String)>,
        list_state: ListState,
    },
    Update {
        state: UpdateModalState,
        scroll: u16,
    },
    ApiKeys {
        list_state: ListState,
        /// `(id, name, requires_token, masked_preview)`
        entries: Vec<(String, String, bool, String)>,
        editing: bool,
        input: String,
        reveal: bool,
        status: Option<String>,
    },
    AgentPrompt {
        req: hyprpilot::agent::AgentPromptRequest,
        input: String,
        reveal: bool,
    },
    HoloGraph {
        selected: usize,
        domain_filter: usize,
        output_scroll: u16,
        snapshot_nodes: Vec<hyprpilot::agent::ToolTraceNode>,
        model: String,
    },
}

/// Owns raw mode + the alternate screen. Created *before* any terminal mode change so an early
/// `?` return, or a panic (via the hook installed in [`TerminalGuard::enter`]), always restores
/// the user's shell.
struct TerminalGuard;

/// Standard (RFC 4648) base64, used for OSC 52 clipboard writes.
fn base64_encode(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

fn restore_terminal() {
    let _ = execute!(
        io::stdout(),
        DisableBracketedPaste,
        DisableMouseCapture,
        PopKeyboardEnhancementFlags,
        LeaveAlternateScreen
    );
    let _ = disable_raw_mode();
}

impl TerminalGuard {
    fn enter(mouse_and_keys: bool) -> Result<Self> {
        static HOOK: std::sync::Once = std::sync::Once::new();
        HOOK.call_once(|| {
            let default_hook = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                restore_terminal();
                default_hook(info);
            }));
        });
        let guard = TerminalGuard;
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        if mouse_and_keys {
            execute!(stdout, EnableMouseCapture, EnableBracketedPaste)?;
            let _ = execute!(
                stdout,
                PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
            );
        }
        Ok(guard)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

type DaemonConn = (DaemonHandle, mpsc::UnboundedReceiver<DaemonEvent>);

/// Connection bookkeeping that keeps the render loop responsive while the daemon is away.
#[derive(Default)]
struct ConnState {
    /// In-flight background reconnect attempt.
    reconnect: Option<std::sync::mpsc::Receiver<Option<DaemonConn>>>,
    /// When the next attempt may start (exponential backoff, retried forever).
    next_attempt: Option<std::time::Instant>,
    attempts: u32,
    disconnected: bool,
    /// When the last prompt was sent; cleared by StreamStarted / StreamFinished.
    pending_since: Option<std::time::Instant>,
}

/// A prompt the daemon never acknowledges (dropped, rejected, daemon busy) must not lock the
/// input forever.
const PENDING_SEND_TIMEOUT: Duration = Duration::from_secs(20);

struct TuiClient {
    daemon: DaemonHandle,
    rx: mpsc::UnboundedReceiver<DaemonEvent>,
    snap: SessionSnapshot,
    compact_tool_outputs: bool,
    input: String,
    input_cursor: usize,
    prompt_history: Vec<String>,
    prompt_history_idx: Option<usize>,
    first_global_sync: bool,
    pending_send: bool,
    conn: ConnState,
    /// Set by `:edit N`: (conversation, messages kept before that prompt). The next Enter
    /// branches the chat instead of appending to it.
    branch_target: Option<(i64, usize)>,
    scroll_offset: u16,
    last_max_scroll: u16,
    auto_scroll: bool,
    modal: Modal,
    modal_filter: String,
    modal_filter_active: bool,
    history_search_results: Option<Vec<WireConversation>>,
    history_search_has_more: bool,
    modal_copy_preview_scroll: u16,
    modal_max_scroll: u16,
    modal_body_height: u16,
    should_quit: bool,
    tick: usize,
    local_notice: Option<String>,
    vim_mode: VimMode,
    focus: FocusPane,
    pending_g: bool,
    pending_w: bool,
    search_query: String,
    search_matches: Vec<usize>,
    search_match_idx: usize,
    command_buf: String,
    preview_open: bool,
    preview_artifacts: Vec<TuiArtifact>,
    preview_idx: usize,
    preview_scroll: u16,
    last_preview_max_scroll: u16,
    was_streaming: bool,
    history_state: ListState,
    inspector_model_state: ListState,
    help_cfg_state: ListState,
    force_panes: Option<bool>,
    chat_zoomed: bool,
    last_transcript_rect: Rect,
    last_transcript_inner_w: usize,
    last_left_rect: Option<Rect>,
    last_right_rect: Option<Rect>,
    rendered_transcript_lines: Vec<String>,
    transcript_row_artifacts: Vec<Option<TuiArtifact>>,
    copy_button_hitboxes: Vec<(usize, u16, u16, String)>,
    last_preview_bar_rect: Option<Rect>,
    preview_prev_x_range: Option<(u16, u16)>,
    preview_next_x_range: Option<(u16, u16)>,
    preview_copy_x_range: Option<(u16, u16)>,
    preview_full_x_range: Option<(u16, u16)>,
    preview_close_x_range: Option<(u16, u16)>,
    preview_full_copy_rect: Option<Rect>,
    stop_stream_rect: Option<Rect>,
    drag_anchor: Option<(usize, usize)>,
    drag_cursor: Option<(usize, usize)>,
    dragging: bool,
    last_header_rect: Rect,
    last_input_rect: Rect,
    last_footer_rect: Rect,
    last_specs_rect: Option<Rect>,
    last_models_rect: Option<Rect>,
    last_tips_rect: Option<Rect>,
    last_modal_rect: Option<Rect>,
    last_modal_list_rect: Option<Rect>,
    last_history_list_rect: Option<Rect>,
    last_new_chat_rect: Option<Rect>,
    header_hitboxes: Vec<(u16, u16, MouseAction)>,
    footer_hitboxes: Vec<(u16, u16, MouseAction)>,
    help_tab_hitboxes: Vec<(u16, u16, u16, usize)>,
    resizing_divider: Option<ResizeDivider>,
    last_full_area: Rect,
    preview_split_pct: u16,
    live_pane_ratios: Option<[u16; 3]>,
    available_update: Option<hyprpilot::updater::UpdateInfo>,
    active_update_install: Option<(String, String)>,
    update_rx: Option<std::sync::mpsc::Receiver<TuiUpdateEvent>>,
    update_check_manual: bool,
    installed_update_bin: Option<std::path::PathBuf>,
    restart_after_update: Option<std::path::PathBuf>,
    pending_attachments: Vec<hyprpilot::attachments::Attachment>,
    attachment_jobs: Vec<
        std::sync::mpsc::Receiver<std::result::Result<hyprpilot::attachments::Attachment, String>>,
    >,
    configured_providers: Option<std::collections::HashSet<String>>,
    bug_action_rx: Option<std::sync::mpsc::Receiver<String>>,
    key_test_rx: Option<std::sync::mpsc::Receiver<String>>,
}

impl TuiClient {
    fn connect() -> Result<Self> {
        let (daemon, rx) = connect_or_spawn_daemon(ClientKind::Tui)?;
        let empty = SessionSnapshot {
            provider_id: String::new(),
            provider_name: "Connecting...".into(),
            provider_kind: "-".into(),
            provider_auth: "-".into(),
            provider_base_url: "-".into(),
            model: "-".into(),
            linux_quick_mode: true,
            agent_mode: false,
            web_search_enabled: true,
            auto_failover: false,
            failover_provider_order: Vec::new(),
            workspace_context: true,
            adaptive_profile: true,
            user_profile_summary: String::new(),
            user_profile_notes: String::new(),
            use_os_keyring: false,
            mcp_servers_count: 0,
            mcp_tools_count: 0,
            preview_side: "right".into(),
            pane_ratios: [20, 60, 20],
            keybinds: TuiKeybinds::default(),
            auto_preview_md: true,
            zen_mode: true,
            start_mode: "insert".into(),
            show_tips: true,
            layout_names: Vec::new(),
            active_conversation_id: None,
            messages: Vec::new(),
            streaming: false,
            streaming_reply: String::new(),
            tool_trace: Vec::new(),
            status: "Connecting to background session...".into(),
            providers: Vec::new(),
            models: Vec::new(),
            history: Vec::new(),
            active_chat_ids: Vec::new(),
        };
        let mut client = Self {
            daemon,
            rx,
            snap: empty,
            compact_tool_outputs: true,
            input: String::new(),
            input_cursor: 0,
            prompt_history: Vec::new(),
            prompt_history_idx: None,
            first_global_sync: true,
            pending_send: false,
            conn: ConnState::default(),
            branch_target: None,
            scroll_offset: 0,
            last_max_scroll: 0,
            auto_scroll: true,
            modal: Modal::None,
            modal_filter: String::new(),
            modal_filter_active: false,
            history_search_results: None,
            history_search_has_more: false,
            modal_copy_preview_scroll: 0,
            modal_max_scroll: 0,
            modal_body_height: 16,
            should_quit: false,
            tick: 0,
            local_notice: None,
            vim_mode: VimMode::Insert,
            focus: FocusPane::Chat,
            pending_g: false,
            pending_w: false,
            search_query: String::new(),
            search_matches: Vec::new(),
            search_match_idx: 0,
            command_buf: String::new(),
            preview_open: false,
            preview_artifacts: Vec::new(),
            preview_idx: 0,
            preview_scroll: 0,
            last_preview_max_scroll: 0,
            was_streaming: false,
            history_state: ListState::default(),
            inspector_model_state: ListState::default(),
            help_cfg_state: ListState::default(),
            force_panes: None,
            chat_zoomed: false,
            last_transcript_rect: Rect::default(),
            last_transcript_inner_w: 76,
            last_left_rect: None,
            last_right_rect: None,
            rendered_transcript_lines: Vec::new(),
            transcript_row_artifacts: Vec::new(),
            copy_button_hitboxes: Vec::new(),
            last_preview_bar_rect: None,
            preview_prev_x_range: None,
            preview_next_x_range: None,
            preview_copy_x_range: None,
            preview_full_x_range: None,
            preview_close_x_range: None,
            preview_full_copy_rect: None,
            stop_stream_rect: None,
            drag_anchor: None,
            drag_cursor: None,
            dragging: false,
            last_header_rect: Rect::default(),
            last_input_rect: Rect::default(),
            last_footer_rect: Rect::default(),
            last_specs_rect: None,
            last_models_rect: None,
            last_tips_rect: None,
            last_modal_rect: None,
            last_modal_list_rect: None,
            last_history_list_rect: None,
            last_new_chat_rect: None,
            header_hitboxes: Vec::new(),
            footer_hitboxes: Vec::new(),
            help_tab_hitboxes: Vec::new(),
            resizing_divider: None,
            last_full_area: Rect::default(),
            preview_split_pct: 46,
            live_pane_ratios: None,
            available_update: None,
            active_update_install: None,
            update_rx: None,
            update_check_manual: false,
            installed_update_bin: None,
            restart_after_update: None,
            pending_attachments: Vec::new(),
            attachment_jobs: Vec::new(),
            configured_providers: hyprpilot::storage::config::AppConfig::load().ok().map(|c| {
                c.providers
                    .into_iter()
                    .filter(|p| p.is_configured())
                    .map(|p| p.id)
                    .collect()
            }),
            bug_action_rx: None,
            key_test_rx: None,
        };
        client.send_cmd(DaemonCmd::GetState);
        client.start_update_check(false);
        Ok(client)
    }

    fn start_update_check(&mut self, manual: bool) {
        self.update_check_manual = manual;
        if manual {
            self.modal = Modal::Update {
                state: UpdateModalState::Checking,
                scroll: 0,
            };
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.update_rx = Some(rx);
        std::thread::spawn(move || {
            let res = hyprpilot::updater::check_for_update_blocking().map_err(|e| format!("{e:#}"));
            let _ = tx.send(TuiUpdateEvent::CheckFinished(res));
        });
    }

    fn start_update_install(&mut self, info: hyprpilot::updater::UpdateInfo) {
        let initial_progress = format!("Downloading {}...", info.tag_name);
        self.active_update_install = Some((info.latest_version.clone(), initial_progress.clone()));
        self.modal = Modal::Update {
            state: UpdateModalState::Installing {
                version: info.latest_version.clone(),
                progress: initial_progress,
            },
            scroll: 0,
        };
        let (tx, rx) = std::sync::mpsc::channel();
        self.update_rx = Some(rx);
        std::thread::spawn(move || {
            let tx_prog = tx.clone();
            let res = hyprpilot::updater::download_and_install_blocking(&info, move |msg| {
                let _ = tx_prog.send(TuiUpdateEvent::InstallProgress(msg.to_string()));
            })
            .map_err(|e| format!("{e:#}"));
            let _ = tx.send(TuiUpdateEvent::InstallFinished(res));
        });
    }

    fn poll_updater(&mut self) {
        let mut events = Vec::new();
        let mut disconnected = false;
        if let Some(rx) = &self.update_rx {
            loop {
                match rx.try_recv() {
                    Ok(ev) => events.push(ev),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if disconnected {
            self.update_rx = None;
        }
        for ev in events {
            match ev {
                TuiUpdateEvent::CheckFinished(Ok(
                    hyprpilot::updater::UpdateCheckResult::UpdateAvailable(info),
                )) => {
                    self.local_notice = Some(format!(
                        "Update {} available — run :update to inspect What's New & install",
                        info.tag_name
                    ));
                    self.available_update = Some(info.clone());
                    if matches!(self.modal, Modal::Update { .. }) {
                        self.modal = Modal::Update {
                            state: UpdateModalState::Available(info),
                            scroll: 0,
                        };
                    }
                }
                TuiUpdateEvent::CheckFinished(Ok(
                    hyprpilot::updater::UpdateCheckResult::UpToDate {
                        current_version,
                        latest_version,
                    },
                )) => {
                    if matches!(self.modal, Modal::Update { .. }) {
                        self.modal = Modal::Update {
                            state: UpdateModalState::UpToDate {
                                current: current_version,
                                latest: latest_version,
                            },
                            scroll: 0,
                        };
                    } else if self.update_check_manual {
                        self.local_notice =
                            Some(format!("HyprPilot v{current_version} is up to date."));
                    }
                }
                TuiUpdateEvent::CheckFinished(Err(err)) => {
                    if matches!(self.modal, Modal::Update { .. }) {
                        self.modal = Modal::Update {
                            state: UpdateModalState::Error(err),
                            scroll: 0,
                        };
                    } else if self.update_check_manual {
                        self.local_notice = Some(format!("Update check failed: {err}"));
                    }
                }
                TuiUpdateEvent::InstallProgress(progress) => {
                    if let Some((_, ref mut p)) = self.active_update_install {
                        *p = progress.clone();
                    }
                    if let Modal::Update {
                        state: UpdateModalState::Installing { progress: p, .. },
                        ..
                    } = &mut self.modal
                    {
                        *p = progress;
                    }
                }
                TuiUpdateEvent::InstallFinished(Ok(outcome)) => {
                    let bin_path = outcome
                        .install_dir
                        .join(hyprpilot::platform::fs::binary_filename("hyprpilot-tui"));
                    self.active_update_install = None;
                    self.available_update = None;
                    self.installed_update_bin = Some(bin_path.clone());
                    self.local_notice = Some(format!(
                        "Updated to v{} — click Restart or press r",
                        outcome.installed_version
                    ));
                    self.modal = Modal::Update {
                        state: UpdateModalState::Installed {
                            version: outcome.installed_version,
                            install_dir: outcome.install_dir.display().to_string(),
                            bin_path,
                        },
                        scroll: 0,
                    };
                }
                TuiUpdateEvent::InstallFinished(Err(err)) => {
                    self.active_update_install = None;
                    self.modal = Modal::Update {
                        state: UpdateModalState::Error(err),
                        scroll: 0,
                    };
                }
            }
        }
    }

    fn poll_background_actions(&mut self) {
        let mut job_index = 0;
        while job_index < self.attachment_jobs.len() {
            match self.attachment_jobs[job_index].try_recv() {
                Ok(Ok(attachment)) => {
                    let name = attachment.filename.clone();
                    self.pending_attachments.push(attachment);
                    self.local_notice = Some(format!(
                        "Attached '{name}' ({} pending — sent with next prompt)",
                        self.pending_attachments.len()
                    ));
                    self.attachment_jobs.swap_remove(job_index);
                }
                Ok(Err(error)) => {
                    self.local_notice = Some(format!("Attach failed: {error}"));
                    self.attachment_jobs.swap_remove(job_index);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.local_notice =
                        Some("Attachment parsing worker stopped unexpectedly".into());
                    self.attachment_jobs.swap_remove(job_index);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => job_index += 1,
            }
        }
        if let Some(rx) = self.bug_action_rx.as_ref() {
            match rx.try_recv() {
                Ok(msg) => {
                    self.bug_action_rx = None;
                    self.local_notice = Some(msg);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.bug_action_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(rx) = self.key_test_rx.as_ref() {
            match rx.try_recv() {
                Ok(msg) => {
                    self.key_test_rx = None;
                    if let Modal::ApiKeys { status, .. } = &mut self.modal {
                        *status = Some(msg);
                    } else {
                        self.local_notice = Some(msg);
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.key_test_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    fn send_cmd(&mut self, cmd: DaemonCmd) {
        self.daemon.send(cmd);
    }

    fn scroll_chat_up(&mut self, lines: u16) {
        self.auto_scroll = false;
        self.scroll_offset = self.scroll_offset.saturating_sub(lines);
    }

    fn scroll_chat_down(&mut self, lines: u16) {
        let next = self.scroll_offset.saturating_add(lines);
        if next >= self.last_max_scroll {
            self.scroll_offset = self.last_max_scroll;
            self.auto_scroll = true;
        } else {
            self.scroll_offset = next;
            self.auto_scroll = false;
        }
    }

    /// Drives the background reconnect (never blocks the render loop) and expires a prompt the
    /// daemon never acknowledged.
    fn poll_connection(&mut self) {
        let now = std::time::Instant::now();
        if !self.pending_send {
            self.conn.pending_since = None;
        } else if self
            .conn
            .pending_since
            .is_some_and(|t| now.duration_since(t) > PENDING_SEND_TIMEOUT)
        {
            self.pending_send = false;
            self.conn.pending_since = None;
            self.local_notice = Some("No response from the daemon — prompt not sent".into());
        }
        if !self.conn.disconnected {
            return;
        }
        if let Some(rx) = &self.conn.reconnect {
            match rx.try_recv() {
                Ok(Some((daemon, new_rx))) => {
                    self.conn = ConnState::default();
                    self.daemon = daemon;
                    self.rx = new_rx;
                    self.local_notice = Some("Reconnected to shared daemon".into());
                    self.daemon.send(DaemonCmd::SelectConversation {
                        conversation_id: self.snap.active_conversation_id,
                    });
                }
                Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.conn.reconnect = None;
                    self.conn.attempts = self.conn.attempts.saturating_add(1);
                    let backoff = 250u64 << self.conn.attempts.min(5);
                    self.conn.next_attempt = Some(now + Duration::from_millis(backoff));
                    self.local_notice = Some(format!(
                        "Daemon unavailable — retrying in {:.1}s",
                        backoff as f64 / 1000.0
                    ));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
            return;
        }
        if self.conn.next_attempt.is_some_and(|t| now >= t) {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(connect_or_spawn_daemon(ClientKind::Tui).ok());
            });
            self.conn.reconnect = Some(rx);
            self.conn.next_attempt = None;
        }
    }

    fn poll_server(&mut self) {
        self.poll_connection();
        self.poll_updater();
        self.poll_background_actions();
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                DaemonEvent::Hello { .. } => {}
                DaemonEvent::GlobalSnapshot(gs) => {
                    self.snap.provider_id = gs.active_provider_id;
                    self.snap.provider_name = gs.provider_name;
                    self.snap.provider_kind = gs.provider_kind;
                    self.snap.provider_auth = gs.provider_auth;
                    self.snap.provider_base_url = gs.provider_base_url;
                    self.snap.model = gs.model;
                    self.snap.linux_quick_mode = gs.linux_quick_mode;
                    self.snap.agent_mode = gs.agent_mode;
                    self.snap.web_search_enabled = gs.web_search_enabled;
                    self.snap.auto_failover = gs.auto_failover;
                    self.snap.failover_provider_order = gs.failover_provider_order;
                    self.snap.workspace_context = gs.workspace_context;
                    self.snap.adaptive_profile = gs.adaptive_profile;
                    self.snap.user_profile_summary = gs.user_profile_summary;
                    self.snap.user_profile_notes = gs.user_profile_notes;
                    self.snap.use_os_keyring = gs.use_os_keyring;
                    self.snap.mcp_servers_count = gs.mcp_servers_count;
                    self.snap.mcp_tools_count = gs.mcp_tools_count;
                    self.refresh_configured_providers();
                    if let Some(req) = gs.pending_agent_prompt {
                        let already_open = matches!(
                            &self.modal,
                            Modal::AgentPrompt { req: cur, .. } if cur.request_id == req.request_id
                        );
                        if !already_open {
                            self.modal = Modal::AgentPrompt {
                                req,
                                input: String::new(),
                                reveal: false,
                            };
                        }
                    } else if matches!(self.modal, Modal::AgentPrompt { .. }) {
                        self.modal = Modal::None;
                    }
                    self.snap.providers = gs.providers;
                    self.snap.models = gs.models;
                    self.snap.preview_side = gs.tui_config.preview_side;
                    self.snap.pane_ratios = gs.tui_config.pane_ratios;
                    self.snap.keybinds = gs.tui_config.keybinds;
                    self.snap.auto_preview_md = gs.tui_config.auto_preview_md;
                    self.snap.zen_mode = gs.tui_config.zen_mode;
                    self.snap.start_mode = gs.tui_config.start_mode;
                    self.snap.show_tips = gs.tui_config.show_tips;
                    self.snap.layout_names = gs.tui_config.layouts.keys().cloned().collect();
                    self.snap.history = gs.history;
                    self.snap.active_chat_ids = gs
                        .active_streams
                        .into_iter()
                        .map(|s| s.conversation_id)
                        .collect();
                    self.snap.status = gs.status;
                    if self.first_global_sync {
                        self.first_global_sync = false;
                        if self.snap.start_mode.eq_ignore_ascii_case("normal") {
                            self.vim_mode = VimMode::Normal;
                        }
                    }
                    if let Some(active_id) = self.snap.active_conversation_id {
                        if let Some(pos) = self.snap.history.iter().position(|c| c.id == active_id)
                        {
                            self.history_state.select(Some(pos));
                        }
                    } else if !self.snap.history.is_empty()
                        && self.history_state.selected().is_none()
                    {
                        self.history_state.select(Some(0));
                    }
                    if let Some(pos) = self.snap.models.iter().position(|m| m == &self.snap.model) {
                        self.inspector_model_state.select(Some(pos));
                    } else if !self.snap.models.is_empty()
                        && self.inspector_model_state.selected().is_none()
                    {
                        self.inspector_model_state.select(Some(0));
                    }
                }
                DaemonEvent::ConversationSync(cv) => {
                    let switching_conv = self.snap.active_conversation_id != cv.conversation_id;
                    let finished_stream = !switching_conv && self.was_streaming && !cv.streaming;
                    self.was_streaming = cv.streaming;
                    self.pending_send = false;
                    self.snap.active_conversation_id = cv.conversation_id;
                    self.snap.messages = cv.messages;
                    self.snap.streaming = cv.streaming;
                    self.snap.streaming_reply = cv.streaming_reply;
                    self.snap.tool_trace = cv.tool_trace;
                    if let Some(active_id) = self.snap.active_conversation_id {
                        if let Some(pos) = self.snap.history.iter().position(|c| c.id == active_id)
                        {
                            self.history_state.select(Some(pos));
                        }
                    }
                    self.preview_artifacts = extract_artifacts(&self.snap.messages);
                    if self.preview_idx >= self.preview_artifacts.len() {
                        self.preview_idx = 0;
                    }
                    if finished_stream
                        && !self.snap.zen_mode
                        && self.snap.auto_preview_md
                        && has_rich_md_artifact(&self.snap.messages)
                    {
                        self.preview_open = true;
                        self.preview_scroll = 0;
                    }
                }
                DaemonEvent::StreamStarted {
                    conversation_id,
                    model,
                    user_prompt,
                    regenerate,
                    auto_follow_idle,
                    ..
                } => {
                    if !self.snap.active_chat_ids.contains(&conversation_id) {
                        self.snap.active_chat_ids.push(conversation_id);
                    }
                    let should_attach = self.snap.active_conversation_id == Some(conversation_id)
                        || (auto_follow_idle
                            && self.snap.active_conversation_id.is_none()
                            && self.snap.messages.is_empty()
                            && !self.snap.streaming);
                    if should_attach {
                        self.pending_send = false;
                        self.snap.active_conversation_id = Some(conversation_id);
                        if regenerate {
                            if self
                                .snap
                                .messages
                                .last()
                                .is_some_and(|m| m.role == "assistant")
                            {
                                self.snap.messages.pop();
                            }
                        } else if !user_prompt.is_empty() {
                            self.snap.messages.push(WireMessage {
                                role: "user".into(),
                                content: user_prompt,
                                model: Some(model.clone()),
                                stats: None,
                            });
                        }
                        self.snap.streaming = true;
                        self.snap.streaming_reply.clear();
                        self.snap.tool_trace.clear();
                        self.was_streaming = true;
                        self.snap.status = format!("Streaming ({model})...");
                    }
                }
                DaemonEvent::ProfileUpdated { message, summary } => {
                    self.snap.user_profile_summary = summary;
                    self.local_notice = Some(message);
                }
                DaemonEvent::StreamDelta {
                    conversation_id,
                    chunk,
                } => {
                    if self.snap.active_conversation_id == Some(conversation_id) {
                        self.was_streaming = true;
                        self.snap.streaming_reply.push_str(&chunk);
                        self.snap.streaming = true;
                    }
                }
                DaemonEvent::StreamProviderSwitched {
                    conversation_id,
                    provider_name,
                    model,
                    ..
                } => {
                    if self.snap.active_conversation_id == Some(conversation_id) {
                        self.snap.streaming = true;
                        self.snap.status = format!("Failover → {provider_name} ({model})...");
                    }
                }
                DaemonEvent::ToolTraceUpdated {
                    conversation_id,
                    node,
                } => {
                    if self.snap.active_conversation_id == Some(conversation_id) {
                        if let Some(existing) = self
                            .snap
                            .tool_trace
                            .iter_mut()
                            .find(|item| item.step == node.step)
                        {
                            *existing = node;
                        } else {
                            self.snap.tool_trace.push(node);
                        }
                    }
                }
                DaemonEvent::StreamFinished {
                    conversation_id,
                    model,
                    final_text,
                    stats,
                    error,
                } => {
                    self.snap
                        .active_chat_ids
                        .retain(|&id| id != conversation_id);
                    if self.snap.active_conversation_id == Some(conversation_id) {
                        let finished_stream = self.was_streaming;
                        let completed_trace = self.snap.tool_trace.clone();
                        self.was_streaming = false;
                        self.pending_send = false;
                        self.snap.streaming = false;
                        self.snap.streaming_reply.clear();
                        self.snap.tool_trace.clear();
                        if let Some(ref err) = error {
                            self.snap.messages.push(WireMessage {
                                role: "error".into(),
                                content: hyprpilot::agent::strip_tool_trace_blocks(&final_text),
                                model: Some(model),
                                stats: None,
                            });
                            if let Some(trace) =
                                hyprpilot::agent::format_tool_trace_block(&completed_trace)
                            {
                                self.snap.messages.push(WireMessage {
                                    role: "assistant".into(),
                                    content: trace,
                                    model: None,
                                    stats: None,
                                });
                            }
                            self.local_notice = Some(format!("Request error: {err}"));
                        } else if final_text.trim().is_empty() {
                            self.local_notice = Some("Stopped".to_string());
                        } else {
                            self.snap.messages.push(WireMessage {
                                role: "assistant".into(),
                                content: final_text,
                                model: Some(model),
                                stats,
                            });
                        }
                        self.preview_artifacts = extract_artifacts(&self.snap.messages);
                        if self.preview_idx >= self.preview_artifacts.len() {
                            self.preview_idx = 0;
                        }
                        if finished_stream
                            && error.is_none()
                            && !self.snap.zen_mode
                            && self.snap.auto_preview_md
                            && has_rich_md_artifact(&self.snap.messages)
                        {
                            self.preview_open = true;
                            self.preview_scroll = 0;
                        }
                    }
                }
                DaemonEvent::SearchResults {
                    query,
                    results,
                    has_more,
                    offset,
                } => {
                    if self.modal_filter == query {
                        self.history_search_has_more = has_more;
                        if offset == 0 {
                            self.history_search_results = Some(results);
                        } else {
                            let dest = self.history_search_results.get_or_insert_with(Vec::new);
                            for r in results {
                                if !dest.iter().any(|h| h.id == r.id) {
                                    dest.push(r);
                                }
                            }
                        }
                        if let Modal::History(ref mut st) = self.modal {
                            let len = self
                                .history_search_results
                                .as_ref()
                                .map(|v| v.len())
                                .unwrap_or(self.snap.history.len());
                            if len == 0 {
                                st.select(None);
                            } else if st.selected().is_none_or(|i| i >= len) {
                                st.select(Some(0));
                            }
                        }
                    }
                }
                DaemonEvent::Disconnected => {
                    self.snap.streaming = false;
                    self.was_streaming = false;
                    self.pending_send = false;
                    self.snap.active_chat_ids.clear();
                    self.local_notice = Some("Daemon disconnected — reconnecting...".into());
                    self.conn.disconnected = true;
                    self.conn.attempts = 0;
                    self.conn.next_attempt = Some(std::time::Instant::now());
                    break;
                }
                DaemonEvent::Shutdown => {
                    self.should_quit = true;
                }
            }
        }
    }

    fn input_char_len(&self) -> usize {
        self.input.chars().count()
    }

    fn byte_idx_at_char(&self, char_idx: usize) -> usize {
        self.input
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(self.input.len())
    }

    fn insert_char_at_cursor(&mut self, c: char) {
        let idx = self.input_cursor.min(self.input_char_len());
        let byte_idx = self.byte_idx_at_char(idx);
        self.input.insert(byte_idx, c);
        self.input_cursor = idx + 1;
    }

    fn handle_paste(&mut self, pasted: &str) {
        let normalized = pasted.replace("\r\n", "\n").replace('\r', "\n");
        let single_line = normalized.replace('\n', " ");
        match &mut self.modal {
            Modal::ApiKeys {
                editing,
                input,
                status,
                ..
            } => {
                if *editing {
                    input.push_str(single_line.trim());
                } else {
                    *status = Some("Press Enter or 'e' first to edit the selected key.".into());
                }
            }
            Modal::AgentPrompt { input, .. } => {
                input.push_str(&single_line);
            }
            Modal::None => match self.vim_mode {
                VimMode::Command => {
                    self.command_buf.push_str(&single_line);
                }
                VimMode::Search => {
                    self.search_query.push_str(&single_line);
                    self.update_search_matches();
                }
                _ => {
                    if self.vim_mode != VimMode::Insert {
                        self.vim_mode = VimMode::Insert;
                    }
                    for ch in normalized.chars() {
                        self.insert_char_at_cursor(ch);
                    }
                }
            },
            _ => {}
        }
    }

    fn delete_char_before_cursor(&mut self) {
        let idx = self.input_cursor.min(self.input_char_len());
        if idx == 0 {
            return;
        }
        let end = self.byte_idx_at_char(idx);
        let start = self.byte_idx_at_char(idx - 1);
        self.input.drain(start..end);
        self.input_cursor = idx - 1;
    }

    fn delete_char_at_cursor(&mut self) {
        let len = self.input_char_len();
        let idx = self.input_cursor.min(len);
        if idx >= len {
            return;
        }
        let start = self.byte_idx_at_char(idx);
        let end = self.byte_idx_at_char(idx + 1);
        self.input.drain(start..end);
    }

    fn clear_input(&mut self) {
        self.input.clear();
        self.input_cursor = 0;
        self.prompt_history_idx = None;
    }

    fn delete_prev_word(&mut self) {
        let mut idx = self.input_cursor.min(self.input_char_len());
        if idx == 0 {
            return;
        }
        let chars: Vec<char> = self.input.chars().collect();
        let mut new_idx = idx;
        while new_idx > 0 && chars[new_idx - 1].is_whitespace() {
            new_idx -= 1;
        }
        while new_idx > 0 && !chars[new_idx - 1].is_whitespace() {
            new_idx -= 1;
        }
        let start = self.byte_idx_at_char(new_idx);
        let end = self.byte_idx_at_char(idx);
        self.input.drain(start..end);
        idx = new_idx;
        self.input_cursor = idx;
    }

    fn filtered_providers(&self) -> Vec<(String, String, String)> {
        let q = self.modal_filter.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.snap.providers.clone();
        }
        self.snap
            .providers
            .iter()
            .filter(|(_, name, model)| {
                name.to_ascii_lowercase().contains(&q) || model.to_ascii_lowercase().contains(&q)
            })
            .cloned()
            .collect()
    }

    fn filtered_models(&self) -> Vec<String> {
        let q = self.modal_filter.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.snap.models.clone();
        }
        self.snap
            .models
            .iter()
            .filter(|m| m.to_ascii_lowercase().contains(&q))
            .cloned()
            .collect()
    }

    fn filtered_history(&self) -> Vec<WireConversation> {
        if let Some(ref results) = self.history_search_results {
            return results.clone();
        }
        let q = self.modal_filter.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.snap.history.clone();
        }
        self.snap
            .history
            .iter()
            .filter(|c| {
                c.title.to_ascii_lowercase().contains(&q)
                    || c.model.to_ascii_lowercase().contains(&q)
            })
            .cloned()
            .collect()
    }

    fn copy_text_to_clipboard(&mut self, text: &str, notice: &str) {
        if hyprpilot::platform::clipboard::copy_text_native(text).is_some() {
            self.local_notice = Some(notice.to_string());
        } else {
            // No native clipboard helper (SSH, minimal setups): ask the terminal itself via OSC 52.
            let seq = format!("\x1b]52;c;{}\x07", base64_encode(text.as_bytes()));
            let mut out = io::stdout();
            if out
                .write_all(seq.as_bytes())
                .and_then(|_| out.flush())
                .is_ok()
            {
                self.local_notice = Some(format!("{notice} (via terminal OSC 52)"));
            } else {
                self.local_notice = Some("Clipboard unavailable".into());
            }
        }
    }

    fn trigger_mouse_action(&mut self, action: MouseAction) {
        match action {
            MouseAction::ToggleMode => {
                self.vim_mode = if self.vim_mode == VimMode::Insert {
                    VimMode::Normal
                } else {
                    VimMode::Insert
                };
            }
            MouseAction::OpenProvider => self.open_provider_modal(),
            MouseAction::OpenModel => self.open_model_modal(),
            MouseAction::OpenApiKeys => self.open_api_keys_modal(),
            MouseAction::ToggleWeb => self.send_cmd(DaemonCmd::ToggleWebSearch),
            MouseAction::ToggleAgent => self.send_cmd(DaemonCmd::ToggleAgentMode),
            MouseAction::ToggleFailover => self.send_cmd(DaemonCmd::ToggleAutoFailover),
            MouseAction::TogglePreview => self.toggle_artifact_preview(),
            MouseAction::SwapSide => {
                let next_side = if self.snap.preview_side == "left" {
                    "right"
                } else {
                    "left"
                };
                self.send_cmd(DaemonCmd::SetPreviewSide {
                    side: next_side.to_string(),
                });
            }
            MouseAction::OpenHistory => self.open_history_modal(),
            MouseAction::OpenCopy => self.open_copy_modal(),
            MouseAction::OpenHelp => {
                self.modal = Modal::Help {
                    tab: 0,
                    selected: 0,
                    scroll: 0,
                    awaiting_key: false,
                };
            }
            MouseAction::EnterInsert => {
                self.focus = FocusPane::Chat;
                self.vim_mode = VimMode::Insert;
            }
            MouseAction::EnterSearch => {
                self.search_query.clear();
                self.search_matches.clear();
                self.vim_mode = VimMode::Search;
            }
            MouseAction::EnterCommand => {
                self.command_buf.clear();
                self.vim_mode = VimMode::Command;
            }
            MouseAction::CheckOrInstallUpdate => {
                if let Some(bin_path) = self.installed_update_bin.clone() {
                    self.restart_after_update = Some(bin_path);
                    self.should_quit = true;
                } else if let Some(info) = self.available_update.clone() {
                    self.modal = Modal::Update {
                        state: UpdateModalState::Available(info),
                        scroll: 0,
                    };
                } else {
                    self.start_update_check(true);
                }
            }
            MouseAction::StopStream => {
                if let Some(cid) = self.snap.active_conversation_id {
                    self.pending_send = false;
                    self.send_cmd(DaemonCmd::StopStream {
                        conversation_id: cid,
                    });
                    self.local_notice = Some("Stopping generation...".into());
                }
            }
        }
    }

    fn handle_modal_mouse(&mut self, me: MouseEvent) {
        let in_rect = |r: Rect| {
            me.column >= r.x
                && me.column < r.x + r.width
                && me.row >= r.y
                && me.row < r.y + r.height
        };
        match me.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(mr) = self.last_modal_rect {
                    if !in_rect(mr) {
                        // Never silently drop an active AgentPrompt without notifying the daemon.
                        if !matches!(self.modal, Modal::AgentPrompt { .. }) {
                            self.modal = Modal::None;
                        }
                        return;
                    }
                }
                if let Modal::Help {
                    tab,
                    selected,
                    scroll,
                    awaiting_key,
                } = &mut self.modal
                {
                    for &(ty, x0, x1, tidx) in &self.help_tab_hitboxes {
                        if me.row == ty && me.column >= x0 && me.column < x1 {
                            *tab = tidx;
                            *scroll = 0;
                            *awaiting_key = false;
                            return;
                        }
                    }
                    if *tab == 4 {
                        if let Some(lr) = self.last_modal_list_rect {
                            if me.row >= lr.y && me.row < lr.y + lr.height {
                                let idx = self.help_cfg_state.offset() + (me.row - lr.y) as usize;
                                if idx < 16 {
                                    *selected = idx;
                                    self.help_cfg_state.select(Some(idx));
                                    self.handle_modal_key(KeyCode::Enter);
                                }
                            }
                        }
                    }
                    return;
                }
                if let Modal::PreviewFull { content, .. } = &self.modal {
                    if let Some(cr) = self.preview_full_copy_rect {
                        if in_rect(cr) {
                            let txt = content.clone();
                            self.copy_text_to_clipboard(&txt, "Copied full preview to clipboard");
                            return;
                        }
                    }
                    return;
                }

                // List-based modals: click directly selects & activates item (scroll-offset aware)
                let prov_len = self.filtered_providers().len();
                let model_len = self.filtered_models().len();
                let hist_len = self.filtered_history().len();
                if let Some(mr) = self.last_modal_list_rect.or(self.last_modal_rect) {
                    let (list_top, list_bot) = if self.last_modal_list_rect.is_some() {
                        (mr.y, mr.y + mr.height)
                    } else {
                        (mr.y + 1, mr.y + mr.height.saturating_sub(1))
                    };
                    if me.row >= list_top && me.row < list_bot {
                        let rel = (me.row - list_top) as usize;
                        match &mut self.modal {
                            Modal::Provider(st) => {
                                let idx = st.offset() + rel;
                                if idx < prov_len {
                                    st.select(Some(idx));
                                    self.handle_modal_key(KeyCode::Enter);
                                }
                            }
                            Modal::Model(st) => {
                                let idx = st.offset() + rel;
                                if idx < model_len {
                                    st.select(Some(idx));
                                    self.handle_modal_key(KeyCode::Enter);
                                }
                            }
                            Modal::History(st) => {
                                let idx = st.offset() + rel;
                                if idx < hist_len {
                                    st.select(Some(idx));
                                    self.handle_modal_key(KeyCode::Enter);
                                }
                            }
                            Modal::MarkdownPicker {
                                files, list_state, ..
                            } => {
                                let idx = list_state.offset() + rel;
                                if idx < files.len() {
                                    list_state.select(Some(idx));
                                    self.handle_modal_key(KeyCode::Enter);
                                }
                            }
                            Modal::CopyPicker {
                                sections,
                                list_state,
                                ..
                            } => {
                                let idx = list_state.offset() + rel;
                                if idx < sections.len() {
                                    list_state.select(Some(idx));
                                    self.handle_modal_key(KeyCode::Enter);
                                }
                            }
                            Modal::EditPicker {
                                prompts,
                                list_state,
                            } => {
                                let idx = list_state.offset() + rel;
                                if idx < prompts.len() {
                                    list_state.select(Some(idx));
                                    self.handle_modal_key(KeyCode::Enter);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            MouseEventKind::ScrollUp => self.handle_modal_key(KeyCode::Up),
            MouseEventKind::ScrollDown => self.handle_modal_key(KeyCode::Down),
            _ => {}
        }
    }

    fn handle_mouse(&mut self, me: MouseEvent) {
        if !matches!(self.modal, Modal::None) {
            self.handle_modal_mouse(me);
            return;
        }
        let in_rect = |r: Rect| {
            me.column >= r.x
                && me.column < r.x + r.width
                && me.row >= r.y
                && me.row < r.y + r.height
        };
        let tr = self.last_transcript_rect;
        let inner_x_min = tr.x.saturating_add(1);
        let inner_x_max =
            tr.x.saturating_add(tr.width.saturating_sub(2))
                .max(inner_x_min);
        let inner_y_min = tr.y.saturating_add(1);
        let inner_y_max =
            tr.y.saturating_add(tr.height.saturating_sub(2))
                .max(inner_y_min);

        let clamp_to_transcript = |col: u16, row: u16| -> (usize, usize) {
            let cx = col
                .clamp(inner_x_min, inner_x_max)
                .saturating_sub(inner_x_min) as usize;
            let cy = row
                .clamp(inner_y_min, inner_y_max)
                .saturating_sub(inner_y_min) as usize;
            (cy + self.scroll_offset as usize, cx)
        };

        match me.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                self.drag_anchor = None;
                self.drag_cursor = None;
                self.dragging = false;
                self.resizing_divider = None;

                // 0. Pane divider drag-resize check (within ±1 column of pane boundaries)
                if let (Some(lr), Some(rr)) = (self.last_left_rect, self.last_right_rect) {
                    let b_left = lr.x + lr.width;
                    let b_right = rr.x;
                    if me.column.abs_diff(b_left) <= 1 {
                        self.resizing_divider = Some(ResizeDivider::LeftCenter);
                        self.live_pane_ratios = Some(self.snap.pane_ratios);
                        self.local_notice = Some("Resizing Left/Center pane...".into());
                        return;
                    }
                    if me.column.abs_diff(b_right) <= 1 {
                        self.resizing_divider = Some(ResizeDivider::CenterRight);
                        self.live_pane_ratios = Some(self.snap.pane_ratios);
                        self.local_notice = Some("Resizing Center/Right pane...".into());
                        return;
                    }
                } else if self.preview_open {
                    if let Some(rr) = self.last_right_rect {
                        if me.column.abs_diff(rr.x) <= 1 {
                            self.resizing_divider = Some(ResizeDivider::PreviewSplit);
                            self.local_notice = Some("Resizing Preview width...".into());
                            return;
                        }
                    } else if let Some(lr) = self.last_left_rect {
                        if me.column.abs_diff(lr.x + lr.width) <= 1 {
                            self.resizing_divider = Some(ResizeDivider::PreviewSplit);
                            self.local_notice = Some("Resizing Preview width...".into());
                            return;
                        }
                    }
                }

                // 0b. Clicking Preview bar: [◀] [▶] [Copy (y)] [Full] [×]
                if self.preview_open {
                    if let Some(pbar) = self.last_preview_bar_rect {
                        if in_rect(pbar) {
                            if let Some((px0, px1)) = self.preview_prev_x_range {
                                if me.column >= px0
                                    && me.column < px1
                                    && !self.preview_artifacts.is_empty()
                                {
                                    self.preview_idx = self.preview_idx.saturating_sub(1);
                                    self.preview_scroll = 0;
                                    return;
                                }
                            }
                            if let Some((nx0, nx1)) = self.preview_next_x_range {
                                if me.column >= nx0
                                    && me.column < nx1
                                    && !self.preview_artifacts.is_empty()
                                {
                                    self.preview_idx = (self.preview_idx + 1)
                                        .min(self.preview_artifacts.len() - 1);
                                    self.preview_scroll = 0;
                                    return;
                                }
                            }
                            if let Some((cx0, cx1)) = self.preview_copy_x_range {
                                if me.column >= cx0 && me.column < cx1 {
                                    if let Some(art) =
                                        self.preview_artifacts.get(self.preview_idx).cloned()
                                    {
                                        self.copy_text_to_clipboard(
                                            &art.content,
                                            &format!("Copied {} to clipboard", art.title),
                                        );
                                    }
                                    return;
                                }
                            }
                            if let Some((xx0, xx1)) = self.preview_close_x_range {
                                if me.column >= xx0 && me.column < xx1 {
                                    self.preview_open = false;
                                    if self.focus == FocusPane::Inspector {
                                        self.focus = FocusPane::Chat;
                                    }
                                    return;
                                }
                            }
                            self.open_preview_full_modal();
                            return;
                        }
                    }
                    if self.snap.preview_side == "left" {
                        if let Some(lr) = self.last_left_rect {
                            if in_rect(lr) {
                                self.focus = FocusPane::Inspector;
                                return;
                            }
                        }
                    } else if let Some(rr) = self.last_right_rect {
                        if in_rect(rr) {
                            self.focus = FocusPane::Inspector;
                            return;
                        }
                    }
                }

                // 0c. Clickable Stop button when streaming
                if let Some(sr) = self.stop_stream_rect {
                    if in_rect(sr) {
                        self.trigger_mouse_action(MouseAction::StopStream);
                        return;
                    }
                }

                // 1. Center Transcript: guard border rows, check [Copy] button hitboxes, then start pane-clamped drag
                if in_rect(tr) {
                    if me.column > tr.x
                        && me.column + 1 < tr.x + tr.width
                        && me.row > tr.y
                        && me.row + 1 < tr.y + tr.height
                    {
                        let row_idx = (me.row.saturating_sub(tr.y + 1)) as usize
                            + self.scroll_offset as usize;
                        let col_idx = me.column.saturating_sub(tr.x + 1);
                        for &(r_idx, x0, x1, ref txt) in &self.copy_button_hitboxes.clone() {
                            if r_idx == row_idx && col_idx >= x0 && col_idx < x1 {
                                self.copy_text_to_clipboard(
                                    txt,
                                    "Copied response/artifact to clipboard",
                                );
                                return;
                            }
                        }
                        let pos = clamp_to_transcript(me.column, me.row);
                        self.drag_anchor = Some(pos);
                        self.drag_cursor = Some(pos);
                        self.dragging = true;
                    }
                    self.focus = FocusPane::Chat;
                    return;
                }

                // 2. Top Header Pills
                if in_rect(self.last_header_rect) {
                    for &(x0, x1, act) in &self.header_hitboxes.clone() {
                        if me.column >= x0 && me.column < x1 {
                            self.trigger_mouse_action(act);
                            return;
                        }
                    }
                    return;
                }

                // 3. Input Box: clicking away from preview dismisses preview & enters Insert mode
                if in_rect(self.last_input_rect) {
                    self.preview_open = false;
                    self.focus = FocusPane::Chat;
                    self.vim_mode = VimMode::Insert;
                    return;
                }

                // 4. Bottom Shortcut Footer chips
                if in_rect(self.last_footer_rect) {
                    for &(x0, x1, act) in &self.footer_hitboxes.clone() {
                        if me.column >= x0 && me.column < x1 {
                            self.trigger_mouse_action(act);
                            return;
                        }
                    }
                    return;
                }

                // 5. Left Sidebar: Recent Chats (+ New Chat pill or click chat item)
                if let Some(lr) = self.last_left_rect {
                    if in_rect(lr) && !(self.preview_open && self.snap.preview_side == "left") {
                        self.preview_open = false;
                        if self.last_new_chat_rect.is_some_and(in_rect) {
                            self.focus = FocusPane::Chat;
                            self.vim_mode = VimMode::Insert;
                            self.auto_scroll = true;
                            self.send_cmd(DaemonCmd::SelectConversation {
                                conversation_id: None,
                            });
                            return;
                        }
                        self.focus = FocusPane::History;
                        self.vim_mode = VimMode::Normal;
                        if let Some(hlr) = self.last_history_list_rect {
                            if in_rect(hlr) {
                                let idx =
                                    self.history_state.offset() + ((me.row - hlr.y) / 2) as usize;
                                if let Some(conv) = self.snap.history.get(idx) {
                                    let id = conv.id;
                                    self.history_state.select(Some(idx));
                                    self.auto_scroll = true;
                                    self.send_cmd(DaemonCmd::SelectConversation {
                                        conversation_id: Some(id),
                                    });
                                }
                            }
                        }
                        return;
                    }
                }

                // 6. Right Inspector: Quick Model Switcher, Specs, or Tips
                if let Some(mr) = self.last_models_rect {
                    if in_rect(mr) {
                        self.focus = FocusPane::Inspector;
                        self.vim_mode = VimMode::Normal;
                        if me.row > mr.y && me.row + 1 < mr.y + mr.height {
                            // The list scrolls, so the clicked row is relative to the
                            // first visible item, not to the start of the model list.
                            let idx =
                                self.inspector_model_state.offset() + (me.row - mr.y - 1) as usize;
                            if let Some(model) = self.snap.models.get(idx).cloned() {
                                self.inspector_model_state.select(Some(idx));
                                self.send_cmd(DaemonCmd::SelectModel { model });
                            }
                        }
                        return;
                    }
                }
                if let Some(tr_tips) = self.last_tips_rect {
                    if in_rect(tr_tips) {
                        self.preview_open = false;
                        self.trigger_mouse_action(MouseAction::OpenHelp);
                        return;
                    }
                }
                if let Some(sr) = self.last_specs_rect {
                    if in_rect(sr) {
                        self.preview_open = false;
                        self.modal = Modal::ModelSpecs { scroll: 0 };
                    }
                }
            }
            MouseEventKind::Drag(MouseButton::Left) if self.resizing_divider.is_some() => {
                let fa = self.last_full_area;
                let rel_x = me.column.saturating_sub(fa.x) as u32;
                let total_w = (fa.width as u32).max(1);
                let pct = ((rel_x * 100) / total_w) as u16;
                match self.resizing_divider {
                    Some(ResizeDivider::LeftCenter) => {
                        let cur = self.live_pane_ratios.unwrap_or(self.snap.pane_ratios);
                        let r_right = cur[2].clamp(12, 45);
                        let max_left = 100u16.saturating_sub(r_right + 25);
                        let new_left = pct.clamp(12, max_left.max(12));
                        let new_center = 100u16.saturating_sub(new_left + r_right);
                        self.live_pane_ratios = Some([new_left, new_center, r_right]);
                    }
                    Some(ResizeDivider::CenterRight) => {
                        let cur = self.live_pane_ratios.unwrap_or(self.snap.pane_ratios);
                        let r_left = cur[0].clamp(12, 45);
                        let min_split = r_left + 25;
                        let split_pct = pct.clamp(min_split.min(88), 88);
                        let new_right = 100u16.saturating_sub(split_pct).max(12);
                        let new_center = 100u16.saturating_sub(r_left + new_right);
                        self.live_pane_ratios = Some([r_left, new_center, new_right]);
                    }
                    Some(ResizeDivider::PreviewSplit) => {
                        if self.snap.preview_side == "left" {
                            self.preview_split_pct = pct.clamp(20, 70);
                        } else {
                            self.preview_split_pct = 100u16.saturating_sub(pct).clamp(20, 70);
                        }
                    }
                    None => {}
                }
            }
            MouseEventKind::Up(MouseButton::Left) if self.resizing_divider.is_some() => {
                self.resizing_divider = None;
                if let Some(ratios) = self.live_pane_ratios.take() {
                    self.snap.pane_ratios = ratios;
                    self.send_cmd(DaemonCmd::SetPaneRatios { ratios });
                } else {
                    self.local_notice = Some(format!("Preview width: {}%", self.preview_split_pct));
                }
            }
            MouseEventKind::Drag(MouseButton::Left) if self.dragging => {
                self.drag_cursor = Some(clamp_to_transcript(me.column, me.row));
            }
            MouseEventKind::Up(MouseButton::Left) if self.dragging => {
                self.dragging = false;
                self.drag_cursor = Some(clamp_to_transcript(me.column, me.row));
                if let (Some(a), Some(b)) = (self.drag_anchor, self.drag_cursor) {
                    if a != b {
                        let text = extract_pane_selection(&self.rendered_transcript_lines, a, b);
                        if !text.trim().is_empty() {
                            let len = text.chars().count();
                            self.copy_text_to_clipboard(
                                &text,
                                &format!("Copied {len} chars from chat (sidebars excluded)"),
                            );
                        }
                    } else if let Some(Some(art)) = self.transcript_row_artifacts.get(a.0).cloned()
                    {
                        // Single-click on an assistant Markdown/artifact section opens it on the RIGHT sidebar!
                        if self.snap.preview_side != "right" {
                            self.snap.preview_side = "right".into();
                            self.send_cmd(DaemonCmd::SetPreviewSide {
                                side: "right".into(),
                            });
                        }
                        let title = art.title.clone();
                        if let Some(pos) = self
                            .preview_artifacts
                            .iter()
                            .position(|x| x.content == art.content)
                        {
                            self.preview_idx = pos;
                        } else {
                            self.preview_artifacts.insert(0, art);
                            self.preview_idx = 0;
                        }
                        self.preview_open = true;
                        self.preview_scroll = 0;
                        self.local_notice = Some(format!(
                            "Previewing on right: {title} (press p or Ctrl+E for Models)"
                        ));
                    } else {
                        // Clicked on non-artifact row (e.g. user message or blank) -> dismiss preview
                        self.preview_open = false;
                    }
                }
            }
            MouseEventKind::ScrollUp => {
                if let Some(lr) = self.last_left_rect {
                    if in_rect(lr) {
                        if self.preview_open && self.snap.preview_side == "left" {
                            self.preview_scroll = self.preview_scroll.saturating_sub(3);
                        } else if !self.snap.history.is_empty() {
                            let next = self
                                .history_state
                                .selected()
                                .map(|i| i.saturating_sub(1))
                                .unwrap_or(0);
                            self.history_state.select(Some(next));
                        }
                        return;
                    }
                }
                if let Some(rr) = self.last_right_rect {
                    if in_rect(rr) {
                        if self.preview_open && self.snap.preview_side != "left" {
                            self.preview_scroll = self.preview_scroll.saturating_sub(3);
                        } else if !self.snap.models.is_empty() {
                            let next = self
                                .inspector_model_state
                                .selected()
                                .map(|i| i.saturating_sub(1))
                                .unwrap_or(0);
                            self.inspector_model_state.select(Some(next));
                        }
                        return;
                    }
                }
                self.scroll_chat_up(3);
            }
            MouseEventKind::ScrollDown => {
                if let Some(lr) = self.last_left_rect {
                    if in_rect(lr) {
                        if self.preview_open && self.snap.preview_side == "left" {
                            self.preview_scroll = self.preview_scroll.saturating_add(3);
                        } else if !self.snap.history.is_empty() {
                            let next = self
                                .history_state
                                .selected()
                                .map(|i| (i + 1).min(self.snap.history.len() - 1))
                                .unwrap_or(0);
                            self.history_state.select(Some(next));
                        }
                        return;
                    }
                }
                if let Some(rr) = self.last_right_rect {
                    if in_rect(rr) {
                        if self.preview_open && self.snap.preview_side != "left" {
                            self.preview_scroll = self.preview_scroll.saturating_add(3);
                        } else if !self.snap.models.is_empty() {
                            let next = self
                                .inspector_model_state
                                .selected()
                                .map(|i| (i + 1).min(self.snap.models.len() - 1))
                                .unwrap_or(0);
                            self.inspector_model_state.select(Some(next));
                        }
                        return;
                    }
                }
                self.scroll_chat_down(3);
            }
            _ => {}
        }
    }

    fn open_copy_modal(&mut self) {
        let Some(last) = self
            .snap
            .messages
            .iter()
            .rev()
            .find(|m| m.role == "assistant")
            .map(|m| m.content.clone())
        else {
            self.local_notice = Some("No assistant reply to copy yet".into());
            return;
        };
        let sections = extract_copy_sections(&last);
        if sections.is_empty() {
            self.local_notice = Some("Assistant reply is empty".into());
            return;
        }
        let mut st = ListState::default();
        let default_idx = sections.iter().position(|s| s.kind == "CODE").unwrap_or(0);
        st.select(Some(default_idx));
        self.modal = Modal::CopyPicker {
            sections,
            list_state: st,
            raw_reply: last,
        };
    }

    fn handle_key(&mut self, code: KeyCode, mods: KeyModifiers) {
        if !matches!(self.modal, Modal::None) {
            self.handle_modal_key(code);
            return;
        }

        // Ctrl shortcuts work across Insert & Normal modes
        if mods.contains(KeyModifiers::CONTROL) {
            match code {
                KeyCode::Backspace | KeyCode::Char('h') if self.vim_mode == VimMode::Insert => {
                    self.delete_prev_word();
                }
                KeyCode::Char('h') if self.vim_mode == VimMode::Normal => {
                    self.focus = FocusPane::History;
                }
                KeyCode::Char('l') if self.vim_mode == VimMode::Normal && self.pending_w => {
                    self.pending_w = false;
                    self.focus = FocusPane::Inspector;
                }
                KeyCode::Char('w') if self.vim_mode == VimMode::Insert => {
                    self.delete_prev_word();
                }
                KeyCode::Char('w') if self.vim_mode == VimMode::Normal => {
                    if self.pending_w {
                        self.pending_w = false;
                        self.focus = match self.focus {
                            FocusPane::History => FocusPane::Chat,
                            FocusPane::Chat => FocusPane::Inspector,
                            FocusPane::Inspector => FocusPane::History,
                        };
                    } else {
                        self.pending_w = true;
                    }
                }
                KeyCode::Char('d') => {
                    if self.focus == FocusPane::Inspector && self.preview_open {
                        self.preview_scroll = self.preview_scroll.saturating_add(12);
                    } else {
                        self.scroll_chat_down(12);
                    }
                }
                KeyCode::Char('u') if self.vim_mode == VimMode::Insert => self.clear_input(),
                KeyCode::Char('u') => {
                    if self.focus == FocusPane::Inspector && self.preview_open {
                        self.preview_scroll = self.preview_scroll.saturating_sub(12);
                    } else {
                        self.scroll_chat_up(12);
                    }
                }
                KeyCode::Char('a') if self.vim_mode == VimMode::Insert => {
                    self.input_cursor = 0;
                }
                KeyCode::Char('e')
                    if self.vim_mode == VimMode::Insert && mods.contains(KeyModifiers::ALT) =>
                {
                    self.input_cursor = self.input_char_len();
                }
                KeyCode::Char('x') if self.snap.streaming => {
                    self.trigger_mouse_action(MouseAction::StopStream);
                }
                KeyCode::Char('j') if self.vim_mode == VimMode::Insert => {
                    self.insert_char_at_cursor('\n');
                }
                KeyCode::Char('q') => self.should_quit = true,
                KeyCode::Char('c') => {
                    if let (Some(a), Some(b)) = (self.drag_anchor, self.drag_cursor) {
                        if a != b {
                            let text =
                                extract_pane_selection(&self.rendered_transcript_lines, a, b);
                            if !text.trim().is_empty() {
                                let len = text.chars().count();
                                self.copy_text_to_clipboard(
                                    &text,
                                    &format!("Copied {len} chars to clipboard"),
                                );
                                return;
                            }
                        }
                    }
                    self.vim_mode = VimMode::Normal;
                    self.pending_g = false;
                    self.pending_w = false;
                    self.search_query.clear();
                    self.search_matches.clear();
                    self.command_buf.clear();
                    self.local_notice =
                        Some("Normal mode (press i to type, q or Ctrl+Q to hide)".into());
                }
                KeyCode::Char('p') => self.open_provider_modal(),
                KeyCode::Char('m') => self.open_model_modal(),
                KeyCode::Char('k') => self.open_api_keys_modal(),
                KeyCode::Char('g') => self.open_history_modal(),
                KeyCode::Char('o') => self.open_markdown_picker(),
                KeyCode::Char('e') => self.toggle_artifact_preview(),
                KeyCode::Char('t') => self.open_holo_modal(),
                KeyCode::Char('R') => self.regenerate_last(),
                KeyCode::Char('r') => self.send_cmd(DaemonCmd::FetchModels),
                KeyCode::Char('n') => {
                    self.scroll_offset = 0;
                    self.auto_scroll = true;
                    self.preview_open = false;
                    self.send_cmd(DaemonCmd::SelectConversation {
                        conversation_id: None,
                    });
                }
                KeyCode::Char('b') => {
                    self.force_panes = Some(!self.force_panes.unwrap_or(false));
                    self.chat_zoomed = false;
                }
                KeyCode::Char('z') => {
                    self.chat_zoomed = !self.chat_zoomed;
                }
                KeyCode::Left => {
                    self.vim_mode = VimMode::Normal;
                    self.focus = match self.focus {
                        FocusPane::Inspector => FocusPane::Chat,
                        FocusPane::Chat => FocusPane::History,
                        FocusPane::History => FocusPane::History,
                    };
                }
                KeyCode::Right => {
                    self.vim_mode = VimMode::Normal;
                    self.focus = match self.focus {
                        FocusPane::History => FocusPane::Chat,
                        FocusPane::Chat => FocusPane::Inspector,
                        FocusPane::Inspector => FocusPane::Inspector,
                    };
                }
                KeyCode::Char('y') => self.open_copy_modal(),
                _ => {}
            }
            return;
        }

        if mods.contains(KeyModifiers::ALT) {
            match code {
                KeyCode::Char('a') => {
                    self.send_cmd(DaemonCmd::ToggleAgentMode);
                }
                KeyCode::Char('w') => {
                    self.send_cmd(DaemonCmd::ToggleWebSearch);
                }
                KeyCode::Char('f') => {
                    self.send_cmd(DaemonCmd::ToggleAutoFailover);
                }
                KeyCode::Char('1') => {
                    self.vim_mode = VimMode::Normal;
                    self.focus = FocusPane::History;
                }
                KeyCode::Char('2') => {
                    self.focus = FocusPane::Chat;
                }
                KeyCode::Char('3') => {
                    self.vim_mode = VimMode::Normal;
                    self.focus = FocusPane::Inspector;
                }
                KeyCode::Char('p') => self.open_provider_modal(),
                KeyCode::Char('m') => self.open_model_modal(),
                KeyCode::Char('h') => self.open_history_modal(),
                KeyCode::Char('z') => self.send_cmd(DaemonCmd::ToggleZenMode),
                KeyCode::Enter if self.vim_mode == VimMode::Insert => {
                    self.insert_char_at_cursor('\n');
                }
                KeyCode::Up
                    if self.vim_mode == VimMode::Insert && !self.prompt_history.is_empty() =>
                {
                    let next = match self.prompt_history_idx {
                        None => self.prompt_history.len().saturating_sub(1),
                        Some(i) => i.saturating_sub(1),
                    };
                    self.prompt_history_idx = Some(next);
                    self.input = self.prompt_history[next].clone();
                    self.input_cursor = self.input_char_len();
                }
                KeyCode::Down if self.vim_mode == VimMode::Insert => {
                    if let Some(i) = self.prompt_history_idx {
                        if i + 1 < self.prompt_history.len() {
                            self.prompt_history_idx = Some(i + 1);
                            self.input = self.prompt_history[i + 1].clone();
                        } else {
                            self.prompt_history_idx = None;
                            self.input.clear();
                        }
                        self.input_cursor = self.input_char_len();
                    }
                }
                KeyCode::Backspace => self.delete_prev_word(),
                _ => {}
            }
            return;
        }

        if mods.contains(KeyModifiers::SHIFT)
            && code == KeyCode::Enter
            && self.vim_mode == VimMode::Insert
        {
            self.insert_char_at_cursor('\n');
            return;
        }

        match self.vim_mode {
            VimMode::Search => self.handle_search_key(code),
            VimMode::Command => self.handle_command_key(code),
            VimMode::Normal => self.handle_normal_key(code),
            VimMode::Insert => self.handle_insert_key(code),
        }
    }

    fn toggle_artifact_preview(&mut self) {
        if self.preview_open {
            self.preview_open = false;
            if self.focus == FocusPane::Inspector {
                self.focus = FocusPane::Chat;
            }
            return;
        }
        self.preview_artifacts = extract_artifacts(&self.snap.messages);
        if self.preview_artifacts.is_empty() {
            self.local_notice = Some("No assistant reply or artifact to preview yet".into());
            return;
        }
        self.preview_idx = 0;
        self.preview_scroll = 0;
        self.preview_open = true;
    }

    fn handle_insert_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                self.vim_mode = VimMode::Normal;
                self.pending_g = false;
                self.pending_w = false;
            }
            KeyCode::F(1) => {
                self.modal = Modal::Help {
                    tab: 0,
                    selected: 0,
                    scroll: 0,
                    awaiting_key: false,
                }
            }
            KeyCode::F(2) => self.open_provider_modal(),
            KeyCode::F(3) => self.open_model_modal(),
            KeyCode::F(4) => self.open_history_modal(),
            KeyCode::F(5) => self.send_cmd(DaemonCmd::FetchModels),
            KeyCode::F(6) => {
                self.vim_mode = VimMode::Normal;
                self.focus = match self.focus {
                    FocusPane::Chat => FocusPane::Inspector,
                    FocusPane::Inspector => FocusPane::History,
                    FocusPane::History => FocusPane::Chat,
                };
            }
            KeyCode::F(7) => self.send_cmd(DaemonCmd::ToggleZenMode),
            KeyCode::Tab => {
                self.vim_mode = VimMode::Normal;
                self.focus = match self.focus {
                    FocusPane::Chat => FocusPane::Inspector,
                    FocusPane::Inspector => FocusPane::History,
                    FocusPane::History => FocusPane::Chat,
                };
            }
            KeyCode::Enter => {
                let prompt = self.input.trim().to_string();
                if (!prompt.is_empty() || !self.pending_attachments.is_empty())
                    && !self.snap.streaming
                    && !self.pending_send
                {
                    self.pending_send = true;
                    self.conn.pending_since = Some(std::time::Instant::now());
                    if !prompt.is_empty()
                        && self.prompt_history.last().map(String::as_str) != Some(prompt.as_str())
                    {
                        self.prompt_history.push(prompt.clone());
                        if self.prompt_history.len() > 50 {
                            self.prompt_history.remove(0);
                        }
                    }
                    self.clear_input();
                    self.auto_scroll = true;
                    let cid = self.snap.active_conversation_id;
                    let full_prompt = if self.pending_attachments.is_empty() {
                        prompt
                    } else {
                        let atts = std::mem::take(&mut self.pending_attachments);
                        hyprpilot::attachments::compose_prompt_with_attachments(&prompt, &atts)
                    };
                    let cwd = std::env::current_dir()
                        .ok()
                        .map(|p| p.to_string_lossy().into_owned());
                    match self.branch_target.take() {
                        Some((bcid, keep)) if Some(bcid) == cid => {
                            self.send_cmd(DaemonCmd::BranchFrom {
                                conversation_id: bcid,
                                keep_messages: keep,
                                prompt: full_prompt,
                                cwd,
                            });
                        }
                        _ => {
                            self.send_cmd(DaemonCmd::SendPrompt {
                                conversation_id: cid,
                                prompt: full_prompt,
                                cwd,
                            });
                        }
                    }
                }
            }
            KeyCode::Left => {
                self.input_cursor = self.input_cursor.saturating_sub(1);
            }
            KeyCode::Right => {
                let len = self.input_char_len();
                if self.input_cursor < len {
                    self.input_cursor += 1;
                }
            }
            KeyCode::Home => self.input_cursor = 0,
            KeyCode::End => self.input_cursor = self.input_char_len(),
            KeyCode::Delete => self.delete_char_at_cursor(),
            KeyCode::Backspace => self.delete_char_before_cursor(),
            KeyCode::Up => self.scroll_chat_up(2),
            KeyCode::Down => self.scroll_chat_down(2),
            KeyCode::PageUp => self.scroll_chat_up(10),
            KeyCode::PageDown => self.scroll_chat_down(10),
            KeyCode::Char(c) => self.insert_char_at_cursor(c),
            _ => {}
        }
    }

    fn handle_normal_key(&mut self, code: KeyCode) {
        if self.pending_w {
            self.pending_w = false;
            match code {
                KeyCode::Char('h') | KeyCode::Left => {
                    self.focus = FocusPane::History;
                }
                KeyCode::Char('l') | KeyCode::Right => {
                    self.focus = FocusPane::Inspector;
                }
                KeyCode::Char('c') | KeyCode::Char('j') | KeyCode::Char('k') => {
                    self.focus = FocusPane::Chat;
                }
                KeyCode::Char('w') => {
                    self.focus = match self.focus {
                        FocusPane::History => FocusPane::Chat,
                        FocusPane::Chat => FocusPane::Inspector,
                        FocusPane::Inspector => FocusPane::History,
                    };
                }
                _ => {}
            }
            return;
        }

        let was_g = self.pending_g;
        self.pending_g = false;

        // Configured custom keybinds (loaded from tui.toml / Help Tab 5)
        let kb = self.snap.keybinds.clone();
        if key_matches(code, &kb.help) {
            self.trigger_mouse_action(MouseAction::OpenHelp);
            return;
        }
        if key_matches(code, &kb.toggle_preview) {
            self.toggle_artifact_preview();
            return;
        }
        if key_matches(code, &kb.swap_side) {
            self.trigger_mouse_action(MouseAction::SwapSide);
            return;
        }
        if key_matches(code, &kb.copy_section) {
            if self.focus == FocusPane::Inspector && self.preview_open {
                if let Some(art) = self.preview_artifacts.get(self.preview_idx).cloned() {
                    self.copy_text_to_clipboard(
                        &art.content,
                        &format!("Copied {} to clipboard", art.title),
                    );
                    return;
                }
            }
            self.open_copy_modal();
            return;
        }
        if key_matches(code, &kb.search) {
            self.search_query.clear();
            self.search_matches.clear();
            self.search_match_idx = 0;
            self.vim_mode = VimMode::Search;
            return;
        }
        if key_matches(code, &kb.command) {
            self.command_buf.clear();
            self.vim_mode = VimMode::Command;
            return;
        }
        if key_matches(code, &kb.focus_left) {
            self.focus = match self.focus {
                FocusPane::Inspector => FocusPane::Chat,
                FocusPane::Chat => FocusPane::History,
                FocusPane::History => FocusPane::History,
            };
            return;
        }
        if key_matches(code, &kb.focus_right) {
            self.focus = match self.focus {
                FocusPane::History => FocusPane::Chat,
                FocusPane::Chat => FocusPane::Inspector,
                FocusPane::Inspector => FocusPane::Inspector,
            };
            return;
        }
        if key_matches(code, &kb.new_chat) && !kb.new_chat.trim().eq_ignore_ascii_case("ctrl+n") {
            self.scroll_offset = 0;
            self.auto_scroll = true;
            self.preview_open = false;
            self.send_cmd(DaemonCmd::SelectConversation {
                conversation_id: None,
            });
            return;
        }

        match code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Esc => {
                self.drag_anchor = None;
                self.drag_cursor = None;
                self.dragging = false;
                self.local_notice = None;
                self.focus = FocusPane::Chat;
            }
            KeyCode::Char('i') | KeyCode::Char('a') | KeyCode::Char('o') => {
                self.focus = FocusPane::Chat;
                self.vim_mode = VimMode::Insert;
            }
            KeyCode::Char('R') => self.regenerate_last(),
            KeyCode::Char('?') | KeyCode::F(1) => self.trigger_mouse_action(MouseAction::OpenHelp),
            KeyCode::F(6) | KeyCode::Tab => {
                self.focus = match self.focus {
                    FocusPane::Chat => FocusPane::Inspector,
                    FocusPane::Inspector => FocusPane::History,
                    FocusPane::History => FocusPane::Chat,
                };
            }
            KeyCode::Left => {
                self.focus = match self.focus {
                    FocusPane::Inspector => FocusPane::Chat,
                    FocusPane::Chat => FocusPane::History,
                    FocusPane::History => FocusPane::History,
                };
            }
            KeyCode::Right => {
                self.focus = match self.focus {
                    FocusPane::History => FocusPane::Chat,
                    FocusPane::Chat => FocusPane::Inspector,
                    FocusPane::Inspector => FocusPane::Inspector,
                };
            }
            KeyCode::Char('j') | KeyCode::Down => match self.focus {
                FocusPane::Chat => self.scroll_chat_down(2),
                FocusPane::History => {
                    if !self.snap.history.is_empty() {
                        let next = self
                            .history_state
                            .selected()
                            .map(|i| (i + 1).min(self.snap.history.len() - 1))
                            .unwrap_or(0);
                        self.history_state.select(Some(next));
                    }
                }
                FocusPane::Inspector => {
                    if self.preview_open {
                        self.preview_scroll = (self.preview_scroll.saturating_add(2))
                            .min(self.last_preview_max_scroll);
                    } else if !self.snap.models.is_empty() {
                        let next = self
                            .inspector_model_state
                            .selected()
                            .map(|i| (i + 1).min(self.snap.models.len() - 1))
                            .unwrap_or(0);
                        self.inspector_model_state.select(Some(next));
                    }
                }
            },
            KeyCode::Char('k') | KeyCode::Up => match self.focus {
                FocusPane::Chat => self.scroll_chat_up(2),
                FocusPane::History => {
                    if !self.snap.history.is_empty() {
                        let next = self
                            .history_state
                            .selected()
                            .map(|i| i.saturating_sub(1))
                            .unwrap_or(0);
                        self.history_state.select(Some(next));
                    }
                }
                FocusPane::Inspector => {
                    if self.preview_open {
                        self.preview_scroll = self.preview_scroll.saturating_sub(2);
                    } else if !self.snap.models.is_empty() {
                        let next = self
                            .inspector_model_state
                            .selected()
                            .map(|i| i.saturating_sub(1))
                            .unwrap_or(0);
                        self.inspector_model_state.select(Some(next));
                    }
                }
            },
            KeyCode::Enter => match self.focus {
                FocusPane::History => {
                    if let Some(idx) = self.history_state.selected() {
                        if let Some(conv) = self.snap.history.get(idx) {
                            let id = conv.id;
                            self.auto_scroll = true;
                            self.focus = FocusPane::Chat;
                            self.send_cmd(DaemonCmd::SelectConversation {
                                conversation_id: Some(id),
                            });
                        }
                    }
                }
                FocusPane::Inspector if !self.preview_open => {
                    if let Some(idx) = self.inspector_model_state.selected() {
                        if let Some(model) = self.snap.models.get(idx).cloned() {
                            self.send_cmd(DaemonCmd::SelectModel { model });
                        }
                    }
                }
                _ => {
                    self.focus = FocusPane::Chat;
                    self.vim_mode = VimMode::Insert;
                }
            },
            KeyCode::Char('g') => {
                if was_g {
                    self.auto_scroll = false;
                    if self.focus == FocusPane::Inspector && self.preview_open {
                        self.preview_scroll = 0;
                    } else {
                        self.scroll_offset = 0;
                    }
                } else {
                    self.pending_g = true;
                }
            }
            KeyCode::Char('G') => {
                if self.focus == FocusPane::Inspector && self.preview_open {
                    self.preview_scroll = self.last_preview_max_scroll;
                } else {
                    self.auto_scroll = true;
                }
            }
            KeyCode::Char('n') => self.jump_search_match(true),
            KeyCode::Char('N') => self.jump_search_match(false),
            KeyCode::Char('x') if self.preview_open => {
                self.preview_open = false;
                if self.focus == FocusPane::Inspector {
                    self.focus = FocusPane::Chat;
                }
            }
            KeyCode::Char('[') if self.preview_open && !self.preview_artifacts.is_empty() => {
                self.preview_idx = self.preview_idx.saturating_sub(1);
                self.preview_scroll = 0;
            }
            KeyCode::Char(']') if self.preview_open && !self.preview_artifacts.is_empty() => {
                self.preview_idx = (self.preview_idx + 1).min(self.preview_artifacts.len() - 1);
                self.preview_scroll = 0;
            }
            KeyCode::Char('m') => self.open_model_modal(),
            KeyCode::Char('z') => self.chat_zoomed = !self.chat_zoomed,
            KeyCode::Char('Z') => self.send_cmd(DaemonCmd::ToggleZenMode),
            KeyCode::Char('I') => self.modal = Modal::ModelSpecs { scroll: 0 },
            KeyCode::Char('r') => self.send_cmd(DaemonCmd::FetchModels),
            KeyCode::F(2) => self.open_provider_modal(),
            KeyCode::F(3) => self.open_model_modal(),
            KeyCode::F(4) => self.open_history_modal(),
            KeyCode::F(5) => self.send_cmd(DaemonCmd::FetchModels),
            KeyCode::PageUp => self.scroll_chat_up(10),
            KeyCode::PageDown => self.scroll_chat_down(10),
            _ => {}
        }
    }

    fn handle_search_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                self.vim_mode = VimMode::Normal;
                self.search_query.clear();
                self.search_matches.clear();
            }
            KeyCode::Enter => {
                self.vim_mode = VimMode::Normal;
                if !self.search_matches.is_empty() {
                    self.jump_to_match_idx(0);
                } else if !self.search_query.trim().is_empty() {
                    self.local_notice = Some(format!("Pattern not found: {}", self.search_query));
                }
            }
            KeyCode::Backspace => {
                self.search_query.pop();
                self.update_search_matches();
            }
            KeyCode::Char(c) => {
                self.search_query.push(c);
                self.update_search_matches();
            }
            _ => {}
        }
    }

    fn update_search_matches(&mut self) {
        self.search_matches.clear();
        self.search_match_idx = 0;
        let q = self.search_query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return;
        }
        let mut lines: Vec<Line<'static>> = Vec::new();
        let w = self.last_transcript_inner_w.max(24);
        for m in &self.snap.messages {
            render_styled_message(
                &mut lines,
                &m.role,
                &m.content,
                &self.snap.model,
                false,
                w,
                m.stats.as_ref(),
                self.compact_tool_outputs,
            );
        }
        if self.snap.streaming
            && (!self.snap.streaming_reply.is_empty() || !self.snap.tool_trace.is_empty())
        {
            let live_content = hyprpilot::agent::format_tool_trace_block(&self.snap.tool_trace)
                .map(|block| format!("{block}\n{}", self.snap.streaming_reply))
                .unwrap_or_else(|| self.snap.streaming_reply.clone());
            render_styled_message_with_anim(
                &mut lines,
                "assistant",
                &live_content,
                &self.snap.model,
                true,
                w,
                None,
                self.compact_tool_outputs,
                (!self.snap.tool_trace.is_empty()).then_some(self.tick),
            );
        }
        for (row, line) in lines.iter().enumerate() {
            let plain: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
            if plain.to_ascii_lowercase().contains(&q) {
                self.search_matches.push(row);
            }
        }
        if let Some(&first_row) = self.search_matches.first() {
            self.auto_scroll = false;
            self.scroll_offset = (first_row as u16).saturating_sub(3);
        }
    }

    fn jump_to_match_idx(&mut self, idx: usize) {
        if self.search_matches.is_empty() {
            return;
        }
        self.search_match_idx = idx % self.search_matches.len();
        let target_row = self.search_matches[self.search_match_idx];
        self.auto_scroll = false;
        self.scroll_offset = (target_row as u16).saturating_sub(3);
        self.local_notice = Some(format!(
            "Match {}/{} for '{}'",
            self.search_match_idx + 1,
            self.search_matches.len(),
            self.search_query
        ));
    }

    fn jump_search_match(&mut self, forward: bool) {
        if self.search_matches.is_empty() {
            if !self.search_query.trim().is_empty() {
                self.local_notice = Some(format!("Pattern not found: {}", self.search_query));
            }
            return;
        }
        let next = if forward {
            (self.search_match_idx + 1) % self.search_matches.len()
        } else if self.search_match_idx == 0 {
            self.search_matches.len() - 1
        } else {
            self.search_match_idx - 1
        };
        self.jump_to_match_idx(next);
    }

    fn handle_command_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                self.vim_mode = VimMode::Normal;
                self.command_buf.clear();
            }
            KeyCode::Backspace => {
                self.command_buf.pop();
            }
            KeyCode::Enter => {
                let cmd = self.command_buf.trim().to_string();
                self.command_buf.clear();
                self.vim_mode = VimMode::Normal;
                self.execute_vim_command(&cmd);
            }
            KeyCode::Char(c) => self.command_buf.push(c),
            _ => {}
        }
    }

    /// `:edit [N]`: loads your Nth prompt of this chat (1-based, default the last) into the
    /// input; Enter then resends it as a new branch, keeping the original chat intact.
    fn start_branch_edit(&mut self, arg: &str) {
        let Some(cid) = self.snap.active_conversation_id else {
            self.local_notice = Some("Open a chat first (:edit works on saved chats)".into());
            return;
        };
        let user_idx: Vec<usize> = self
            .snap
            .messages
            .iter()
            .enumerate()
            .filter(|(_, m)| m.role == "user")
            .map(|(i, _)| i)
            .collect();
        let n = if arg.is_empty() {
            if user_idx.len() >= 2 {
                let prompts: Vec<(usize, String)> = user_idx
                    .iter()
                    .enumerate()
                    .map(|(i, &mi)| {
                        (
                            i + 1,
                            hyprpilot::attachments::format_prompt_for_display(
                                &self.snap.messages[mi].content,
                            ),
                        )
                    })
                    .collect();
                let mut list_state = ListState::default();
                list_state.select(Some(prompts.len() - 1));
                self.modal = Modal::EditPicker {
                    prompts,
                    list_state,
                };
                return;
            }
            user_idx.len()
        } else {
            arg.parse::<usize>().unwrap_or(0)
        };
        let Some(&msg_i) = n.checked_sub(1).and_then(|k| user_idx.get(k)) else {
            self.local_notice = Some(format!(
                "Usage: :edit [N] — N between 1 and {}",
                user_idx.len()
            ));
            return;
        };
        let parsed =
            hyprpilot::attachments::extract_prompt_parts(&self.snap.messages[msg_i].content);
        let text = parsed.text;
        self.pending_attachments = parsed
            .images
            .into_iter()
            .map(|img| hyprpilot::attachments::Attachment {
                filename: img.filename,
                kind: hyprpilot::attachments::AttachmentKind::Image {
                    mime_type: img.mime_type,
                    base64: img.base64,
                },
            })
            .collect();
        // Only user/assistant rows are stored; local error rows must not shift the count.
        let keep = self.snap.messages[..msg_i]
            .iter()
            .filter(|m| m.role == "user" || m.role == "assistant")
            .count();
        self.input_cursor = text.chars().count();
        self.input = text;
        self.branch_target = Some((cid, keep));
        self.vim_mode = VimMode::Insert;
        self.focus = FocusPane::Chat;
        self.local_notice = Some(format!(
            "Editing prompt {n} — Enter sends it as a new branch (Esc to keep editing)"
        ));
    }

    fn regenerate_last(&mut self) {
        if self.snap.streaming || self.pending_send {
            self.local_notice = Some("Already streaming — press Ctrl+X to stop first".into());
            return;
        }
        let Some(cid) = self.snap.active_conversation_id else {
            self.local_notice = Some("Open a conversation first to retry/regenerate".into());
            return;
        };
        if !self.snap.messages.iter().any(|m| m.role == "user") {
            self.local_notice = Some("No prompt in this chat to retry".into());
            return;
        }
        self.auto_scroll = true;
        self.pending_send = true;
        self.conn.pending_since = Some(std::time::Instant::now());
        self.send_cmd(DaemonCmd::RegenerateLast {
            conversation_id: cid,
        });
        self.local_notice = Some("Retrying last prompt...".into());
    }

    fn execute_vim_command(&mut self, raw: &str) {
        let mut parts = raw.split_whitespace();
        let Some(cmd) = parts.next() else {
            return;
        };
        let arg = parts.next().unwrap_or("");
        match cmd {
            "q" | "quit" | "wq" => self.should_quit = true,
            "rename" => {
                let rest: String = raw
                    .trim_start()
                    .strip_prefix("rename")
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if let Some(cid) = self.snap.active_conversation_id {
                    if rest.is_empty() {
                        self.local_notice = Some("Usage: :rename <new title>".into());
                    } else {
                        self.send_cmd(DaemonCmd::RenameConversation {
                            conversation_id: cid,
                            title: rest,
                        });
                    }
                } else {
                    self.local_notice = Some("Open a saved chat first to rename it".into());
                }
            }
            "export" => {
                let target = raw.trim_start().strip_prefix("export").unwrap_or("").trim();
                if let Some(cid) = self.snap.active_conversation_id {
                    let path = if target.is_empty() {
                        let chat_title = self
                            .snap
                            .history
                            .iter()
                            .find(|c| c.id == cid)
                            .map(|c| c.title.as_str())
                            .unwrap_or("hyprpilot-chat");
                        let suggested =
                            hyprpilot::export::suggested_export_filename(chat_title, "md");
                        expand_user_path(&format!("~/{suggested}"))
                    } else {
                        expand_user_path(target)
                    };
                    match hyprpilot::storage::db::HistoryDb::open_default().and_then(|db| {
                        hyprpilot::export::export_conversation_to_path(&db, cid, &path)
                    }) {
                        Ok(n) => {
                            self.local_notice =
                                Some(format!("Exported {n} messages to {}", path.display()));
                        }
                        Err(e) => self.local_notice = Some(format!("Export failed: {e}")),
                    }
                } else {
                    self.local_notice = Some("Open a saved chat first to export it".into());
                }
            }
            "import" => {
                let target = raw.trim_start().strip_prefix("import").unwrap_or("").trim();
                if target.is_empty() {
                    self.local_notice = Some("Usage: :import <path/to/chat.json>".into());
                } else {
                    let path = expand_user_path(target);
                    match hyprpilot::storage::db::HistoryDb::open_default()
                        .and_then(|db| hyprpilot::export::import_conversation_from_json(&db, &path))
                    {
                        Ok((cid, title, n)) => {
                            self.send_cmd(DaemonCmd::GetState);
                            self.send_cmd(DaemonCmd::SelectConversation {
                                conversation_id: Some(cid),
                            });
                            self.local_notice = Some(format!("Imported '{title}' ({n} messages)"));
                        }
                        Err(e) => self.local_notice = Some(format!("Import failed: {e}")),
                    }
                }
            }
            "attach" => {
                let target = raw.trim_start().strip_prefix("attach").unwrap_or("").trim();
                if target.is_empty() {
                    self.local_notice = Some(format!(
                        "{} attachment(s) pending. Usage: :attach <file|image> or :attach clear",
                        self.pending_attachments.len()
                    ));
                } else if target.eq_ignore_ascii_case("clear") {
                    self.pending_attachments.clear();
                    self.local_notice = Some("Cleared pending attachments".into());
                } else {
                    let expanded = expand_user_path(target);
                    let (tx, rx) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        let result = hyprpilot::storage::config::AppConfig::load()
                            .and_then(|config| {
                                hyprpilot::attachments::load_attachment_with_ocria(
                                    &expanded,
                                    config.use_ocria_for_attachments,
                                )
                            })
                            .map_err(|error| format!("{error:#}"));
                        let _ = tx.send(result);
                    });
                    self.attachment_jobs.push(rx);
                    self.local_notice = Some("Preparing attachment in the background...".into());
                }
            }
            "agent" => {
                self.send_cmd(DaemonCmd::ToggleAgentMode);
            }
            "web" => {
                self.send_cmd(DaemonCmd::ToggleWebSearch);
            }
            "failover" | "autofailover" => {
                let lower = arg.to_ascii_lowercase();
                if lower == "on" || lower == "enable" {
                    self.send_cmd(DaemonCmd::SetAutoFailover { enabled: true });
                } else if lower == "off" || lower == "disable" {
                    self.send_cmd(DaemonCmd::SetAutoFailover { enabled: false });
                } else if lower == "status" {
                    let state = if self.snap.auto_failover { "ON" } else { "OFF" };
                    let order = if self.snap.failover_provider_order.is_empty() {
                        "default".to_string()
                    } else {
                        self.snap.failover_provider_order.join(" → ")
                    };
                    self.local_notice = Some(format!("Auto-Failover {state} | Order: {order}"));
                } else if lower == "order" {
                    self.send_cmd(DaemonCmd::SetFailoverOrder {
                        provider_ids: Vec::new(),
                    });
                } else if let Some(rest) = arg.get(5..).filter(|_| lower.starts_with("order ")) {
                    let trimmed = rest.trim();
                    let ids = if trimmed.is_empty()
                        || trimmed.eq_ignore_ascii_case("clear")
                        || trimmed.eq_ignore_ascii_case("reset")
                    {
                        Vec::new()
                    } else {
                        trimmed
                            .split(|c: char| c == ',' || c.is_whitespace())
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(str::to_string)
                            .collect()
                    };
                    self.send_cmd(DaemonCmd::SetFailoverOrder { provider_ids: ids });
                } else {
                    self.send_cmd(DaemonCmd::ToggleAutoFailover);
                }
            }
            "keyring" => match arg.to_ascii_lowercase().as_str() {
                "on" | "enable" => self.send_cmd(DaemonCmd::SetUseOsKeyring { enabled: true }),
                "off" | "disable" => self.send_cmd(DaemonCmd::SetUseOsKeyring { enabled: false }),
                _ => {
                    let state = if self.snap.use_os_keyring { "ON" } else { "OFF" };
                    let avail = if hyprpilot::platform::keyring::is_available() {
                        "available"
                    } else {
                        "unavailable"
                    };
                    self.local_notice = Some(format!(
                        "OS Keyring: {state} ({}, {avail})",
                        hyprpilot::platform::keyring::backend_name()
                    ));
                }
            },
            "mcp" => {
                let mut parts = arg.split_whitespace();
                let sub = parts.next().unwrap_or("list").to_ascii_lowercase();
                match sub.as_str() {
                    "refresh" | "reload" => self.send_cmd(DaemonCmd::RefreshMcpTools),
                    "toggle" => {
                        if let Some(id) = parts.next() {
                            self.send_cmd(DaemonCmd::ToggleMcpServer { id: id.to_string() });
                        } else {
                            self.local_notice = Some("Usage: :mcp toggle <id>".into());
                        }
                    }
                    "remove" | "rm" | "del" => {
                        if let Some(id) = parts.next() {
                            self.send_cmd(DaemonCmd::RemoveMcpServer { id: id.to_string() });
                        } else {
                            self.local_notice = Some("Usage: :mcp remove <id>".into());
                        }
                    }
                    "add" => {
                        let Some(id) = parts.next() else {
                            self.local_notice =
                                Some("Usage: :mcp add <id> <http-url | command args...>".into());
                            return;
                        };
                        let rest: Vec<&str> = parts.collect();
                        if rest.is_empty() {
                            self.local_notice =
                                Some("Usage: :mcp add <id> <http-url | command args...>".into());
                            return;
                        }
                        let first = rest[0];
                        let server = if first.starts_with("http://") || first.starts_with("https://")
                        {
                            hyprpilot::mcp::McpServerConfig {
                                id: id.to_string(),
                                name: id.to_string(),
                                transport: hyprpilot::mcp::McpTransport::Http,
                                enabled: true,
                                url: first.to_string(),
                                ..Default::default()
                            }
                        } else {
                            hyprpilot::mcp::McpServerConfig {
                                id: id.to_string(),
                                name: id.to_string(),
                                transport: hyprpilot::mcp::McpTransport::Stdio,
                                enabled: true,
                                command: first.to_string(),
                                args: rest[1..].iter().map(|s| (*s).to_string()).collect(),
                                ..Default::default()
                            }
                        };
                        self.send_cmd(DaemonCmd::AddMcpServer { server });
                    }
                    _ => {
                        let list = hyprpilot::storage::config::AppConfig::load()
                            .map(|c| {
                                c.mcp_servers
                                    .into_iter()
                                    .map(|s| {
                                        let st = if s.enabled { "on" } else { "off" };
                                        format!("{}[{st}]", s.id)
                                    })
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            })
                            .unwrap_or_default();
                        let summary = if list.is_empty() {
                            "none".to_string()
                        } else {
                            list
                        };
                        self.local_notice = Some(format!(
                            "MCP: {} server(s) ({summary}), {} tool(s) loaded",
                            self.snap.mcp_servers_count, self.snap.mcp_tools_count
                        ));
                    }
                }
            }
            "workspace" => match arg.to_ascii_lowercase().as_str() {
                "on" | "enable" => self.send_cmd(DaemonCmd::SetWorkspaceContext { enabled: true }),
                "off" | "disable" => {
                    self.send_cmd(DaemonCmd::SetWorkspaceContext { enabled: false })
                }
                _ => self.send_cmd(DaemonCmd::SetWorkspaceContext {
                    enabled: !self.snap.workspace_context,
                }),
            },
            "profile" => {
                let lower = arg.to_ascii_lowercase();
                match lower.as_str() {
                    "on" | "enable" => {
                        self.send_cmd(DaemonCmd::SetAdaptiveProfile { enabled: true })
                    }
                    "off" | "disable" => {
                        self.send_cmd(DaemonCmd::SetAdaptiveProfile { enabled: false })
                    }
                    "refresh" | "update" => self.send_cmd(DaemonCmd::RefreshUserProfile),
                    "clear" | "reset" => self.send_cmd(DaemonCmd::ClearUserProfile),
                    "notes" => {
                        if self.snap.user_profile_notes.trim().is_empty() {
                            self.local_notice = Some(
                                "No custom profile notes set. Use :profile notes <text>".into(),
                            );
                        } else {
                            self.local_notice = Some(format!(
                                "Profile notes: {}",
                                self.snap.user_profile_notes.trim()
                            ));
                        }
                    }
                    _ if lower.starts_with("notes ") => {
                        let rest = arg[6..].trim();
                        let notes = if rest.eq_ignore_ascii_case("clear")
                            || rest.eq_ignore_ascii_case("reset")
                        {
                            String::new()
                        } else {
                            rest.to_string()
                        };
                        self.send_cmd(DaemonCmd::UpdateUserProfileNotes { notes });
                    }
                    _ => {
                        let state = if self.snap.adaptive_profile {
                            "ON"
                        } else {
                            "OFF"
                        };
                        let summary = if self.snap.user_profile_summary.trim().is_empty() {
                            "No prompt profile built yet — updates automatically after a few chats."
                                .to_string()
                        } else {
                            self.snap.user_profile_summary.clone()
                        };
                        self.local_notice = Some(format!("Profile {state}: {summary}"));
                    }
                }
            }
            "telemetry" => match arg.to_ascii_lowercase().as_str() {
                "on" | "enable" => {
                    match hyprpilot::storage::config::AppConfig::load().and_then(|mut cfg| {
                        cfg.telemetry_enabled = true;
                        cfg.ensure_telemetry_install_id();
                        let id = cfg.telemetry_install_id.clone();
                        cfg.save()?;
                        Ok(id)
                    }) {
                        Ok(id) => {
                            self.send_cmd(DaemonCmd::ReloadConfig);
                            self.local_notice = Some(format!(
                                "Anonymous telemetry ON (ID: {}...) — no prompts/paths/keys sent.",
                                &id[..8.min(id.len())]
                            ));
                        }
                        Err(e) => self.local_notice = Some(format!("Telemetry update failed: {e}")),
                    }
                }
                "off" | "disable" => {
                    match hyprpilot::storage::config::AppConfig::load().and_then(|mut cfg| {
                        cfg.telemetry_enabled = false;
                        cfg.save()?;
                        Ok(())
                    }) {
                        Ok(()) => {
                            self.send_cmd(DaemonCmd::ReloadConfig);
                            self.local_notice = Some("Anonymous telemetry disabled.".into());
                        }
                        Err(e) => self.local_notice = Some(format!("Telemetry update failed: {e}")),
                    }
                }
                "reset" => {
                    match hyprpilot::storage::config::AppConfig::load().and_then(|mut cfg| {
                        cfg.telemetry_install_id = hyprpilot::telemetry::generate_uuid_v4();
                        let id = cfg.telemetry_install_id.clone();
                        cfg.save()?;
                        Ok(id)
                    }) {
                        Ok(id) => {
                            self.send_cmd(DaemonCmd::ReloadConfig);
                            self.local_notice = Some(format!(
                                "Generated fresh anonymous UUIDv4: {}",
                                &id[..13.min(id.len())]
                            ));
                        }
                        Err(e) => self.local_notice = Some(format!("Telemetry reset failed: {e}")),
                    }
                }
                "url" => {
                    let url_val = parts.next().unwrap_or("").trim().to_string();
                    if url_val.is_empty() {
                        self.local_notice =
                            Some("Usage: :telemetry url <https://your-server>".into());
                    } else {
                        match hyprpilot::storage::config::AppConfig::load().and_then(|mut cfg| {
                            cfg.telemetry_endpoint = url_val.clone();
                            cfg.save()?;
                            Ok(())
                        }) {
                            Ok(()) => {
                                self.send_cmd(DaemonCmd::ReloadConfig);
                                self.local_notice =
                                    Some(format!("Telemetry server set to {url_val}"));
                            }
                            Err(e) => {
                                self.local_notice = Some(format!("Telemetry URL save failed: {e}"))
                            }
                        }
                    }
                }
                "flush" => {
                    self.send_cmd(DaemonCmd::FlushTelemetry);
                    self.local_notice =
                        Some("Flushing queued telemetry batch in background...".into());
                }
                _ => match hyprpilot::storage::config::AppConfig::load() {
                    Ok(cfg) => {
                        let state = if cfg.telemetry_enabled { "ON" } else { "OFF" };
                        let ep = hyprpilot::telemetry::resolve_endpoint(&cfg.telemetry_endpoint)
                            .unwrap_or_else(|| "(none configured)".into());
                        self.local_notice = Some(format!(
                            "Telemetry: {state} | Endpoint: {ep}  (:telemetry on|off|flush|reset|url <U>)"
                        ));
                    }
                    Err(e) => self.local_notice = Some(format!("Failed to read config: {e}")),
                },
            },
            "sync" => {
                let sub = arg.to_ascii_lowercase();
                let p1 = parts.next().unwrap_or("").trim().to_string();
                let p2 = parts.next().unwrap_or("").trim().to_string();
                let p3 = parts.next().unwrap_or("").trim().to_string();
                match sub.as_str() {
                    "register" | "login" => {
                        if p1.is_empty() || p2.is_empty() {
                            self.local_notice = Some(format!(
                                "Usage: :sync {sub} <username> <password> [passphrase]"
                            ));
                        } else {
                            let is_reg = sub == "register";
                            match hyprpilot::storage::config::AppConfig::load().and_then(
                                |mut cfg| {
                                    if is_reg {
                                        hyprpilot::sync::register_account_blocking(
                                            &mut cfg, &p1, &p2, &p3,
                                        )?;
                                    } else {
                                        hyprpilot::sync::login_account_blocking(
                                            &mut cfg, &p1, &p2, &p3,
                                        )?;
                                    }
                                    let db = hyprpilot::storage::db::HistoryDb::open_default()?;
                                    let rep = hyprpilot::sync::sync_now_blocking(&db, &mut cfg)?;
                                    Ok((cfg.sync_username, rep))
                                },
                            ) {
                                Ok((user, rep)) => {
                                    self.send_cmd(DaemonCmd::ReloadConfig);
                                    self.send_cmd(DaemonCmd::GetState);
                                    self.local_notice = Some(format!(
                                        "Cloud E2EE signed in as @{user} ({} pushed, {} pulled)",
                                        rep.pushed, rep.pulled
                                    ));
                                }
                                Err(e) => {
                                    self.local_notice = Some(format!("Sync auth failed: {e}"))
                                }
                            }
                        }
                    }
                    "now" | "pull" | "push" => {
                        self.send_cmd(DaemonCmd::SyncNow);
                        self.local_notice = Some("Running encrypted Cloud E2EE sync...".into());
                    }
                    "logout" | "signout" => {
                        match hyprpilot::storage::config::AppConfig::load()
                            .and_then(|mut cfg| hyprpilot::sync::logout_account_blocking(&mut cfg))
                        {
                            Ok(()) => {
                                self.send_cmd(DaemonCmd::ReloadConfig);
                                self.local_notice = Some("Signed out of Cloud E2EE sync.".into());
                            }
                            Err(e) => self.local_notice = Some(format!("Logout failed: {e}")),
                        }
                    }
                    _ => match hyprpilot::storage::config::AppConfig::load() {
                        Ok(cfg) if cfg.sync_enabled && !cfg.sync_username.is_empty() => {
                            self.local_notice = Some(format!(
                                "E2EE Sync ON: @{} (cursor {}) | :sync now|logout",
                                cfg.sync_username, cfg.sync_cursor
                            ));
                        }
                        _ => {
                            self.local_notice = Some(
                                "E2EE Sync OFF | :sync register|login <user> <pass> [phrase]"
                                    .into(),
                            );
                        }
                    },
                }
            }
            "quick" | "linux" => {
                self.local_notice =
                    Some("Quick Mode is now automatic via Smart OS Context.".into());
            }
            "retry" | "regen" | "regenerate" => {
                self.regenerate_last();
            }
            "keys" | "apikey" | "apikeys" | "key" => {
                self.open_api_keys_modal();
            }
            "guide" | "onboarding" => {
                let cfg_path = hyprpilot::storage::config::config_path();
                let md = format!(
                    "# HyprPilot Onboarding & API Key Guide\n\n\
                     ## 1. Where to Get API Keys (Free & Paid)\n\
                     - **Google Gemini (Free Tier)**: https://aistudio.google.com/apikey\n\
                     - **Groq (Fast + Free Tier)**: https://console.groq.com/keys\n\
                     - **OpenRouter (:free Models)**: https://openrouter.ai/keys\n\
                     - **Ollama (100% Local, No Key)**: https://ollama.com (`ollama serve`)\n\
                     - **OpenAI**: https://platform.openai.com/api-keys\n\
                     - **Anthropic Claude**: https://console.anthropic.com\n\
                     - **DeepSeek**: https://platform.deepseek.com\n\n\
                     ## 2. Add Your API Key (TUI / Shared Config)\n\
                     Press **`Ctrl+K`** (or run **`:keys`** in Normal mode) inside HyprPilot TUI to add or edit any provider's API key interactively!\n\n\
                     Both GUI and TUI share one config file:\n\
                     `{}`\n\n\
                     Open it in your editor and paste your key under the matching `[[providers]]` block:\n\n\
                     ```toml\n\
                     active_provider_id = \"gemini\"\n\n\
                     [[providers]]\n\
                     id = \"gemini\"\n\
                     name = \"Google Gemini\"\n\
                     kind = \"gemini\"\n\
                     token = \"YOUR_API_KEY_HERE\"\n\
                     ```\n\n\
                     `hyprpilotd` reloads `config.toml` automatically on your next prompt.\n\
                     Or configure it visually in the GUI via **Settings (Ctrl+,) -> Native AI & Tokens -> Test**.\n\n\
                     ## 3. Useful TUI Shortcuts & Commands\n\
                     - `Ctrl+P` — Switch AI provider\n\
                     - `Ctrl+M` — Switch model\n\
                     - `Ctrl+G` — Search chat history\n\
                     - `Ctrl+E` — Toggle artifact preview pane\n\
                     - `:holo` / `Ctrl+T` — Open interactive Tactical Holotable\n\
                     - `:trace` — Expand or compact tool calls and decision cues\n\
                     - `:update` — Check for & install HyprPilot updates\n\
                     - `:bug <title>` / `:bugs track <N>` — Report & track GitHub bugs\n\
                     - `:help` — Full 5-tab interactive Help & Configurator",
                    cfg_path.display()
                );
                let width = self.last_full_area.width.saturating_sub(14).max(40) as usize;
                let lines = hyprpilot::markdown::render_markdown_lines(&md, None, width);
                self.modal = Modal::MarkdownViewer {
                    title: " Onboarding & API Key Guide ".into(),
                    lines,
                    scroll: 0,
                };
            }
            "bug" | "report" | "report-bug" => {
                let title = raw
                    .trim_start()
                    .strip_prefix(cmd)
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if title.is_empty() {
                    self.local_notice = Some("Usage: :bug <short description of the bug>".into());
                } else {
                    let status_snap = self.snap.status.clone();
                    self.local_notice = Some("Submitting bug report in background...".into());
                    let (tx, rx) = std::sync::mpsc::channel();
                    self.bug_action_rx = Some(rx);
                    std::thread::spawn(move || {
                        let diag = hyprpilot::bug_report::DiagnosticsSnapshot::capture(
                            "tui",
                            &status_snap,
                        );
                        let msg = match hyprpilot::bug_report::submit_bug_report_blocking(
                            &title, &title, "", &diag,
                        ) {
                            Ok(hyprpilot::bug_report::BugSubmitOutcome::CreatedOnGitHub {
                                issue_number,
                                ..
                            }) => format!(
                                "✓ Filed GitHub Issue #{issue_number} — you'll be notified when fixed!"
                            ),
                            Ok(
                                hyprpilot::bug_report::BugSubmitOutcome::OpenedPrefilledBrowser {
                                    ..
                                },
                            ) => "Opened pre-filled GitHub bug form in your browser".to_string(),
                            Err(e) => format!("Bug report failed: {e}"),
                        };
                        let _ = tx.send(msg);
                    });
                }
            }
            "bugs" => {
                if arg.eq_ignore_ascii_case("track") {
                    let num_str = parts.next().unwrap_or("").trim().trim_start_matches('#');
                    match num_str.parse::<u64>() {
                        Ok(num) => {
                            self.local_notice =
                                Some(format!("Fetching GitHub Issue #{num} in background..."));
                            let (tx, rx) = std::sync::mpsc::channel();
                            self.bug_action_rx = Some(rx);
                            std::thread::spawn(move || {
                                let msg =
                                    match hyprpilot::bug_report::track_existing_issue_blocking(num)
                                    {
                                        Ok(bug) => format!(
                                            "✓ Tracking #{} '{}' [{}]",
                                            bug.issue_number,
                                            bug.title,
                                            bug.last_status.label()
                                        ),
                                        Err(e) => format!("Track failed: {e}"),
                                    };
                                let _ = tx.send(msg);
                            });
                        }
                        Err(_) => {
                            self.local_notice = Some("Usage: :bugs track <issue_number>".into());
                        }
                    }
                } else {
                    let tracked = hyprpilot::bug_report::load_tracked_bugs();
                    if tracked.is_empty() {
                        self.local_notice = Some(
                            "No bugs tracked yet (use :bug <title> or :bugs track <N>)".into(),
                        );
                    } else {
                        let summary: Vec<String> = tracked
                            .iter()
                            .rev()
                            .take(3)
                            .map(|b| format!("#{} [{}]", b.issue_number, b.last_status.label()))
                            .collect();
                        self.local_notice = Some(format!("Reported bugs: {}", summary.join(", ")));
                    }
                }
            }
            "update" | "check-update" | "upgrade" => {
                if let Some((version, progress)) = self.active_update_install.clone() {
                    self.modal = Modal::Update {
                        state: UpdateModalState::Installing { version, progress },
                        scroll: 0,
                    };
                } else if let Some(bin_path) = self.installed_update_bin.clone() {
                    self.modal = Modal::Update {
                        state: UpdateModalState::Installed {
                            version: hyprpilot::APP_VERSION.to_string(),
                            install_dir: bin_path
                                .parent()
                                .map(|p| p.display().to_string())
                                .unwrap_or_default(),
                            bin_path,
                        },
                        scroll: 0,
                    };
                } else if let Some(info) = self.available_update.clone() {
                    self.modal = Modal::Update {
                        state: UpdateModalState::Available(info),
                        scroll: 0,
                    };
                } else {
                    self.start_update_check(true);
                }
            }
            "pin" => {
                if let Some(cid) = self.snap.active_conversation_id {
                    let currently_pinned = self
                        .snap
                        .history
                        .iter()
                        .find(|c| c.id == cid)
                        .is_some_and(|c| c.pinned);
                    self.send_cmd(DaemonCmd::SetConversationPinned {
                        conversation_id: cid,
                        pinned: !currently_pinned,
                    });
                } else {
                    self.local_notice = Some("Open a saved chat first to pin it".into());
                }
            }
            "stop" => {
                if let Some(cid) = self.snap.active_conversation_id {
                    self.send_cmd(DaemonCmd::StopStream {
                        conversation_id: cid,
                    });
                }
            }
            "new" | "clear" => {
                self.scroll_offset = 0;
                self.auto_scroll = true;
                self.preview_open = false;
                self.send_cmd(DaemonCmd::SelectConversation {
                    conversation_id: None,
                });
            }
            "p" | "preview" => self.toggle_artifact_preview(),
            "close" | "pc" => {
                self.preview_open = false;
                self.focus = FocusPane::Chat;
            }
            "side" => {
                if arg.eq_ignore_ascii_case("left") || arg.eq_ignore_ascii_case("right") {
                    self.send_cmd(DaemonCmd::SetPreviewSide {
                        side: arg.to_ascii_lowercase(),
                    });
                } else {
                    self.local_notice = Some("Usage: :side left | :side right".into());
                }
            }
            "layout" if matches!(arg, "save" | "load" | "delete" | "rm" | "list" | "ls") => {
                let name = parts.next().unwrap_or("").to_string();
                match (arg, name.is_empty()) {
                    ("list" | "ls", _) => {
                        self.local_notice = Some(if self.snap.layout_names.is_empty() {
                            "No saved layouts — :layout save <name>".to_string()
                        } else {
                            format!("Layouts: {}", self.snap.layout_names.join(", "))
                        });
                    }
                    (_, true) => {
                        self.local_notice =
                            Some("Usage: :layout save|load|delete <name>  ·  :layout list".into());
                    }
                    ("save", false) => self.send_cmd(DaemonCmd::SaveLayout { name }),
                    ("load", false) => self.send_cmd(DaemonCmd::LoadLayout { name }),
                    _ => self.send_cmd(DaemonCmd::DeleteLayout { name }),
                }
            }
            "branch" | "edit" => self.start_branch_edit(arg),
            "layout" => {
                let nums: Vec<u16> = raw
                    .split_whitespace()
                    .skip(1)
                    .filter_map(|s| s.parse::<u16>().ok())
                    .collect();
                if nums.len() == 3
                    && nums.iter().sum::<u16>() == 100
                    && nums.iter().all(|&n| n >= 10)
                {
                    self.send_cmd(DaemonCmd::SetPaneRatios {
                        ratios: [nums[0], nums[1], nums[2]],
                    });
                } else {
                    self.local_notice = Some(
                        "Usage: :layout <left> <center> <right> (sum=100, e.g. :layout 20 60 20)"
                            .into(),
                    );
                }
            }
            "panes" => {
                self.force_panes = Some(!self.force_panes.unwrap_or(false));
                self.chat_zoomed = false;
            }
            "holo" | "graph" | "holotable" => {
                self.open_holo_modal();
            }
            "trace" => {
                self.compact_tool_outputs = !self.compact_tool_outputs;
                self.local_notice = Some(if self.compact_tool_outputs {
                    "Tool outputs compacted; use :trace to inspect".into()
                } else {
                    "Tool outputs expanded; use :trace to compact".into()
                });
            }
            "z" | "zoom" => {
                self.chat_zoomed = !self.chat_zoomed;
            }
            "zen" => {
                self.send_cmd(DaemonCmd::ToggleZenMode);
            }
            "specs" | "info" => {
                self.modal = Modal::ModelSpecs { scroll: 0 };
            }
            "m" | "model" => self.open_model_modal(),
            "prov" | "provider" => self.open_provider_modal(),
            "hist" | "history" => self.open_history_modal(),
            "y" | "yank" | "copy" => self.open_copy_modal(),
            "r" | "refresh" => self.send_cmd(DaemonCmd::FetchModels),
            "o" | "open" => self.open_markdown_picker(),
            "c" | "config" | "cfg" => {
                self.modal = Modal::Help {
                    tab: 4,
                    selected: 0,
                    scroll: 0,
                    awaiting_key: false,
                }
            }
            "edit-config" | "tui.toml" => {
                let p = tui_config_path().to_string_lossy().into_owned();
                self.open_markdown_viewer(&p);
            }
            "h" | "help" => {
                self.modal = Modal::Help {
                    tab: 0,
                    selected: 0,
                    scroll: 0,
                    awaiting_key: false,
                }
            }
            _ => {
                self.local_notice = Some(format!("Unknown command: :{cmd} (try :help)"));
            }
        }
    }

    fn refresh_configured_providers(&mut self) {
        if let Ok(cfg) = hyprpilot::storage::config::AppConfig::load() {
            self.configured_providers = Some(
                cfg.providers
                    .into_iter()
                    .filter(|p| p.is_configured())
                    .map(|p| p.id)
                    .collect(),
            );
        }
    }

    fn is_provider_configured(&self, id: &str) -> bool {
        match &self.configured_providers {
            Some(set) => set.contains(id),
            None => true,
        }
    }

    fn open_api_keys_modal(&mut self) {
        self.modal_filter.clear();
        self.modal_filter_active = false;
        let entries: Vec<(String, String, bool, String)> =
            hyprpilot::storage::config::AppConfig::load()
                .map(|cfg| {
                    cfg.providers
                        .into_iter()
                        .map(|p| {
                            let req = p.auth_mode.requires_token();
                            let masked = p.masked_token();
                            (p.id, p.name, req, masked)
                        })
                        .collect()
                })
                .unwrap_or_default();
        let idx = entries
            .iter()
            .position(|(id, _, _, _)| id == &self.snap.provider_id)
            .unwrap_or(0);
        let mut list_state = ListState::default();
        if !entries.is_empty() {
            list_state.select(Some(idx));
        }
        self.modal = Modal::ApiKeys {
            list_state,
            entries,
            editing: false,
            input: String::new(),
            reveal: false,
            status: None,
        };
    }

    fn open_provider_modal(&mut self) {
        self.modal_filter.clear();
        self.modal_filter_active = false;
        self.refresh_configured_providers();
        let idx = self
            .snap
            .providers
            .iter()
            .position(|(id, _, _)| id == &self.snap.provider_id)
            .unwrap_or(0);
        let mut st = ListState::default();
        if !self.snap.providers.is_empty() {
            st.select(Some(idx));
        }
        self.modal = Modal::Provider(st);
    }

    fn open_model_modal(&mut self) {
        self.modal_filter.clear();
        self.modal_filter_active = false;
        let idx = self
            .snap
            .models
            .iter()
            .position(|m| m == &self.snap.model)
            .unwrap_or(0);
        let mut st = ListState::default();
        if !self.snap.models.is_empty() {
            st.select(Some(idx));
        }
        self.modal = Modal::Model(st);
    }

    fn open_history_modal(&mut self) {
        self.modal_filter.clear();
        self.modal_filter_active = false;
        self.history_search_results = None;
        self.history_search_has_more = self.snap.history.len() >= 100;
        self.send_cmd(DaemonCmd::GetState);
        let mut st = ListState::default();
        if !self.snap.history.is_empty() {
            st.select(Some(0));
        }
        self.modal = Modal::History(st);
    }

    fn open_markdown_picker(&mut self) {
        let mut files = discover_previewable_files();
        files.sort();
        let mut list_state = ListState::default();
        if !files.is_empty() {
            list_state.select(Some(0));
        }
        self.modal = Modal::MarkdownPicker {
            files,
            list_state,
            path_input: String::new(),
        };
    }

    fn open_markdown_viewer(&mut self, path_str: &str) {
        let expanded = expand_user_path(path_str);
        let width = crossterm::terminal::size()
            .map(|(w, _)| w.saturating_sub(8) as usize)
            .unwrap_or(90);
        match load_preview_lines_for_tui(&expanded, width) {
            Ok(lines) => {
                self.modal = Modal::MarkdownViewer {
                    title: format!(" {} (Up/Down/PgUp/PgDn, Esc: Back) ", expanded.display()),
                    lines,
                    scroll: 0,
                };
            }
            Err(e) => {
                self.modal = Modal::None;
                self.local_notice =
                    Some(format!("Preview failed for {}: {e:#}", expanded.display()));
            }
        }
    }

    fn open_preview_full_modal(&mut self) {
        let Some(art) = self.preview_artifacts.get(self.preview_idx).cloned() else {
            return;
        };
        let width = crossterm::terminal::size()
            .map(|(w, _)| ((w as usize) * 90 / 100).saturating_sub(6))
            .unwrap_or(90)
            .max(30);
        let lines = match art.kind.as_str() {
            "markdown" => render_markdown_lines(&art.content, None, width),
            "html" => {
                let md = html_to_readable_markdown(&art.content);
                render_markdown_lines(&md, None, width)
            }
            _ => {
                let fenced = format!("```{}\n{}\n```", art.kind, art.content);
                render_markdown_lines(&fenced, None, width)
            }
        };
        self.modal = Modal::PreviewFull {
            title: art.title,
            content: art.content,
            lines,
            scroll: 0,
        };
    }

    fn open_holo_modal(&mut self) {
        let (nodes, model) = if self.snap.streaming && !self.snap.tool_trace.is_empty() {
            (self.snap.tool_trace.clone(), self.snap.model.clone())
        } else {
            let mut found = None;
            for msg in self.snap.messages.iter().rev() {
                let parsed = hyprpilot::agent::parse_tool_trace_blocks(&msg.content);
                if !parsed.is_empty() {
                    found = Some((
                        parsed,
                        msg.model
                            .clone()
                            .unwrap_or_else(|| self.snap.model.clone()),
                    ));
                    break;
                }
            }
            match found {
                Some(pair) => pair,
                None => {
                    self.local_notice = Some(
                        "No tool executions in this chat yet — run an Agent or Web Search prompt first"
                            .into(),
                    );
                    return;
                }
            }
        };
        let initial_selected = nodes.len();
        self.modal = Modal::HoloGraph {
            selected: initial_selected,
            domain_filter: 0,
            output_scroll: 0,
            snapshot_nodes: nodes,
            model,
        };
    }

    fn handle_modal_key(&mut self, code: KeyCode) {
        if matches!(self.modal, Modal::HoloGraph { .. }) {
            const FILTERS: [Option<&str>; 6] = [
                None,
                Some("sys"),
                Some("ssh"),
                Some("web"),
                Some("fs"),
                Some("diff"),
            ];
            let live_active = self.snap.streaming && !self.snap.tool_trace.is_empty();
            let (cur_selected, cur_filter, total_filtered, cmd_to_copy, out_to_copy) = {
                let Modal::HoloGraph {
                    selected,
                    domain_filter,
                    snapshot_nodes,
                    ..
                } = &self.modal
                else {
                    unreachable!();
                };
                let source = if live_active {
                    &self.snap.tool_trace
                } else {
                    snapshot_nodes
                };
                let filt = FILTERS[*domain_filter % FILTERS.len()];
                let visible: Vec<&hyprpilot::agent::ToolTraceNode> = source
                    .iter()
                    .filter(|n| {
                        filt.is_none_or(|f| {
                            hyprpilot::agent::effective_domain(n).eq_ignore_ascii_case(f)
                        })
                    })
                    .collect();
                let sel_node = selected
                    .checked_sub(1)
                    .and_then(|idx| visible.get(idx).copied());
                let cmd = sel_node.map(|n| n.summary.clone());
                let out = sel_node.map(|n| {
                    if n.output_preview.trim().is_empty() {
                        n.summary.clone()
                    } else {
                        n.output_preview.clone()
                    }
                });
                (*selected, *domain_filter, visible.len(), cmd, out)
            };

            let mut copy_action: Option<(String, &'static str)> = None;
            if let Modal::HoloGraph {
                selected,
                domain_filter,
                output_scroll,
                ..
            } = &mut self.modal
            {
                let max_idx = total_filtered;
                match code {
                    KeyCode::Esc | KeyCode::Char('q') => {
                        self.modal = Modal::None;
                        return;
                    }
                    KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('k') => {
                        *selected = if cur_selected == 0 {
                            max_idx
                        } else {
                            cur_selected - 1
                        };
                        *output_scroll = 0;
                    }
                    KeyCode::Right | KeyCode::Char('l') | KeyCode::Char('j') | KeyCode::Tab => {
                        *selected = if cur_selected >= max_idx {
                            0
                        } else {
                            cur_selected + 1
                        };
                        *output_scroll = 0;
                    }
                    KeyCode::Home | KeyCode::Char('0') => {
                        *selected = 0;
                        *output_scroll = 0;
                    }
                    KeyCode::End => {
                        *selected = max_idx;
                        *output_scroll = 0;
                    }
                    KeyCode::Up | KeyCode::Char('K') => {
                        *output_scroll = output_scroll.saturating_sub(2);
                    }
                    KeyCode::Down | KeyCode::Char('J') => {
                        *output_scroll = (*output_scroll + 2).min(self.modal_max_scroll);
                    }
                    KeyCode::PageUp => {
                        *output_scroll = output_scroll.saturating_sub(10);
                    }
                    KeyCode::PageDown => {
                        *output_scroll = (*output_scroll + 10).min(self.modal_max_scroll);
                    }
                    KeyCode::Char('f') => {
                        *domain_filter = (cur_filter + 1) % FILTERS.len();
                        *selected = (*selected).min(max_idx);
                        *output_scroll = 0;
                    }
                    KeyCode::Char('c') => {
                        if let Some(cmd) = cmd_to_copy {
                            copy_action = Some((cmd, "Copied command to clipboard"));
                        }
                    }
                    KeyCode::Char('y') => {
                        if let Some(out) = out_to_copy {
                            copy_action = Some((out, "Copied telemetry output to clipboard"));
                        }
                    }
                    _ => {}
                }
            }
            if let Some((txt, msg)) = copy_action {
                self.copy_text_to_clipboard(&txt, msg);
            }
            return;
        }

        if let Modal::ModelSpecs { scroll } = &mut self.modal {
            let max_s = self.modal_max_scroll;
            match code {
                KeyCode::Esc | KeyCode::Char('q') => self.modal = Modal::None,
                KeyCode::Char('m') => {
                    self.modal = Modal::None;
                    self.open_model_modal();
                }
                KeyCode::Char('p') => {
                    self.modal = Modal::None;
                    self.open_provider_modal();
                }
                KeyCode::Char('r') => self.send_cmd(DaemonCmd::FetchModels),
                KeyCode::Up | KeyCode::Char('k') => *scroll = scroll.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => *scroll = (*scroll + 1).min(max_s.max(1)),
                _ => {}
            }
            return;
        }

        if let Modal::PreviewFull {
            content, scroll, ..
        } = &mut self.modal
        {
            let max_s = self.modal_max_scroll;
            match code {
                KeyCode::Esc | KeyCode::Char('q') => self.modal = Modal::None,
                KeyCode::Char('y') => {
                    let txt = content.clone();
                    self.copy_text_to_clipboard(&txt, "Copied full preview to clipboard");
                }
                KeyCode::Up | KeyCode::Char('k') => *scroll = scroll.saturating_sub(2),
                KeyCode::Down | KeyCode::Char('j') => *scroll = (*scroll + 2).min(max_s),
                KeyCode::PageUp => *scroll = scroll.saturating_sub(15),
                KeyCode::PageDown => *scroll = (*scroll + 15).min(max_s),
                KeyCode::Home | KeyCode::Char('g') => *scroll = 0,
                KeyCode::End | KeyCode::Char('G') => *scroll = max_s,
                _ => {}
            }
            return;
        }

        if let Modal::MarkdownViewer { scroll, .. } = &mut self.modal {
            let max_s = self.modal_max_scroll;
            match code {
                KeyCode::Esc | KeyCode::Char('q') => self.modal = Modal::None,
                KeyCode::Up | KeyCode::Char('k') => *scroll = scroll.saturating_sub(2),
                KeyCode::Down | KeyCode::Char('j') => *scroll = (*scroll + 2).min(max_s),
                KeyCode::PageUp => *scroll = scroll.saturating_sub(15),
                KeyCode::PageDown => *scroll = (*scroll + 15).min(max_s),
                KeyCode::Home | KeyCode::Char('g') => *scroll = 0,
                KeyCode::End | KeyCode::Char('G') => *scroll = max_s,
                _ => {}
            }
            return;
        }

        if let Modal::MarkdownPicker {
            files,
            list_state,
            path_input,
        } = &mut self.modal
        {
            match code {
                KeyCode::Esc => {
                    self.modal = Modal::None;
                    return;
                }
                KeyCode::Up if path_input.is_empty() => {
                    if !files.is_empty() {
                        let next = list_state
                            .selected()
                            .map(|i| i.saturating_sub(1))
                            .unwrap_or(0);
                        list_state.select(Some(next));
                    }
                    return;
                }
                KeyCode::Down if path_input.is_empty() => {
                    if !files.is_empty() {
                        let next = list_state
                            .selected()
                            .map(|i| (i + 1).min(files.len() - 1))
                            .unwrap_or(0);
                        list_state.select(Some(next));
                    }
                    return;
                }
                KeyCode::Backspace => {
                    path_input.pop();
                    return;
                }
                KeyCode::Enter => {
                    let chosen = if !path_input.trim().is_empty() {
                        path_input.trim().to_string()
                    } else if let Some(idx) = list_state.selected() {
                        files.get(idx).cloned().unwrap_or_default()
                    } else {
                        String::new()
                    };
                    if !chosen.is_empty() {
                        self.open_markdown_viewer(&chosen);
                    }
                    return;
                }
                KeyCode::Char(c) => {
                    path_input.push(c);
                    return;
                }
                _ => return,
            }
        }

        if matches!(self.modal, Modal::AgentPrompt { .. }) {
            let mut reply: Option<(u64, bool, Option<String>)> = None;
            if let Modal::AgentPrompt { req, input, reveal } = &mut self.modal {
                let is_ssh = req.kind == hyprpilot::agent::AgentPromptKind::SshPassword;
                if is_ssh {
                    match code {
                        KeyCode::Esc => reply = Some((req.request_id, false, None)),
                        KeyCode::Tab => *reveal = !*reveal,
                        KeyCode::Backspace => {
                            input.pop();
                        }
                        KeyCode::Enter => {
                            let secret = std::mem::take(input);
                            reply = Some((req.request_id, true, Some(secret)));
                        }
                        KeyCode::Char(c) => input.push(c),
                        _ => {}
                    }
                } else {
                    match code {
                        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                            reply = Some((req.request_id, true, None));
                        }
                        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                            reply = Some((req.request_id, false, None));
                        }
                        _ => {}
                    }
                }
            }
            if let Some((request_id, approved, secret)) = reply {
                self.modal = Modal::None;
                self.send_cmd(DaemonCmd::RespondAgentPrompt {
                    request_id,
                    approved,
                    secret,
                });
            }
            return;
        }

        if matches!(self.modal, Modal::ApiKeys { .. }) {
            let mut save_pair: Option<(String, String)> = None;
            let mut test_id: Option<String> = None;
            let mut close = false;
            if let Modal::ApiKeys {
                list_state,
                entries,
                editing,
                input,
                reveal,
                status,
            } = &mut self.modal
            {
                if *editing {
                    match code {
                        KeyCode::Esc => {
                            *editing = false;
                            input.clear();
                            *status = Some("Cancelled".to_string());
                        }
                        KeyCode::Tab => {
                            *reveal = !*reveal;
                        }
                        KeyCode::Backspace => {
                            input.pop();
                        }
                        KeyCode::Enter => {
                            if let Some(idx) = list_state.selected() {
                                if let Some((id, _, _, _)) = entries.get(idx) {
                                    save_pair = Some((id.clone(), input.trim().to_string()));
                                }
                            }
                            *editing = false;
                            input.clear();
                        }
                        KeyCode::Char(c) => {
                            input.push(c);
                        }
                        _ => {}
                    }
                } else {
                    match code {
                        KeyCode::Esc | KeyCode::Char('q') => close = true,
                        KeyCode::Up | KeyCode::Char('k') => {
                            if !entries.is_empty() {
                                let next = list_state
                                    .selected()
                                    .map(|i| i.saturating_sub(1))
                                    .unwrap_or(0);
                                list_state.select(Some(next));
                            }
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            if !entries.is_empty() {
                                let next = list_state
                                    .selected()
                                    .map(|i| (i + 1).min(entries.len() - 1))
                                    .unwrap_or(0);
                                list_state.select(Some(next));
                            }
                        }
                        KeyCode::Enter | KeyCode::Char('e') => {
                            if let Some(idx) = list_state.selected() {
                                if let Some((_, name, req, _)) = entries.get(idx) {
                                    if !*req {
                                        *status = Some(format!(
                                            "{name} runs locally and does not require an API key."
                                        ));
                                    } else {
                                        *editing = true;
                                        input.clear();
                                        *status = Some(format!(
                                            "Paste/type API key for {name}, then press Enter (Tab to reveal)."
                                        ));
                                    }
                                }
                            }
                        }
                        KeyCode::Char('t') => {
                            if let Some(idx) = list_state.selected() {
                                if let Some((id, name, _, _)) = entries.get(idx) {
                                    test_id = Some(id.clone());
                                    *status = Some(format!("Testing {name}..."));
                                }
                            }
                        }
                        KeyCode::Char('d') | KeyCode::Delete => {
                            if let Some(idx) = list_state.selected() {
                                if let Some((id, _, req, _)) = entries.get(idx) {
                                    if *req {
                                        save_pair = Some((id.clone(), String::new()));
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            if close {
                self.modal = Modal::None;
                return;
            }
            if let Some(tid) = test_id {
                let (tx, rx) = std::sync::mpsc::channel();
                self.key_test_rx = Some(rx);
                std::thread::spawn(move || {
                    let msg = match hyprpilot::storage::config::AppConfig::load() {
                        Ok(cfg) => match cfg.providers.into_iter().find(|p| p.id == tid) {
                            Some(profile) => {
                                let started = std::time::Instant::now();
                                let res = tokio::runtime::Builder::new_current_thread()
                                    .enable_all()
                                    .build()
                                    .map_err(anyhow::Error::from)
                                    .and_then(|rt| {
                                        rt.block_on(async {
                                            let client = reqwest::Client::builder()
                                                .connect_timeout(std::time::Duration::from_secs(10))
                                                .timeout(std::time::Duration::from_secs(20))
                                                .build()?;
                                            hyprpilot::ai::models::fetch_available_models(
                                                &client, &profile,
                                            )
                                            .await
                                        })
                                    });
                                let ms = started.elapsed().as_millis();
                                match res {
                                    Ok(fetched) => format!(
                                        "✓ Connected to {} ({} models, {ms} ms)",
                                        profile.name,
                                        fetched.models.len()
                                    ),
                                    Err(e) => {
                                        format!("✗ Connection failed ({ms} ms): {e:#}")
                                    }
                                }
                            }
                            None => format!("Provider '{tid}' not found"),
                        },
                        Err(e) => format!("Failed to read config: {e}"),
                    };
                    let _ = tx.send(msg);
                });
                return;
            }
            if let Some((pid, new_token)) = save_pair {
                let outcome = hyprpilot::storage::config::AppConfig::load().and_then(|mut cfg| {
                    let active_unconfigured =
                        !cfg.active_provider().is_some_and(|p| p.is_configured());
                    if let Some(p) = cfg.providers.iter_mut().find(|p| p.id == pid) {
                        p.token = new_token.clone();
                        let masked = p.masked_token();
                        let pname = p.name.clone();
                        let mut switched = false;
                        if !new_token.is_empty()
                            && active_unconfigured
                            && cfg.active_provider_id != pid
                        {
                            cfg.active_provider_id = pid.clone();
                            switched = true;
                        }
                        cfg.save()?;
                        Ok((pname, masked, switched))
                    } else {
                        anyhow::bail!("provider '{pid}' not found")
                    }
                });
                match outcome {
                    Ok((pname, masked, switched)) => {
                        self.refresh_configured_providers();
                        // ReloadConfig refreshes hyprpilotd's in-memory AppConfig and broadcasts
                        // GlobalSnapshot to all connected GUI & TUI clients so keys never get clobbered.
                        self.send_cmd(DaemonCmd::ReloadConfig);
                        if !new_token.is_empty() && (switched || pid == self.snap.provider_id) {
                            self.send_cmd(DaemonCmd::FetchModels);
                        }
                        if let Modal::ApiKeys {
                            entries, status, ..
                        } = &mut self.modal
                        {
                            if let Some(entry) = entries.iter_mut().find(|e| e.0 == pid) {
                                entry.3 = masked;
                            }
                            *status = Some(if new_token.is_empty() {
                                format!("Cleared API key for {pname}.")
                            } else if switched {
                                format!("Saved API key & activated {pname}!")
                            } else {
                                format!("Saved API key for {pname} to config.toml!")
                            });
                        }
                    }
                    Err(e) => {
                        if let Modal::ApiKeys { status, .. } = &mut self.modal {
                            *status = Some(format!("Failed to save key: {e}"));
                        }
                    }
                }
            }
            return;
        }

        if let Modal::Update { state, scroll } = &mut self.modal {
            match code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.modal = Modal::None;
                }
                KeyCode::Enter | KeyCode::Char('y') => {
                    if let UpdateModalState::Available(info) = state {
                        let info = info.clone();
                        self.start_update_install(info);
                    } else if let UpdateModalState::Installed { bin_path, .. } = state {
                        self.restart_after_update = Some(bin_path.clone());
                        self.should_quit = true;
                    }
                }
                KeyCode::Char('r') => {
                    if let UpdateModalState::Installed { bin_path, .. } = state {
                        self.restart_after_update = Some(bin_path.clone());
                        self.should_quit = true;
                    }
                }
                KeyCode::Char('c') => {
                    self.start_update_check(true);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    *scroll = scroll.saturating_add(1).min(self.modal_max_scroll);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    *scroll = scroll.saturating_sub(1);
                }
                KeyCode::PageDown => {
                    *scroll = scroll.saturating_add(8).min(self.modal_max_scroll);
                }
                KeyCode::PageUp => {
                    *scroll = scroll.saturating_sub(8);
                }
                KeyCode::Home | KeyCode::Char('g') => {
                    *scroll = 0;
                }
                KeyCode::End | KeyCode::Char('G') => {
                    *scroll = self.modal_max_scroll;
                }
                _ => {}
            }
            return;
        }

        if let Modal::EditPicker {
            prompts,
            list_state,
        } = &mut self.modal
        {
            match code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.modal = Modal::None;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    if !prompts.is_empty() {
                        let next = list_state
                            .selected()
                            .map(|i| i.saturating_sub(1))
                            .unwrap_or(0);
                        list_state.select(Some(next));
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if !prompts.is_empty() {
                        let next = list_state
                            .selected()
                            .map(|i| (i + 1).min(prompts.len() - 1))
                            .unwrap_or(0);
                        list_state.select(Some(next));
                    }
                }
                KeyCode::Char(d @ '1'..='9') => {
                    let idx = (d as u8 - b'1') as usize;
                    if let Some((num, _)) = prompts.get(idx) {
                        let num = *num;
                        self.modal = Modal::None;
                        self.start_branch_edit(&num.to_string());
                    }
                }
                KeyCode::Enter => {
                    if let Some(idx) = list_state.selected() {
                        if let Some((num, _)) = prompts.get(idx) {
                            let num = *num;
                            self.modal = Modal::None;
                            self.start_branch_edit(&num.to_string());
                        }
                    }
                }
                _ => {}
            }
            return;
        }

        if let Modal::CopyPicker {
            sections,
            list_state,
            raw_reply,
        } = &mut self.modal
        {
            match code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.modal = Modal::None;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    if !sections.is_empty() {
                        let next = list_state
                            .selected()
                            .map(|i| i.saturating_sub(1))
                            .unwrap_or(0);
                        list_state.select(Some(next));
                        self.modal_copy_preview_scroll = 0;
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if !sections.is_empty() {
                        let next = list_state
                            .selected()
                            .map(|i| (i + 1).min(sections.len() - 1))
                            .unwrap_or(0);
                        list_state.select(Some(next));
                        self.modal_copy_preview_scroll = 0;
                    }
                }
                KeyCode::PageDown | KeyCode::Char(']') => {
                    self.modal_copy_preview_scroll =
                        (self.modal_copy_preview_scroll + 4).min(self.modal_max_scroll);
                }
                KeyCode::PageUp | KeyCode::Char('[') => {
                    self.modal_copy_preview_scroll =
                        self.modal_copy_preview_scroll.saturating_sub(4);
                }
                KeyCode::Char('a') => {
                    let text = raw_reply.trim().to_string();
                    self.modal = Modal::None;
                    self.copy_text_to_clipboard(&text, "Copied full reply (clean) to clipboard");
                }
                KeyCode::Char('v') => {
                    let clean_lines: Vec<String> =
                        raw_reply.lines().map(|l| l.to_string()).collect();
                    if !clean_lines.is_empty() {
                        self.modal = Modal::CopyLines {
                            lines: clean_lines,
                            cursor: 0,
                            anchor: None,
                            scroll: 0,
                        };
                    }
                }
                KeyCode::Char(d @ '1'..='9') => {
                    let idx = (d as u8 - b'1') as usize;
                    if let Some(sec) = sections.get(idx).cloned() {
                        self.modal = Modal::None;
                        self.copy_text_to_clipboard(
                            &sec.content,
                            &format!("Copied {} section to clipboard", sec.kind),
                        );
                    }
                }
                KeyCode::Enter | KeyCode::Char('y') => {
                    if let Some(idx) = list_state.selected() {
                        if let Some(sec) = sections.get(idx).cloned() {
                            self.modal = Modal::None;
                            self.copy_text_to_clipboard(
                                &sec.content,
                                &format!("Copied {} section to clipboard", sec.kind),
                            );
                        }
                    }
                }
                _ => {}
            }
            return;
        }

        if let Modal::CopyLines {
            lines,
            cursor,
            anchor,
            scroll,
        } = &mut self.modal
        {
            let max_idx = lines.len().saturating_sub(1);
            let vp = self.modal_body_height.max(4);
            match code {
                KeyCode::Esc | KeyCode::Char('q') => {
                    self.modal = Modal::None;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    *cursor = cursor.saturating_sub(1);
                    if (*cursor as u16) < *scroll {
                        *scroll = *cursor as u16;
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    *cursor = (*cursor + 1).min(max_idx);
                    if (*cursor as u16) >= scroll.saturating_add(vp) {
                        *scroll = (*cursor as u16).saturating_sub(vp.saturating_sub(1));
                    }
                }
                KeyCode::PageUp => {
                    let step = vp.saturating_sub(2).max(1) as usize;
                    *cursor = cursor.saturating_sub(step);
                    *scroll = scroll.saturating_sub(step as u16);
                }
                KeyCode::PageDown => {
                    let step = vp.saturating_sub(2).max(1) as usize;
                    *cursor = (*cursor + step).min(max_idx);
                    if (*cursor as u16) >= scroll.saturating_add(vp) {
                        *scroll = (*cursor as u16).saturating_sub(vp.saturating_sub(1));
                    }
                }
                KeyCode::Char(' ') | KeyCode::Char('v') => {
                    *anchor = if anchor.is_some() {
                        None
                    } else {
                        Some(*cursor)
                    };
                }
                KeyCode::Enter | KeyCode::Char('y') => {
                    let (lo, hi) = if let Some(a) = *anchor {
                        (a.min(*cursor), a.max(*cursor))
                    } else {
                        (*cursor, *cursor)
                    };
                    let selected = lines[lo..=hi.min(max_idx)].join("\n");
                    let count = hi.saturating_sub(lo) + 1;
                    self.modal = Modal::None;
                    self.copy_text_to_clipboard(
                        &selected,
                        &format!("Copied {count} clean line(s) to clipboard"),
                    );
                }
                _ => {}
            }
            return;
        }

        if let Modal::Help {
            tab,
            selected,
            scroll,
            awaiting_key,
        } = &mut self.modal
        {
            const HELP_TABS: usize = 5;
            const CONFIG_ITEMS: usize = 15;
            if *awaiting_key {
                let new_key = match code {
                    KeyCode::Esc => {
                        *awaiting_key = false;
                        return;
                    }
                    KeyCode::Char(c) => c.to_string(),
                    KeyCode::F(n) => format!("F{n}"),
                    _ => return,
                };
                let action = match *selected {
                    6 => "toggle_preview",
                    7 => "swap_side",
                    8 => "copy_section",
                    9 => "search",
                    10 => "command",
                    11 => "focus_left",
                    12 => "focus_right",
                    13 => "help",
                    14 => "new_chat",
                    _ => {
                        *awaiting_key = false;
                        return;
                    }
                };
                *awaiting_key = false;
                self.send_cmd(DaemonCmd::UpdateKeybind {
                    action: action.to_string(),
                    key: new_key,
                });
                return;
            }

            let max_doc_s = self.modal_max_scroll;
            match code {
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') => {
                    self.modal = Modal::None;
                }
                KeyCode::Char(d @ '1'..='5') => {
                    *tab = (d as u8 - b'1') as usize;
                    *scroll = 0;
                }
                KeyCode::Tab | KeyCode::Right => {
                    *tab = (*tab + 1) % HELP_TABS;
                    *scroll = 0;
                }
                KeyCode::BackTab | KeyCode::Left => {
                    *tab = if *tab == 0 { HELP_TABS - 1 } else { *tab - 1 };
                    *scroll = 0;
                }
                KeyCode::Char('l') if *tab < 4 => {
                    *tab = (*tab + 1) % HELP_TABS;
                    *scroll = 0;
                }
                KeyCode::Char('h') if *tab < 4 => {
                    *tab = if *tab == 0 { HELP_TABS - 1 } else { *tab - 1 };
                    *scroll = 0;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    if *tab == 4 {
                        *selected = selected.saturating_sub(1);
                        self.help_cfg_state.select(Some(*selected));
                    } else {
                        *scroll = scroll.saturating_sub(2);
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if *tab == 4 {
                        *selected = (*selected + 1).min(CONFIG_ITEMS - 1);
                        self.help_cfg_state.select(Some(*selected));
                    } else {
                        *scroll = (*scroll + 2).min(max_doc_s.max(20));
                    }
                }
                KeyCode::PageUp if *tab < 4 => *scroll = scroll.saturating_sub(12),
                KeyCode::PageDown if *tab < 4 => *scroll = (*scroll + 12).min(max_doc_s.max(20)),
                KeyCode::Char('g') | KeyCode::Home if *tab < 4 => *scroll = 0,
                KeyCode::Char('G') | KeyCode::End if *tab < 4 => *scroll = max_doc_s,
                KeyCode::Char('c') => {
                    *tab = 4;
                    *scroll = 0;
                }
                KeyCode::Char('e') => {
                    let p = tui_config_path().to_string_lossy().into_owned();
                    self.open_markdown_viewer(&p);
                }
                KeyCode::Char('R') => {
                    self.send_cmd(DaemonCmd::ResetKeybinds);
                }
                KeyCode::Enter | KeyCode::Char(' ') if *tab == 4 => match *selected {
                    0 => self.send_cmd(DaemonCmd::ToggleZenMode),
                    1 => {
                        let presets = [[20, 60, 20], [18, 64, 18], [25, 50, 25], [15, 70, 15]];
                        let cur = self.snap.pane_ratios;
                        let next_idx = presets
                            .iter()
                            .position(|&p| p == cur)
                            .map(|i| (i + 1) % presets.len())
                            .unwrap_or(0);
                        self.send_cmd(DaemonCmd::SetPaneRatios {
                            ratios: presets[next_idx],
                        });
                    }
                    2 => {
                        let next_side = if self.snap.preview_side == "left" {
                            "right"
                        } else {
                            "left"
                        };
                        self.send_cmd(DaemonCmd::SetPreviewSide {
                            side: next_side.to_string(),
                        });
                    }
                    3 => self.send_cmd(DaemonCmd::ToggleAutoPreview),
                    4 => self.send_cmd(DaemonCmd::ToggleStartMode),
                    5 => self.send_cmd(DaemonCmd::ToggleShowTips),
                    6..=14 => {
                        *awaiting_key = true;
                    }
                    _ => {}
                },
                _ => {}
            }
            return;
        }

        if self.modal_filter_active {
            match code {
                KeyCode::Esc => {
                    if self.modal_filter.is_empty() {
                        self.modal_filter_active = false;
                        self.history_search_results = None;
                        self.modal = Modal::None;
                    } else {
                        self.modal_filter.clear();
                        self.modal_filter_active = false;
                        self.history_search_results = None;
                        if matches!(self.modal, Modal::History(_)) {
                            self.send_cmd(DaemonCmd::SearchConversations {
                                query: String::new(),
                                limit: 100,
                                offset: 0,
                            });
                        }
                    }
                    return;
                }
                KeyCode::Backspace => {
                    self.modal_filter.pop();
                    if matches!(self.modal, Modal::History(_)) {
                        self.send_cmd(DaemonCmd::SearchConversations {
                            query: self.modal_filter.clone(),
                            limit: 100,
                            offset: 0,
                        });
                    }
                    let len = self.modal_len();
                    if let Some(st) = self.modal_state_mut() {
                        st.select(if len > 0 { Some(0) } else { None });
                    }
                    return;
                }
                KeyCode::Enter => {
                    self.modal_filter_active = false;
                    return;
                }
                KeyCode::Up => {
                    let len = self.modal_len();
                    if let Some(st) = self.modal_state_mut() {
                        if len > 0 {
                            let next = st.selected().map(|i| i.saturating_sub(1)).unwrap_or(0);
                            st.select(Some(next));
                        }
                    }
                    return;
                }
                KeyCode::Down => {
                    let len = self.modal_len();
                    if let Some(st) = self.modal_state_mut() {
                        if len > 0 {
                            let next = st.selected().map(|i| (i + 1).min(len - 1)).unwrap_or(0);
                            st.select(Some(next));
                        }
                    }
                    return;
                }
                KeyCode::Char(c) => {
                    self.modal_filter.push(c);
                    if matches!(self.modal, Modal::History(_)) {
                        self.send_cmd(DaemonCmd::SearchConversations {
                            query: self.modal_filter.clone(),
                            limit: 100,
                            offset: 0,
                        });
                    }
                    let len = self.modal_len();
                    if let Some(st) = self.modal_state_mut() {
                        st.select(if len > 0 { Some(0) } else { None });
                    }
                    return;
                }
                _ => return,
            }
        }

        match code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.modal_filter.clear();
                self.modal_filter_active = false;
                self.modal = Modal::None;
                return;
            }
            KeyCode::Char('/') => {
                self.modal_filter_active = true;
                return;
            }
            KeyCode::Char('a') if matches!(self.modal, Modal::Provider(_)) => {
                self.open_api_keys_modal();
                return;
            }
            KeyCode::Char('r') if matches!(self.modal, Modal::Model(_)) => {
                self.send_cmd(DaemonCmd::FetchModels);
                return;
            }
            KeyCode::Char('m')
                if matches!(self.modal, Modal::History(_)) && self.history_search_has_more =>
            {
                let offset = self.filtered_history().len();
                self.send_cmd(DaemonCmd::SearchConversations {
                    query: self.modal_filter.clone(),
                    limit: 100,
                    offset,
                });
                return;
            }
            KeyCode::Char('p') if matches!(self.modal, Modal::History(_)) => {
                let hist = self.filtered_history();
                let target = if let Modal::History(ref st) = self.modal {
                    st.selected()
                        .and_then(|idx| hist.get(idx))
                        .map(|c| (c.id, !c.pinned))
                } else {
                    None
                };
                if let Some((conversation_id, pinned)) = target {
                    self.send_cmd(DaemonCmd::SetConversationPinned {
                        conversation_id,
                        pinned,
                    });
                }
                return;
            }
            KeyCode::Char('d') | KeyCode::Delete if matches!(self.modal, Modal::History(_)) => {
                let hist = self.filtered_history();
                let mut del_cid = None;
                if let Modal::History(ref mut st) = self.modal {
                    if let Some(idx) = st.selected() {
                        if let Some(conv) = hist.get(idx) {
                            del_cid = Some(conv.id);
                            let rem = hist.len().saturating_sub(1);
                            st.select(if rem == 0 {
                                None
                            } else {
                                Some(idx.min(rem - 1))
                            });
                        }
                    }
                }
                if let Some(conversation_id) = del_cid {
                    self.send_cmd(DaemonCmd::DeleteConversation { conversation_id });
                }
                return;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                let len = self.modal_len();
                if let Some(st) = self.modal_state_mut() {
                    if len > 0 {
                        let next = st.selected().map(|i| i.saturating_sub(1)).unwrap_or(0);
                        st.select(Some(next));
                    }
                }
                return;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let len = self.modal_len();
                if let Some(st) = self.modal_state_mut() {
                    if len > 0 {
                        let next = st.selected().map(|i| (i + 1).min(len - 1)).unwrap_or(0);
                        st.select(Some(next));
                    }
                }
                return;
            }
            KeyCode::Enter => {}
            _ => return,
        }

        let provs = self.filtered_providers();
        let mods = self.filtered_models();
        let hist = self.filtered_history();
        self.modal_filter.clear();
        self.modal_filter_active = false;
        let modal = std::mem::replace(&mut self.modal, Modal::None);
        match modal {
            Modal::Provider(st) => {
                if let Some(idx) = st.selected() {
                    if let Some((id, _, _)) = provs.get(idx).cloned() {
                        self.send_cmd(DaemonCmd::SelectProvider { id });
                    }
                }
            }
            Modal::Model(st) => {
                if let Some(idx) = st.selected() {
                    if let Some(model) = mods.get(idx).cloned() {
                        self.send_cmd(DaemonCmd::SelectModel { model });
                    }
                }
            }
            Modal::History(st) => {
                if let Some(idx) = st.selected() {
                    if let Some(conv) = hist.get(idx) {
                        let id = conv.id;
                        self.auto_scroll = true;
                        self.send_cmd(DaemonCmd::SelectConversation {
                            conversation_id: Some(id),
                        });
                    }
                }
            }
            Modal::None
            | Modal::Help { .. }
            | Modal::MarkdownPicker { .. }
            | Modal::MarkdownViewer { .. }
            | Modal::PreviewFull { .. }
            | Modal::ModelSpecs { .. }
            | Modal::CopyPicker { .. }
            | Modal::CopyLines { .. }
            | Modal::EditPicker { .. }
            | Modal::Update { .. }
            | Modal::ApiKeys { .. }
            | Modal::AgentPrompt { .. }
            | Modal::HoloGraph { .. } => {}
        }
    }

    fn modal_len(&self) -> usize {
        match &self.modal {
            Modal::None
            | Modal::Help { .. }
            | Modal::MarkdownViewer { .. }
            | Modal::PreviewFull { .. }
            | Modal::ModelSpecs { .. }
            | Modal::CopyLines { .. }
            | Modal::Update { .. }
            | Modal::AgentPrompt { .. }
            | Modal::HoloGraph { .. } => 0,
            Modal::ApiKeys { entries, .. } => entries.len(),
            Modal::Provider(_) => self.filtered_providers().len(),
            Modal::Model(_) => self.filtered_models().len(),
            Modal::History(_) => self.filtered_history().len(),
            Modal::MarkdownPicker { files, .. } => files.len(),
            Modal::CopyPicker { sections, .. } => sections.len(),
            Modal::EditPicker { prompts, .. } => prompts.len(),
        }
    }

    fn modal_state_mut(&mut self) -> Option<&mut ListState> {
        match &mut self.modal {
            Modal::None
            | Modal::Help { .. }
            | Modal::MarkdownViewer { .. }
            | Modal::PreviewFull { .. }
            | Modal::ModelSpecs { .. }
            | Modal::CopyLines { .. }
            | Modal::Update { .. }
            | Modal::AgentPrompt { .. }
            | Modal::HoloGraph { .. } => None,
            Modal::Provider(s)
            | Modal::Model(s)
            | Modal::History(s)
            | Modal::MarkdownPicker { list_state: s, .. }
            | Modal::CopyPicker { list_state: s, .. }
            | Modal::EditPicker { list_state: s, .. }
            | Modal::ApiKeys { list_state: s, .. } => Some(s),
        }
    }

    fn render_history_sidebar(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect) {
        let focused = self.focus == FocusPane::History;
        let border_color = if focused {
            theme::BORDER_ACTIVE
        } else {
            theme::BORDER_IDLE
        };
        let spinner = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"][(self.tick / 2) % 10];
        let live_count = self.snap.active_chat_ids.len();
        let raw_title = if live_count > 0 {
            format!(
                " Chats ({}) • {} live ",
                self.snap.history.len(),
                live_count
            )
        } else {
            format!(" Chats ({}) ", self.snap.history.len())
        };
        let title = truncate_ellipsis(&raw_title, area.width.saturating_sub(2) as usize);
        let outer = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_color))
            .style(Style::default().bg(theme::BG_SURFACE))
            .title(Span::styled(
                title,
                Style::default()
                    .fg(if live_count > 0 {
                        theme::ACCENT_WARM
                    } else if focused {
                        theme::ACCENT_PRIMARY
                    } else {
                        theme::TEXT_SECONDARY
                    })
                    .add_modifier(Modifier::BOLD),
            ));
        let inner = outer.inner(area);
        frame.render_widget(outer, area);

        if inner.height < 5 || inner.width < 8 {
            return;
        }

        // Apply clean horizontal breathing margin inside the sidebar border
        let padded = Rect {
            x: inner.x.saturating_add(1),
            y: inner.y,
            width: inner.width.saturating_sub(2),
            height: inner.height,
        };

        let show_footer = padded.height >= 11;
        let parts = if show_footer {
            Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(1),
                    Constraint::Length(1),
                    Constraint::Length(1),
                    Constraint::Min(3),
                    Constraint::Length(1),
                    Constraint::Length(1),
                ])
                .split(padded)
        } else {
            Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(1),
                    Constraint::Length(1),
                    Constraint::Length(1),
                    Constraint::Min(3),
                ])
                .split(padded)
        };

        // Top toolbar: clickable [+ New Chat] pill + live indicator / hint
        let new_lbl = if parts[0].width < 20 {
            " + New "
        } else {
            " + New Chat "
        };
        let new_w = (new_lbl.width() as u16).min(parts[0].width);
        self.last_new_chat_rect = Some(Rect {
            x: parts[0].x,
            y: parts[0].y,
            width: new_w,
            height: 1,
        });
        let right_hint = if live_count > 0 {
            format!("{spinner} {live_count} running")
        } else {
            "Ctrl+N".to_string()
        };
        let hint_budget = parts[0].width.saturating_sub(new_w + 1) as usize;
        let hint_txt = truncate_ellipsis(&right_hint, hint_budget);
        let pad_w = (parts[0].width as usize).saturating_sub(new_w as usize + hint_txt.width());
        let top_bar = Paragraph::new(Line::from(vec![
            Span::styled(
                new_lbl,
                Style::default()
                    .bg(theme::BG_COPY_PILL)
                    .fg(theme::ACCENT_OK)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" ".repeat(pad_w)),
            Span::styled(
                hint_txt,
                Style::default().fg(if live_count > 0 {
                    theme::ACCENT_BRAND
                } else {
                    theme::TEXT_MUTED
                }),
            ),
        ]));
        frame.render_widget(top_bar, parts[0]);

        let top_rule = Paragraph::new(Line::from(Span::styled(
            "─".repeat(parts[1].width as usize),
            Style::default().fg(theme::RULE_SUBTLE),
        )));
        frame.render_widget(top_rule, parts[1]);
        // parts[2] is intentional 1-row top margin before the first chat card

        let list_area = parts[3];
        self.last_history_list_rect = Some(list_area);
        // Reserve 1 column on the right for the inner scrollbar so it never clips item text.
        let card_w = list_area.width.saturating_sub(1) as usize;
        let text_max = card_w.saturating_sub(4).max(6);

        if self.snap.history.is_empty() {
            let empty = Paragraph::new(vec![
                Line::from(Span::styled(
                    " No saved chats yet",
                    Style::default().fg(theme::TEXT_SECONDARY),
                )),
                Line::from(Span::styled(
                    " Ask a prompt to begin",
                    Style::default().fg(theme::TEXT_MUTED),
                )),
            ]);
            frame.render_widget(empty, list_area);
        } else {
            let pulse_color = if (self.tick / 6).is_multiple_of(2) {
                theme::ACCENT_WARM
            } else {
                theme::ACCENT_BRAND
            };
            let selected_idx = self.history_state.selected();
            let items: Vec<ListItem<'_>> = self
                .snap
                .history
                .iter()
                .enumerate()
                .map(|(idx, c)| {
                    let is_active = self.snap.active_conversation_id == Some(c.id);
                    let is_live = self.snap.active_chat_ids.contains(&c.id);
                    let is_selected = selected_idx == Some(idx);
                    let card_bg = if is_selected {
                        if focused {
                            theme::BG_SELECT
                        } else {
                            Color::Rgb(28, 42, 66)
                        }
                    } else if is_active || is_live {
                        Color::Rgb(22, 30, 42)
                    } else {
                        Color::Reset
                    };
                    let (gutter, gutter_color) = if is_live {
                        (format!(" {spinner} "), pulse_color)
                    } else if is_active || is_selected {
                        (" ┃ ".to_string(), theme::ACCENT_PRIMARY)
                    } else if c.pinned {
                        (" ★ ".to_string(), theme::ACCENT_WARM)
                    } else {
                        ("   ".to_string(), theme::TEXT_MUTED)
                    };
                    let sub_gutter = if is_live {
                        (" ┃ ".to_string(), pulse_color)
                    } else if is_active || is_selected {
                        (" ┃ ".to_string(), theme::ACCENT_PRIMARY)
                    } else {
                        ("   ".to_string(), theme::TEXT_MUTED)
                    };
                    let title_fg = if is_live {
                        theme::ACCENT_WARM
                    } else if is_active {
                        theme::ACCENT_PRIMARY
                    } else {
                        theme::TEXT_PRIMARY
                    };
                    let raw_title = if c.is_branch {
                        format!(
                            "⑂ {}",
                            c.title.strip_suffix(" (branch)").unwrap_or(&c.title)
                        )
                    } else {
                        c.title.clone()
                    };
                    let title_txt = truncate_ellipsis(&raw_title, text_max);
                    let title_pad = card_w.saturating_sub(gutter.width() + title_txt.width());

                    let sub_raw = if is_live {
                        format!("generating · {}", c.model)
                    } else if c.pinned {
                        format!("pinned · {}", c.model)
                    } else if is_active {
                        format!("active · {}", c.model)
                    } else {
                        c.model.clone()
                    };
                    let sub_txt = truncate_ellipsis(&sub_raw, text_max);
                    let sub_pad = card_w.saturating_sub(sub_gutter.0.width() + sub_txt.width());
                    let sub_fg = if is_live {
                        pulse_color
                    } else if is_active || is_selected {
                        theme::TEXT_SECONDARY
                    } else {
                        theme::TEXT_MUTED
                    };

                    // Separated 3-row card rhythm (title + metadata + blank spacer row)
                    ListItem::new(vec![
                        Line::from(vec![
                            Span::styled(
                                gutter,
                                Style::default()
                                    .fg(gutter_color)
                                    .bg(card_bg)
                                    .add_modifier(Modifier::BOLD),
                            ),
                            Span::styled(
                                title_txt,
                                Style::default().fg(title_fg).bg(card_bg).add_modifier(
                                    if is_active || is_live || is_selected {
                                        Modifier::BOLD
                                    } else {
                                        Modifier::empty()
                                    },
                                ),
                            ),
                            Span::styled(" ".repeat(title_pad), Style::default().bg(card_bg)),
                        ]),
                        Line::from(vec![
                            Span::styled(
                                sub_gutter.0,
                                Style::default().fg(sub_gutter.1).bg(card_bg),
                            ),
                            Span::styled(sub_txt, Style::default().fg(sub_fg).bg(card_bg)),
                            Span::styled(" ".repeat(sub_pad), Style::default().bg(card_bg)),
                        ]),
                        Line::from(""),
                    ])
                })
                .collect();

            frame.render_stateful_widget(List::new(items), list_area, &mut self.history_state);
            let viewport_items = (list_area.height / 3).max(1) as usize;
            render_inner_scrollbar(
                frame,
                list_area,
                self.snap.history.len(),
                viewport_items,
                self.history_state.selected().unwrap_or(0),
                if live_count > 0 {
                    theme::ACCENT_WARM
                } else {
                    theme::SCROLL_THUMB
                },
            );
        }

        if show_footer {
            render_modal_footer(
                frame,
                parts[4],
                parts[5],
                &[("Enter", "Open"), ("j/k", "Move"), ("Ctrl+N", "New")],
            );
        }
    }

    fn render_preview_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect) {
        let focused = self.focus == FocusPane::Inspector;
        let border_color = if focused {
            theme::ACCENT_OK
        } else {
            theme::BORDER_IDLE
        };
        let art_title = self
            .preview_artifacts
            .get(self.preview_idx)
            .map(|a| a.title.as_str())
            .unwrap_or("Empty");
        let panel_title = truncate_ellipsis(
            &format!(
                " Preview [{}/{}] • {} ",
                self.preview_idx + 1,
                self.preview_artifacts.len().max(1),
                art_title
            ),
            area.width.saturating_sub(2) as usize,
        );
        let outer = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_color))
            .style(Style::default().bg(theme::BG_SURFACE))
            .title(Span::styled(
                panel_title,
                Style::default()
                    .fg(if focused {
                        theme::ACCENT_OK
                    } else {
                        theme::TEXT_SECONDARY
                    })
                    .add_modifier(Modifier::BOLD),
            ));
        let inner = outer.inner(area);
        frame.render_widget(outer, area);

        if inner.height < 3 || inner.width < 4 {
            return;
        }
        let parts = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Min(1),
            ])
            .split(inner);

        // Single-seam integrated toolbar row: [◀] [▶] [Copy (y)] [Full] [×]
        let prev_lbl = " ◀ ";
        let next_lbl = " ▶ ";
        let copy_lbl = " Copy (y) ";
        let full_lbl = " Full ";
        let close_lbl = " × ";
        let prev_w = prev_lbl.width() as u16;
        let next_w = next_lbl.width() as u16;
        let copy_w = copy_lbl.width() as u16;
        let full_w = full_lbl.width() as u16;
        let close_w = close_lbl.width() as u16;

        self.last_preview_bar_rect = Some(parts[0]);
        let mut px = parts[0].x;
        let pmax = parts[0].x + parts[0].width;
        let has_multi = self.preview_artifacts.len() > 1;
        let mut bar_spans = Vec::new();
        if has_multi && px + prev_w + 1 + next_w + 1 + copy_w <= pmax {
            self.preview_prev_x_range = Some((px, px + prev_w));
            px += prev_w + 1;
            self.preview_next_x_range = Some((px, px + next_w));
            px += next_w + 1;
            bar_spans.push(Span::styled(
                prev_lbl,
                Style::default()
                    .bg(theme::BG_CHIP_KEY)
                    .fg(theme::TEXT_SECONDARY),
            ));
            bar_spans.push(Span::raw(" "));
            bar_spans.push(Span::styled(
                next_lbl,
                Style::default()
                    .bg(theme::BG_CHIP_KEY)
                    .fg(theme::TEXT_SECONDARY),
            ));
            bar_spans.push(Span::raw(" "));
        }
        let cx0 = px;
        let cx1 = (cx0 + copy_w).min(pmax);
        self.preview_copy_x_range = Some((cx0, cx1));
        px = cx1 + 1;
        bar_spans.push(Span::styled(
            copy_lbl,
            Style::default()
                .bg(theme::BG_COPY_PILL)
                .fg(theme::ACCENT_OK)
                .add_modifier(Modifier::BOLD),
        ));
        if px + full_w <= pmax {
            self.preview_full_x_range = Some((px, px + full_w));
            px += full_w + 1;
            bar_spans.push(Span::raw(" "));
            bar_spans.push(Span::styled(
                full_lbl,
                Style::default()
                    .bg(theme::BG_BADGE_INFO)
                    .fg(theme::ACCENT_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            ));
        }
        let close_x0 = pmax.saturating_sub(close_w);
        if close_x0 >= px {
            self.preview_close_x_range = Some((close_x0, pmax));
            let gap = close_x0.saturating_sub(px.saturating_sub(1)) as usize;
            let hint_txt = truncate_ellipsis("s:Side  p:Models", gap.saturating_sub(1));
            let hint_pad = gap.saturating_sub(hint_txt.width() + 1);
            if !hint_txt.is_empty() {
                bar_spans.push(Span::raw(" "));
                bar_spans.push(Span::styled(
                    hint_txt,
                    Style::default().fg(theme::TEXT_MUTED),
                ));
                bar_spans.push(Span::raw(" ".repeat(hint_pad)));
            } else {
                bar_spans.push(Span::raw(" ".repeat(gap)));
            }
            bar_spans.push(Span::styled(
                close_lbl,
                Style::default()
                    .bg(theme::BG_CHIP_LABEL)
                    .fg(theme::TEXT_SECONDARY),
            ));
        }
        frame.render_widget(Paragraph::new(Line::from(bar_spans)), parts[0]);

        let divider = Paragraph::new(Line::from(Span::styled(
            "─".repeat(parts[1].width as usize),
            Style::default().fg(theme::RULE_SUBTLE),
        )));
        frame.render_widget(divider, parts[1]);

        let inner_w = parts[2].width.saturating_sub(2).max(20) as usize;
        let body_lines: Vec<Line<'static>> =
            if let Some(art) = self.preview_artifacts.get(self.preview_idx) {
                let mut out = Vec::new();
                match art.kind.as_str() {
                    "markdown" => out.extend(render_markdown_lines(&art.content, None, inner_w)),
                    "html" => {
                        let md = html_to_readable_markdown(&art.content);
                        out.extend(render_markdown_lines(&md, None, inner_w));
                    }
                    _ => {
                        let fenced = format!("```{}\n{}\n```", art.kind, art.content);
                        out.extend(render_markdown_lines(&fenced, None, inner_w));
                    }
                }
                out
            } else {
                vec![Line::from(Span::styled(
                    "No artifact generated yet.",
                    Style::default().fg(theme::TEXT_MUTED),
                ))]
            };

        let body_lines = prewrap_lines(body_lines, parts[2].width.saturating_sub(1) as usize);
        let body_len = body_lines.len();
        self.last_preview_max_scroll = u16::try_from(body_len)
            .unwrap_or(u16::MAX)
            .saturating_sub(parts[2].height);
        self.preview_scroll = self.preview_scroll.min(self.last_preview_max_scroll);
        let p = Paragraph::new(body_lines)
            .wrap(Wrap { trim: false })
            .scroll((self.preview_scroll, 0));
        frame.render_widget(p, parts[2]);
        render_inner_scrollbar(
            frame,
            parts[2],
            body_len,
            parts[2].height as usize,
            self.preview_scroll as usize,
            theme::ACCENT_OK,
        );
    }

    fn render_inspector_panel(&mut self, frame: &mut ratatui::Frame<'_>, area: Rect) {
        let focused = self.focus == FocusPane::Inspector;
        let border_color = if focused {
            theme::BORDER_ACTIVE
        } else {
            theme::BORDER_IDLE
        };
        let sections = if self.snap.show_tips {
            Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(9),
                    Constraint::Min(5),
                    Constraint::Length(9),
                ])
                .split(area)
        } else {
            Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(9), Constraint::Min(5)])
                .split(area)
        };

        let val_max = sections[0].width.saturating_sub(13).max(8) as usize;
        let (ctx_win, tier, api_proto) =
            infer_model_specs(&self.snap.model, &self.snap.provider_kind);
        let msg_count = self.snap.messages.len();
        let specs_lines = vec![
            Line::from(vec![
                Span::styled("Provider  ", Style::default().fg(theme::TEXT_MUTED)),
                Span::styled(
                    truncate_ellipsis(&self.snap.provider_name, val_max),
                    Style::default()
                        .fg(theme::ACCENT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled("Model     ", Style::default().fg(theme::TEXT_MUTED)),
                Span::styled(
                    truncate_ellipsis(&self.snap.model, val_max),
                    Style::default()
                        .fg(theme::ACCENT_WARM)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled("Context   ", Style::default().fg(theme::TEXT_MUTED)),
                Span::styled(
                    truncate_ellipsis(&ctx_win, val_max),
                    Style::default().fg(theme::ACCENT_OK),
                ),
            ]),
            Line::from(vec![
                Span::styled("Tier      ", Style::default().fg(theme::TEXT_MUTED)),
                Span::styled(
                    truncate_ellipsis(&tier, val_max),
                    Style::default().fg(theme::ACCENT_SECONDARY),
                ),
            ]),
            Line::from(vec![
                Span::styled("API       ", Style::default().fg(theme::TEXT_MUTED)),
                Span::styled(
                    truncate_ellipsis(&api_proto, val_max),
                    Style::default().fg(theme::TEXT_PRIMARY),
                ),
            ]),
            Line::from(vec![
                Span::styled("Auth      ", Style::default().fg(theme::TEXT_MUTED)),
                Span::styled(
                    truncate_ellipsis(
                        &if self.snap.provider_id.is_empty()
                            || self.is_provider_configured(&self.snap.provider_id)
                        {
                            format!("{} (✓ ready)", self.snap.provider_auth)
                        } else {
                            format!("{} (✗ no key — Ctrl+K)", self.snap.provider_auth)
                        },
                        val_max,
                    ),
                    Style::default().fg(
                        if self.snap.provider_id.is_empty()
                            || self.is_provider_configured(&self.snap.provider_id)
                        {
                            theme::ACCENT_OK
                        } else {
                            theme::ACCENT_WARM
                        },
                    ),
                ),
            ]),
            Line::from(vec![
                Span::styled("Session   ", Style::default().fg(theme::TEXT_MUTED)),
                Span::styled(
                    truncate_ellipsis(
                        &format!("{msg_count} msgs • Side:{}", self.snap.preview_side),
                        val_max,
                    ),
                    Style::default().fg(theme::TEXT_SECONDARY),
                ),
            ]),
        ];
        let specs_box = Paragraph::new(specs_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(border_color))
                .title(Span::styled(
                    " Model Specs ",
                    Style::default()
                        .fg(if focused {
                            theme::ACCENT_PRIMARY
                        } else {
                            theme::TEXT_SECONDARY
                        })
                        .add_modifier(Modifier::BOLD),
                )),
        );
        self.last_specs_rect = Some(sections[0]);
        self.last_tips_rect = if self.snap.show_tips {
            Some(sections[2])
        } else {
            None
        };
        frame.render_widget(specs_box, sections[0]);

        if self.preview_open {
            self.last_models_rect = None;
            self.render_preview_panel(frame, sections[1]);
        } else {
            self.last_models_rect = Some(sections[1]);
            let model_name_max = sections[1].width.saturating_sub(5).max(8) as usize;
            let model_items: Vec<ListItem<'_>> = if self.snap.models.is_empty() {
                vec![ListItem::new(Span::styled(
                    " Press r to fetch models",
                    Style::default().fg(theme::TEXT_MUTED),
                ))]
            } else {
                self.snap
                    .models
                    .iter()
                    .map(|m| {
                        let active = m == &self.snap.model;
                        let prefix = if active { "★ " } else { "  " };
                        let label = truncate_ellipsis(m, model_name_max);
                        let tier = hyprpilot::ai::models::classify_model_tier(m);
                        let tier_color = match tier {
                            hyprpilot::ai::models::ModelTier::Free => theme::ACCENT_OK,
                            hyprpilot::ai::models::ModelTier::Fast => theme::ACCENT_PRIMARY,
                            hyprpilot::ai::models::ModelTier::Standard => theme::TEXT_PRIMARY,
                            hyprpilot::ai::models::ModelTier::Flagship => theme::ACCENT_WARM,
                        };
                        ListItem::new(Line::from(vec![
                            Span::styled(
                                prefix,
                                Style::default().fg(if active {
                                    theme::ACCENT_WARM
                                } else {
                                    theme::TEXT_MUTED
                                }),
                            ),
                            Span::styled(
                                label,
                                Style::default().fg(tier_color).add_modifier(if active {
                                    Modifier::BOLD
                                } else {
                                    Modifier::empty()
                                }),
                            ),
                        ]))
                    })
                    .collect()
            };
            let switcher_raw = " Models ";
            let switcher_title =
                truncate_ellipsis(switcher_raw, sections[1].width.saturating_sub(2) as usize);
            let model_list = List::new(model_items)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::default().fg(border_color))
                        .title(Span::styled(
                            switcher_title,
                            Style::default()
                                .fg(if focused {
                                    theme::ACCENT_WARM
                                } else {
                                    theme::TEXT_SECONDARY
                                })
                                .add_modifier(Modifier::BOLD),
                        )),
                )
                .highlight_style(
                    Style::default()
                        .bg(theme::BG_SELECT)
                        .fg(theme::TEXT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                );
            frame.render_stateful_widget(model_list, sections[1], &mut self.inspector_model_state);
            let model_vp = sections[1].height.saturating_sub(2).max(1) as usize;
            render_scrollbar(
                frame,
                sections[1],
                self.snap.models.len(),
                model_vp,
                self.inspector_model_state.selected().unwrap_or(0),
                theme::SCROLL_THUMB,
            );
        }

        if !self.snap.show_tips {
            return;
        }
        // Lower-third: Concise TUI Tips & Help Launcher
        let kb = &self.snap.keybinds;
        let tip_w = sections[2].width.saturating_sub(14).max(8) as usize;
        let tips_lines = vec![
            Line::from(vec![
                Span::styled(
                    " Esc/i    ",
                    Style::default()
                        .fg(theme::ACCENT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    truncate_ellipsis("Normal / Insert mode", tip_w),
                    Style::default().fg(theme::TEXT_SECONDARY),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    " Alt+1-3  ",
                    Style::default()
                        .fg(theme::ACCENT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    truncate_ellipsis("Switch panes", tip_w),
                    Style::default().fg(theme::TEXT_SECONDARY),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    format!(" {:<8} ", format!("{}text", kb.search)),
                    Style::default()
                        .fg(theme::ACCENT_WARM)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    truncate_ellipsis("Search (n/N next/prev)", tip_w),
                    Style::default().fg(theme::TEXT_SECONDARY),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    format!(" {:<8} ", format!("Ctrl+Y/{}", kb.copy_section)),
                    Style::default()
                        .fg(theme::ACCENT_OK)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    truncate_ellipsis("Clean section copy", tip_w),
                    Style::default().fg(theme::TEXT_SECONDARY),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    format!(" {:<8} ", format!("{}/{}", kb.toggle_preview, kb.swap_side)),
                    Style::default()
                        .fg(theme::ACCENT_SECONDARY)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    truncate_ellipsis("Preview / Swap side", tip_w),
                    Style::default().fg(theme::TEXT_SECONDARY),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    format!(" {:<8} ", format!("{}/F1", kb.help)),
                    Style::default()
                        .fg(theme::ACCENT_BRAND)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    truncate_ellipsis("Help & Keybind Config", tip_w),
                    Style::default().fg(theme::TEXT_PRIMARY),
                ),
            ]),
        ];
        let tips_box = Paragraph::new(tips_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme::BORDER_IDLE))
                .title(Span::styled(
                    " Shortcuts (? Help) ",
                    Style::default()
                        .fg(theme::TEXT_SECONDARY)
                        .add_modifier(Modifier::BOLD),
                )),
        );
        frame.render_widget(tips_box, sections[2]);
    }

    fn render(&mut self, frame: &mut ratatui::Frame<'_>) {
        let full_area = frame.area();
        self.last_full_area = full_area;
        // Zen Mode (enabled by default) keeps only the chat window unless Preview is open or Zen is toggled off.
        let wide_mode = !self.snap.zen_mode
            && !self.chat_zoomed
            && self.force_panes.unwrap_or(full_area.width >= 150);
        let [r_left, r_center, r_right] = self.live_pane_ratios.unwrap_or(self.snap.pane_ratios);
        let pv_pct = self.preview_split_pct.clamp(20, 70);

        let (left_area, center_area, right_area): (Option<Rect>, Rect, Option<Rect>) =
            if self.chat_zoomed {
                (None, full_area, None)
            } else if wide_mode {
                let cols = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([
                        Constraint::Percentage(r_left),
                        Constraint::Percentage(r_center),
                        Constraint::Percentage(r_right),
                    ])
                    .split(full_area);
                (Some(cols[0]), cols[1], Some(cols[2]))
            } else if self.preview_open {
                if self.snap.preview_side == "left" {
                    let cols = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([
                            Constraint::Percentage(pv_pct),
                            Constraint::Percentage(100 - pv_pct),
                        ])
                        .split(full_area);
                    (Some(cols[0]), cols[1], None)
                } else {
                    let cols = Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([
                            Constraint::Percentage(100 - pv_pct),
                            Constraint::Percentage(pv_pct),
                        ])
                        .split(full_area);
                    (None, cols[0], Some(cols[1]))
                }
            } else {
                (None, full_area, None)
            };

        self.last_left_rect = left_area;
        self.last_right_rect = right_area;
        self.last_specs_rect = None;
        self.last_models_rect = None;
        self.last_tips_rect = None;
        self.last_modal_rect = None;
        self.last_modal_list_rect = None;
        self.last_history_list_rect = None;
        self.last_new_chat_rect = None;
        self.last_preview_bar_rect = None;
        self.preview_prev_x_range = None;
        self.preview_next_x_range = None;
        self.preview_copy_x_range = None;
        self.preview_full_x_range = None;
        self.preview_close_x_range = None;
        self.preview_full_copy_rect = None;
        self.stop_stream_rect = None;
        self.header_hitboxes.clear();
        self.footer_hitboxes.clear();
        self.help_tab_hitboxes.clear();
        self.copy_button_hitboxes.clear();

        if let Some(la) = left_area {
            if self.preview_open && self.snap.preview_side == "left" {
                self.render_preview_panel(frame, la);
            } else {
                self.render_history_sidebar(frame, la);
            }
        }
        if let Some(ra) = right_area {
            if wide_mode {
                // Keep Model Specs (top) & Tips (bottom) always visible; only swap middle slot!
                self.render_inspector_panel(frame, ra);
            } else if self.preview_open {
                self.render_preview_panel(frame, ra);
            }
        }

        // Pre-wrap multi-line prompt input at exact char cursor (shows muted placeholder when empty)
        let input_inner_w = center_area.width.saturating_sub(2).max(20) as usize;
        let mut wrapped_input: Vec<Line<'static>> = Vec::new();
        if !self.pending_attachments.is_empty() {
            let mut chip_spans = vec![Span::styled(
                " 📎 ",
                Style::default()
                    .fg(theme::ACCENT_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            )];
            let mut used = 4usize;
            for att in &self.pending_attachments {
                let chip = format!(" {} ", truncate_ellipsis(&att.filename, 22));
                let cw = chip.width();
                if used + cw + 1 > input_inner_w {
                    break;
                }
                chip_spans.push(Span::styled(
                    chip,
                    Style::default()
                        .bg(theme::BG_BADGE_INFO)
                        .fg(theme::ACCENT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                ));
                chip_spans.push(Span::raw(" "));
                used += cw + 1;
            }
            wrapped_input.push(Line::from(chip_spans));
        }
        if self.input.is_empty() {
            let mut spans = vec![Span::styled(
                " ❯ ",
                Style::default()
                    .fg(theme::ACCENT_BRAND)
                    .add_modifier(Modifier::BOLD),
            )];
            if self.vim_mode == VimMode::Insert {
                spans.push(Span::styled(
                    "▎",
                    Style::default().fg(theme::ACCENT_PRIMARY),
                ));
            }
            let ph = truncate_ellipsis(
                "Ask anything… (Shift+Enter: newline, Esc: Normal)",
                input_inner_w.saturating_sub(5),
            );
            spans.push(Span::styled(ph, Style::default().fg(theme::TEXT_MUTED)));
            wrapped_input.push(Line::from(spans));
        } else {
            let cursor_char = self.input_cursor.min(self.input.chars().count());
            let mut global_char = 0usize;
            for (line_idx, seg) in self.input.split('\n').enumerate() {
                let seg_chars: Vec<char> = seg.chars().collect();
                let seg_len = seg_chars.len();
                let lead = if line_idx == 0 {
                    Span::styled(
                        " ❯ ",
                        Style::default()
                            .fg(theme::ACCENT_BRAND)
                            .add_modifier(Modifier::BOLD),
                    )
                } else {
                    Span::styled("   ", Style::default())
                };
                let mut line_spans = vec![lead];
                if self.vim_mode == VimMode::Insert
                    && cursor_char >= global_char
                    && cursor_char <= global_char + seg_len
                {
                    let rel = cursor_char - global_char;
                    let before: String = seg_chars[..rel].iter().collect();
                    let after: String = seg_chars[rel..].iter().collect();
                    if !before.is_empty() {
                        line_spans.push(Span::styled(
                            before,
                            Style::default().fg(theme::TEXT_PRIMARY),
                        ));
                    }
                    line_spans.push(Span::styled(
                        "▎",
                        Style::default().fg(theme::ACCENT_PRIMARY),
                    ));
                    if !after.is_empty() {
                        line_spans.push(Span::styled(
                            after,
                            Style::default().fg(theme::TEXT_PRIMARY),
                        ));
                    }
                } else {
                    line_spans.push(Span::styled(
                        seg.to_string(),
                        Style::default().fg(theme::TEXT_PRIMARY),
                    ));
                }
                let mut seg_wrapped =
                    wrap_styled_line_preserving_prefix(Line::from(line_spans), 1, input_inner_w);
                for cont in seg_wrapped.iter_mut().skip(1) {
                    if let Some(first) = cont.spans.first_mut() {
                        first.content = "   ".into();
                    }
                }
                wrapped_input.extend(seg_wrapped);
                global_char += seg_len + 1;
            }
        }
        let max_input_h = (center_area.height / 3).clamp(4, 12);
        let input_height = ((wrapped_input.len() as u16) + 2).clamp(3, max_input_h);
        let input_scroll =
            (wrapped_input.len() as u16).saturating_sub(input_height.saturating_sub(2));

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(6),
                Constraint::Length(input_height),
                Constraint::Length(1),
            ])
            .split(center_area);

        // Cohesive width-adaptive header pills + Vim Mode indicator
        let spinner = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"][self.tick % 10];
        let (mode_text, mode_bg) = match self.vim_mode {
            VimMode::Insert => (" INSERT ", theme::BG_MODE_INSERT),
            VimMode::Normal => (" NORMAL ", theme::BG_MODE_NORMAL),
            VimMode::Search => (" SEARCH ", Color::Rgb(144, 102, 24)),
            VimMode::Command => (" CMD ", Color::Rgb(120, 54, 136)),
        };
        let mode_badge = Span::styled(
            mode_text,
            Style::default()
                .bg(mode_bg)
                .fg(theme::TEXT_PRIMARY)
                .add_modifier(Modifier::BOLD),
        );

        let compact_hdr = chunks[0].width < 96;
        let brand_text = if compact_hdr {
            " ✦ "
        } else {
            " ✦ HyprPilot "
        };

        let web_text = if self.snap.web_search_enabled {
            " Web:ON "
        } else {
            " Web:OFF "
        };
        let web_badge = if self.snap.web_search_enabled {
            Span::styled(
                web_text,
                Style::default()
                    .bg(theme::BG_BADGE_INFO)
                    .fg(theme::ACCENT_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            Span::styled(
                web_text,
                Style::default()
                    .bg(theme::BG_CHIP_LABEL)
                    .fg(theme::TEXT_MUTED),
            )
        };

        let agent_text = if compact_hdr {
            if self.snap.agent_mode {
                " Agt:ON "
            } else {
                " Agt:OFF "
            }
        } else if self.snap.agent_mode {
            " Agent:ON "
        } else {
            " Agent:OFF "
        };
        let agent_badge = if self.snap.agent_mode {
            Span::styled(
                agent_text,
                Style::default()
                    .bg(theme::BG_CHIP_LABEL)
                    .fg(theme::ACCENT_BRAND)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            Span::styled(
                agent_text,
                Style::default()
                    .bg(theme::BG_CHIP_LABEL)
                    .fg(theme::TEXT_MUTED),
            )
        };

        let failover_text = if compact_hdr {
            if self.snap.auto_failover {
                " FO:ON "
            } else {
                " FO:OFF "
            }
        } else if self.snap.auto_failover {
            " Failover:ON "
        } else {
            " Failover:OFF "
        };
        let failover_badge = if self.snap.auto_failover {
            Span::styled(
                failover_text,
                Style::default()
                    .bg(theme::BG_COPY_PILL)
                    .fg(theme::ACCENT_OK)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            Span::styled(
                failover_text,
                Style::default()
                    .bg(theme::BG_CHIP_LABEL)
                    .fg(theme::TEXT_MUTED),
            )
        };

        let bg_active_count = self
            .snap
            .active_chat_ids
            .iter()
            .filter(|&&id| Some(id) != self.snap.active_conversation_id)
            .count();
        let bg_text = if bg_active_count > 0 {
            format!(" {spinner} {bg_active_count} live ")
        } else {
            String::new()
        };

        let inner_hdr_w = chunks[0].width as usize;
        let prov_budget = if compact_hdr { 10 } else { 20 };
        let prov_name = truncate_ellipsis(&self.snap.provider_name, prov_budget);
        let prov_text = format!(" {prov_name} ");

        let fixed_w = mode_text.width()
            + 1
            + brand_text.width()
            + 1
            + prov_text.width()
            + 1
            + web_text.width()
            + 1
            + agent_text.width()
            + 1
            + failover_text.width()
            + if bg_text.is_empty() {
                0
            } else {
                1 + bg_text.width()
            };
        let (ver_text, ver_style) = if self.installed_update_bin.is_some() {
            (
                " ✓ Restart ".to_string(),
                Style::default()
                    .bg(theme::BG_COPY_PILL)
                    .fg(theme::ACCENT_OK)
                    .add_modifier(Modifier::BOLD),
            )
        } else if let Some(info) = &self.available_update {
            (
                format!(" v{} → {} ", hyprpilot::APP_VERSION, info.tag_name),
                Style::default()
                    .bg(theme::ACCENT_BRAND_BG)
                    .fg(theme::TEXT_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            (
                format!(" v{} ", hyprpilot::APP_VERSION),
                Style::default()
                    .bg(theme::BG_CHIP_LABEL)
                    .fg(theme::TEXT_MUTED),
            )
        };
        let fixed_w = fixed_w + ver_text.width() + 1;
        let reserve_status = if self.snap.streaming || self.local_notice.is_some() {
            14usize
        } else {
            8usize
        };
        let model_budget = inner_hdr_w
            .saturating_sub(fixed_w + reserve_status + 2)
            .clamp(8, 36);
        let model_name = truncate_ellipsis(&self.snap.model, model_budget);
        let model_text = format!(" {model_name} ");

        self.last_header_rect = chunks[0];
        let hdr_start = chunks[0].x;
        let hdr_end = chunks[0].x + chunks[0].width;
        let mut hx = hdr_start;
        let mut push_hdr_hitbox = |width: usize, act: Option<MouseAction>| {
            let x0 = hx;
            let x1 = (hx.saturating_add(width as u16)).min(hdr_end);
            if let Some(a) = act {
                if x0 < x1 {
                    self.header_hitboxes.push((x0, x1, a));
                }
            }
            hx = x1.saturating_add(1);
        };
        push_hdr_hitbox(mode_text.width(), Some(MouseAction::ToggleMode));
        push_hdr_hitbox(brand_text.width(), None);
        push_hdr_hitbox(prov_text.width(), Some(MouseAction::OpenProvider));
        push_hdr_hitbox(model_text.width(), Some(MouseAction::OpenModel));
        push_hdr_hitbox(web_text.width(), Some(MouseAction::ToggleWeb));
        push_hdr_hitbox(agent_text.width(), Some(MouseAction::ToggleAgent));
        push_hdr_hitbox(failover_text.width(), Some(MouseAction::ToggleFailover));
        if !bg_text.is_empty() {
            push_hdr_hitbox(bg_text.width(), Some(MouseAction::OpenHistory));
        }
        push_hdr_hitbox(ver_text.width(), Some(MouseAction::CheckOrInstallUpdate));

        let rem_status_w = (hdr_end.saturating_sub(hx)) as usize;
        let status_span = if self.snap.streaming {
            Span::styled(
                truncate_ellipsis(&format!(" {spinner} Streaming"), rem_status_w),
                Style::default()
                    .fg(theme::ACCENT_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            let msg = self
                .local_notice
                .as_deref()
                .unwrap_or(self.snap.status.as_str());
            Span::styled(
                truncate_ellipsis(&format!(" {msg}"), rem_status_w),
                Style::default().fg(theme::TEXT_MUTED),
            )
        };

        let mut header_spans = vec![
            mode_badge,
            Span::raw(" "),
            Span::styled(
                brand_text,
                Style::default()
                    .fg(theme::ACCENT_BRAND)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            Span::styled(
                prov_text,
                Style::default()
                    .bg(theme::BG_CHIP_LABEL)
                    .fg(theme::ACCENT_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            Span::styled(
                model_text,
                Style::default()
                    .bg(theme::BG_CHIP_LABEL)
                    .fg(theme::ACCENT_WARM)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            web_badge,
            Span::raw(" "),
            agent_badge,
            Span::raw(" "),
            failover_badge,
        ];
        if !bg_text.is_empty() {
            header_spans.push(Span::raw(" "));
            header_spans.push(Span::styled(
                bg_text,
                Style::default()
                    .bg(theme::BG_BADGE_LIVE)
                    .fg(theme::ACCENT_WARM)
                    .add_modifier(Modifier::BOLD),
            ));
        }
        header_spans.push(Span::raw(" "));
        header_spans.push(Span::styled(ver_text, ver_style));
        header_spans.push(status_span);

        let header =
            Paragraph::new(Line::from(header_spans)).style(Style::default().bg(theme::BG_HEADER));
        frame.render_widget(header, chunks[0]);

        // Chat Transcript (pre-wrapped so prefixes & span styles never break across lines)
        let inner_width = chunks[1].width.saturating_sub(2).max(24) as usize;
        self.last_transcript_inner_w = inner_width;
        let inner_height = chunks[1].height.saturating_sub(2);
        let mut lines: Vec<Line<'static>> = Vec::new();
        self.transcript_row_artifacts.clear();
        let is_empty_chat = self.snap.messages.is_empty() && !self.snap.streaming;
        if is_empty_chat {
            let card_rows = 6u16;
            let top_pad = inner_height.saturating_sub(card_rows) / 2;
            for _ in 0..top_pad {
                lines.push(Line::from(""));
            }
            let greeting = match chrono::Timelike::hour(&chrono::Local::now()) {
                5..=11 => "Good morning",
                12..=16 => "Good afternoon",
                17..=22 => "Good evening",
                _ => "Burning the midnight oil?",
            };
            lines.push(Line::from(vec![
                Span::styled(
                    "✦ ",
                    Style::default()
                        .fg(theme::ACCENT_BRAND)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    greeting,
                    Style::default()
                        .fg(theme::TEXT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                ),
            ]));
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "What can I help you with? Press Enter to send.",
                Style::default().fg(theme::TEXT_SECONDARY),
            )));
            lines.push(Line::from(Span::styled(
                "Esc: Normal  ·  Ctrl+P: Provider  ·  Ctrl+M: Model",
                Style::default().fg(theme::TEXT_MUTED),
            )));
            lines.push(Line::from(Span::styled(
                "Ctrl+K: API Keys  ·  Ctrl+E: Preview  ·  ?: Help",
                Style::default().fg(theme::TEXT_MUTED),
            )));
            if !self.snap.provider_id.is_empty()
                && !self.is_provider_configured(&self.snap.provider_id)
            {
                lines.push(Line::from(""));
                lines.push(Line::from(Span::styled(
                    format!(
                        "⚠ No API key configured for {} — press Ctrl+K (or :keys) to add one",
                        self.snap.provider_name
                    ),
                    Style::default()
                        .fg(theme::ACCENT_WARM)
                        .add_modifier(Modifier::BOLD),
                )));
            }
            self.transcript_row_artifacts.resize(lines.len(), None);
        } else {
            for m in &self.snap.messages {
                let start = lines.len();
                let msg_model = m.model.as_deref().unwrap_or(&self.snap.model);
                render_styled_message(
                    &mut lines,
                    &m.role,
                    &m.content,
                    msg_model,
                    false,
                    inner_width,
                    m.stats.as_ref(),
                    self.compact_tool_outputs,
                );
                let added = lines.len() - start;
                if m.role == "assistant" {
                    let msg_slice = std::slice::from_ref(m);
                    let arts = extract_artifacts(msg_slice);
                    let code_blocks = extract_fenced_blocks(&m.content);
                    let fallback = arts.first().cloned();
                    // Record [Copy] hitbox on assistant header row
                    if let Some(hdr) = lines.get(start) {
                        let plain: String = hdr.spans.iter().map(|s| s.content.as_ref()).collect();
                        if let Some(pos) = plain.find("[Copy]") {
                            let x0 = plain[..pos].width() as u16;
                            self.copy_button_hitboxes
                                .push((
                                    start,
                                    x0,
                                    x0 + 6,
                                    hyprpilot::agent::strip_tool_trace_blocks(&m.content),
                                ));
                        }
                    }
                    // Map EVERY fenced code block header ("╭─ lang") to its exact body in `code_blocks`
                    let mut code_idx = 0usize;
                    let mut in_code_box = false;
                    for (rel_i, line) in lines[start..].iter_mut().enumerate() {
                        let is_code_hdr = line
                            .spans
                            .iter()
                            .any(|s| s.style.bg == Some(Color::Rgb(34, 46, 66)));
                        let is_code_row = line.spans.iter().any(|s| s.content.as_ref() == "▍ ");
                        if in_code_box && !is_code_row && !is_code_hdr {
                            in_code_box = false;
                            code_idx += 1;
                        }
                        if is_code_hdr {
                            in_code_box = true;
                            if let Some(block_body) = code_blocks.get(code_idx) {
                                let plain: String =
                                    line.spans.iter().map(|s| s.content.as_ref()).collect();
                                let prefix_w = plain.width() as u16;
                                line.spans.push(Span::raw(" "));
                                line.spans.push(Span::styled(
                                    "[Copy]",
                                    Style::default()
                                        .bg(theme::BG_COPY_PILL)
                                        .fg(theme::ACCENT_OK)
                                        .add_modifier(Modifier::BOLD),
                                ));
                                self.copy_button_hitboxes.push((
                                    start + rel_i,
                                    prefix_w + 1,
                                    prefix_w + 7,
                                    block_body.clone(),
                                ));
                            }
                        }
                        let art = if in_code_box {
                            code_blocks
                                .get(code_idx)
                                .and_then(|b| arts.iter().find(|a| &a.content == b).cloned())
                                .or_else(|| fallback.clone())
                        } else {
                            fallback.clone()
                        };
                        self.transcript_row_artifacts.push(art);
                    }
                } else {
                    self.transcript_row_artifacts
                        .extend(std::iter::repeat_n(None, added));
                }
            }
            if self.snap.streaming {
                let start = lines.len();
                let text = if self.snap.streaming_reply.is_empty() {
                    format!("{spinner} Thinking...")
                } else {
                    self.snap.streaming_reply.clone()
                };
                let text = hyprpilot::agent::format_tool_trace_block(&self.snap.tool_trace)
                    .map(|block| format!("{block}\n{text}"))
                    .unwrap_or(text);
                render_styled_message_with_anim(
                    &mut lines,
                    "assistant",
                    &text,
                    &self.snap.model,
                    true,
                    inner_width,
                    None,
                    self.compact_tool_outputs,
                    (!self.snap.tool_trace.is_empty()).then_some(self.tick),
                );
                let added = lines.len() - start;
                self.transcript_row_artifacts
                    .extend(std::iter::repeat_n(None, added));
            }
        }

        if !self.search_query.trim().is_empty() {
            let q = self.search_query.trim().to_string();
            for line in &mut lines {
                highlight_line_substring(line, &q, Color::Rgb(86, 70, 20));
            }
        }

        // Record plain text rows for pane-clamped selection and highlight exact selected char columns
        self.rendered_transcript_lines = lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect();
        self.last_transcript_rect = chunks[1];

        if let (Some(a), Some(b)) = (self.drag_anchor, self.drag_cursor) {
            let ((r0, c0), (r1, c1)) = if a <= b { (a, b) } else { (b, a) };
            for (idx, line) in lines.iter_mut().enumerate() {
                if idx >= r0 && idx <= r1 {
                    let line_chars: usize = line.spans.iter().map(|s| s.content.width()).sum();
                    let lo = if idx == r0 { c0 } else { 0 };
                    let hi = if idx == r1 {
                        c1.saturating_add(1).min(line_chars)
                    } else {
                        line_chars
                    };
                    if lo < hi {
                        highlight_line_range(line, lo, hi, Color::Rgb(42, 72, 118));
                    }
                }
            }
        }

        let total_wrapped_rows = lines.len();
        let max_scroll = u16::try_from(total_wrapped_rows)
            .unwrap_or(u16::MAX)
            .saturating_sub(inner_height);
        self.last_max_scroll = max_scroll;
        if self.auto_scroll {
            self.scroll_offset = max_scroll;
        } else {
            self.scroll_offset = self.scroll_offset.min(max_scroll);
        }

        let chat_focused = self.focus == FocusPane::Chat;
        let conv_title = self
            .snap
            .active_conversation_id
            .and_then(|cid| self.snap.history.iter().find(|h| h.id == cid))
            .map(|h| h.title.as_str())
            .unwrap_or("New Chat");
        let transcript_title_raw = if !self.search_matches.is_empty() {
            format!(
                " Conversation [Match {}/{}] ",
                self.search_match_idx + 1,
                self.search_matches.len()
            )
        } else if !self.auto_scroll && self.snap.streaming {
            " Conversation [Scroll Paused • G: Bottom] ".to_string()
        } else if !self.auto_scroll && max_scroll > 0 {
            format!(" {conv_title} [G: Bottom] ")
        } else {
            format!(" {conv_title} ")
        };
        let transcript_title = truncate_ellipsis(
            &transcript_title_raw,
            chunks[1].width.saturating_sub(4) as usize,
        );
        let mut transcript = Paragraph::new(lines).scroll((self.scroll_offset, 0)).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(if chat_focused {
                    theme::BORDER_ACTIVE
                } else {
                    theme::BORDER_IDLE
                }))
                .title(Span::styled(
                    transcript_title,
                    Style::default()
                        .fg(if !self.auto_scroll && self.snap.streaming {
                            theme::ACCENT_WARM
                        } else if chat_focused {
                            theme::ACCENT_PRIMARY
                        } else {
                            theme::TEXT_SECONDARY
                        })
                        .add_modifier(Modifier::BOLD),
                )),
        );
        if is_empty_chat {
            transcript = transcript.alignment(Alignment::Center);
        }
        frame.render_widget(transcript, chunks[1]);
        if !is_empty_chat {
            render_scrollbar(
                frame,
                chunks[1],
                total_wrapped_rows,
                inner_height as usize,
                self.scroll_offset as usize,
                if !self.auto_scroll && self.snap.streaming {
                    theme::ACCENT_WARM
                } else {
                    theme::SCROLL_THUMB
                },
            );
        }

        // Input Box (vertically expanding, wrapped)
        let input_title = if self.snap.streaming {
            " Streaming "
        } else {
            match self.vim_mode {
                VimMode::Insert => " Prompt ",
                VimMode::Normal => " Normal ",
                VimMode::Search => " Search ",
                VimMode::Command => " Command ",
            }
        };
        let input_border = if self.snap.streaming {
            theme::BORDER_WARN
        } else if self.vim_mode == VimMode::Normal {
            theme::BORDER_IDLE
        } else {
            theme::BORDER_ACTIVE
        };
        let input_box = Paragraph::new(wrapped_input)
            .scroll((input_scroll, 0))
            .style(Style::default().bg(theme::BG_SURFACE))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(input_border))
                    .title(Span::styled(
                        input_title,
                        Style::default().fg(if self.snap.streaming {
                            theme::ACCENT_WARM
                        } else if self.vim_mode == VimMode::Normal {
                            theme::TEXT_SECONDARY
                        } else {
                            theme::ACCENT_PRIMARY
                        }),
                    )),
            );
        self.last_input_rect = chunks[2];
        frame.render_widget(input_box, chunks[2]);
        if self.snap.streaming && chunks[2].width >= 20 {
            let stop_lbl = " ■ Stop (Ctrl+X) ";
            let stop_w = stop_lbl.width() as u16;
            let stop_x = (chunks[2].x + chunks[2].width).saturating_sub(stop_w + 1);
            if stop_x > chunks[2].x + 2 {
                let srect = Rect {
                    x: stop_x,
                    y: chunks[2].y,
                    width: stop_w,
                    height: 1,
                };
                self.stop_stream_rect = Some(srect);
                frame.render_widget(
                    Paragraph::new(Line::from(Span::styled(
                        stop_lbl,
                        Style::default()
                            .bg(theme::ACCENT_BRAND_BG)
                            .fg(theme::TEXT_PRIMARY)
                            .add_modifier(Modifier::BOLD),
                    ))),
                    srect,
                );
            }
        }

        // Bottom Bar: Vim Search / Command prompt or width-aware clickable shortcut chips
        self.last_footer_rect = chunks[3];
        let mut fx = chunks[3].x;
        let max_fx = chunks[3].x + chunks[3].width;
        let mut build_chips = |defs: &[(&str, &str, MouseAction)]| -> Vec<Span<'static>> {
            let mut spans = Vec::with_capacity(defs.len() * 3 + 3);
            let help_reserve = 8u16; // room for " +? " overflow pill when truncated
            let mut overflowed = false;
            for (i, &(k, l, act)) in defs.iter().enumerate() {
                let chip_w = (k.width() + l.width() + 3) as u16;
                let sep_w = if spans.is_empty() { 0 } else { 1 };
                let has_more = i + 1 < defs.len();
                let limit = if has_more {
                    max_fx.saturating_sub(help_reserve)
                } else {
                    max_fx
                };
                if fx.saturating_add(sep_w + chip_w) > limit {
                    overflowed = true;
                    break;
                }
                if sep_w > 0 {
                    spans.push(Span::raw(" "));
                    fx += 1;
                }
                self.footer_hitboxes.push((fx, fx + chip_w, act));
                fx += chip_w;
                spans.push(Span::styled(
                    format!(" {k}"),
                    Style::default()
                        .bg(theme::BG_CHIP_KEY)
                        .fg(theme::ACCENT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                ));
                spans.push(Span::styled(
                    format!(":{l} "),
                    Style::default()
                        .bg(theme::BG_CHIP_LABEL)
                        .fg(theme::TEXT_SECONDARY),
                ));
            }
            if overflowed && fx.saturating_add(6) <= max_fx {
                if !spans.is_empty() {
                    spans.push(Span::raw(" "));
                    fx += 1;
                }
                let more_w = 6u16;
                self.footer_hitboxes
                    .push((fx, fx + more_w, MouseAction::OpenHelp));
                spans.push(Span::styled(
                    " +",
                    Style::default()
                        .bg(theme::BG_CHIP_KEY)
                        .fg(theme::ACCENT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                ));
                spans.push(Span::styled(
                    ":?  ",
                    Style::default()
                        .bg(theme::BG_CHIP_LABEL)
                        .fg(theme::TEXT_SECONDARY),
                ));
            }
            spans
        };
        let kb = &self.snap.keybinds;
        let normal_chips: Vec<(&str, &str, MouseAction)> = vec![
            ("i", "Insert", MouseAction::EnterInsert),
            (kb.search.as_str(), "Search", MouseAction::EnterSearch),
            (kb.command.as_str(), "Cmd", MouseAction::EnterCommand),
            ("Ctrl+K", "Keys", MouseAction::OpenApiKeys),
            (
                kb.toggle_preview.as_str(),
                "Preview",
                MouseAction::TogglePreview,
            ),
            (kb.copy_section.as_str(), "Copy", MouseAction::OpenCopy),
            (kb.help.as_str(), "Help", MouseAction::OpenHelp),
        ];
        let footer = match self.vim_mode {
            VimMode::Search => Paragraph::new(Line::from(vec![
                Span::styled(
                    " /",
                    Style::default()
                        .fg(theme::ACCENT_WARM)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    self.search_query.clone(),
                    Style::default().fg(theme::TEXT_PRIMARY),
                ),
                Span::styled("█  ", Style::default().fg(theme::ACCENT_WARM)),
                Span::styled(
                    format!("({} matches)", self.search_matches.len()),
                    Style::default().fg(theme::TEXT_MUTED),
                ),
            ])),
            VimMode::Command => Paragraph::new(Line::from(vec![
                Span::styled(
                    " :",
                    Style::default()
                        .fg(theme::ACCENT_SECONDARY)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    self.command_buf.clone(),
                    Style::default().fg(theme::TEXT_PRIMARY),
                ),
                Span::styled("█", Style::default().fg(theme::ACCENT_SECONDARY)),
            ])),
            VimMode::Normal => Paragraph::new(Line::from(build_chips(&normal_chips))),
            VimMode::Insert => Paragraph::new(Line::from(build_chips(&[
                ("Esc", "Normal", MouseAction::ToggleMode),
                ("Ctrl+G", "Chats", MouseAction::OpenHistory),
                ("Ctrl+M", "Model", MouseAction::OpenModel),
                ("Ctrl+K", "Keys", MouseAction::OpenApiKeys),
                ("Ctrl+E", "Preview", MouseAction::TogglePreview),
                ("F1", "Help", MouseAction::OpenHelp),
            ]))),
        }
        .style(Style::default().bg(theme::BG_HEADER));
        frame.render_widget(footer, chunks[3]);

        // Modals
        let mut active_modal = std::mem::replace(&mut self.modal, Modal::None);
        self.render_active_modal(frame, &mut active_modal);
        self.modal = active_modal;
    }

    fn render_active_modal(&mut self, frame: &mut ratatui::Frame<'_>, active_modal: &mut Modal) {
        match active_modal {
            Modal::None => {}
            Modal::Help {
                tab,
                selected,
                scroll,
                awaiting_key,
            } => {
                let area = centered_rect(88, 86, frame.area());
                self.last_modal_rect = Some(area);
                let inner = render_modal_shell(
                    frame,
                    area,
                    concat!(
                        " HyprPilot TUI v",
                        env!("CARGO_PKG_VERSION"),
                        " Manual & Configurator "
                    ),
                    theme::BORDER_ACTIVE,
                    theme::ACCENT_PRIMARY,
                );
                if inner.height < 6 || inner.width < 20 {
                    return;
                }
                let parts = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(1),
                        Constraint::Length(1),
                        Constraint::Min(4),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ])
                    .split(inner);

                let tab_names: [&str; 5] = if parts[0].width >= 102 {
                    [
                        "1:Overview & Modes",
                        "2:Motions & Search",
                        "3:Panes & Preview",
                        "4:Commands (:ex)",
                        "5:TUI Config",
                    ]
                } else {
                    [
                        "1:Overview",
                        "2:Motions",
                        "3:Preview",
                        "4:Commands",
                        "5:Config",
                    ]
                };
                let mut tab_spans = Vec::new();
                let mut tx = parts[0].x;
                let max_tx = parts[0].x + parts[0].width;
                let ty = parts[0].y;
                for (i, name) in tab_names.iter().enumerate() {
                    let label = format!(" {name} ");
                    let tw = label.chars().count() as u16;
                    if tx.saturating_add(tw) > max_tx {
                        break;
                    }
                    self.help_tab_hitboxes.push((ty, tx, tx + tw, i));
                    tx += tw + 1;
                    if i == *tab {
                        tab_spans.push(Span::styled(
                            label,
                            Style::default()
                                .bg(theme::BG_SELECT)
                                .fg(theme::ACCENT_PRIMARY)
                                .add_modifier(Modifier::BOLD),
                        ));
                    } else {
                        tab_spans.push(Span::styled(
                            label,
                            Style::default()
                                .bg(theme::BG_CHIP_LABEL)
                                .fg(theme::TEXT_SECONDARY),
                        ));
                    }
                    if tx < max_tx {
                        tab_spans.push(Span::raw(" "));
                    }
                }
                frame.render_widget(Paragraph::new(Line::from(tab_spans)), parts[0]);
                frame.render_widget(
                    Paragraph::new(Line::from(Span::styled(
                        "─".repeat(parts[1].width as usize),
                        Style::default().fg(theme::RULE_SUBTLE),
                    ))),
                    parts[1],
                );

                if *tab == 4 {
                    let body_split = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([Constraint::Length(1), Constraint::Min(3)])
                        .split(parts[2]);
                    let cfg_path = tui_config_path().display().to_string();
                    let path_line = Paragraph::new(Line::from(vec![
                        Span::styled(" Config file: ", Style::default().fg(theme::TEXT_MUTED)),
                        Span::styled(
                            truncate_ellipsis(
                                &cfg_path,
                                body_split[0].width.saturating_sub(15) as usize,
                            ),
                            Style::default().fg(theme::ACCENT_OK),
                        ),
                    ]));
                    frame.render_widget(path_line, body_split[0]);

                    let kb = &self.snap.keybinds;
                    let rows: [(&str, String); 15] = [
                        (
                            "Zen Mode (Chat-Only Default)",
                            if self.snap.zen_mode {
                                "ON  (Enter or :zen / Z)".into()
                            } else {
                                "OFF  (Enter or :zen / Z)".into()
                            },
                        ),
                        (
                            "Layout Ratios (L/C/R %)",
                            format!(
                                "{}% / {}% / {}%  (Enter: cycle)",
                                self.snap.pane_ratios[0],
                                self.snap.pane_ratios[1],
                                self.snap.pane_ratios[2]
                            ),
                        ),
                        (
                            "Artifact Preview Side",
                            format!("{}  (Enter: swap)", self.snap.preview_side),
                        ),
                        (
                            "Auto-Preview MD Artifacts",
                            if self.snap.auto_preview_md {
                                "ON"
                            } else {
                                "OFF"
                            }
                            .into(),
                        ),
                        (
                            "Startup Vim Mode",
                            format!("{}  (insert / normal)", self.snap.start_mode),
                        ),
                        (
                            "Show Inspector Tips Panel",
                            if self.snap.show_tips { "ON" } else { "OFF" }.into(),
                        ),
                        ("Key: Toggle Preview", kb.toggle_preview.clone()),
                        ("Key: Swap Preview Side", kb.swap_side.clone()),
                        ("Key: Copy Clean Section", kb.copy_section.clone()),
                        ("Key: Search Transcript", kb.search.clone()),
                        ("Key: Command Bar", kb.command.clone()),
                        ("Key: Focus Left Pane", kb.focus_left.clone()),
                        ("Key: Focus Right Pane", kb.focus_right.clone()),
                        ("Key: Open Help", kb.help.clone()),
                        ("Key: New Chat", kb.new_chat.clone()),
                    ];

                    let val_max = body_split[1].width.saturating_sub(34).max(10) as usize;
                    let list_items: Vec<ListItem<'_>> = rows
                        .iter()
                        .enumerate()
                        .map(|(i, (label, val))| {
                            let is_sel = i == *selected;
                            let display_val = if is_sel && *awaiting_key {
                                "Press new key (Esc to cancel)...".to_string()
                            } else {
                                truncate_ellipsis(val, val_max)
                            };
                            let bg = if is_sel {
                                theme::BG_SELECT
                            } else {
                                Color::Reset
                            };
                            ListItem::new(Line::from(vec![
                                Span::styled(
                                    if is_sel { " ┃ " } else { "   " },
                                    Style::default()
                                        .fg(theme::ACCENT_PRIMARY)
                                        .bg(bg)
                                        .add_modifier(Modifier::BOLD),
                                ),
                                Span::styled(
                                    format!("{label:<28} "),
                                    Style::default()
                                        .fg(if is_sel {
                                            theme::TEXT_PRIMARY
                                        } else {
                                            theme::TEXT_SECONDARY
                                        })
                                        .bg(bg)
                                        .add_modifier(if is_sel {
                                            Modifier::BOLD
                                        } else {
                                            Modifier::empty()
                                        }),
                                ),
                                Span::styled(
                                    display_val,
                                    Style::default()
                                        .fg(if is_sel && *awaiting_key {
                                            theme::ACCENT_WARM
                                        } else if val.starts_with("OFF") {
                                            theme::TEXT_MUTED
                                        } else {
                                            theme::ACCENT_OK
                                        })
                                        .bg(bg),
                                ),
                            ]))
                        })
                        .collect();

                    self.last_modal_list_rect = Some(body_split[1]);
                    self.help_cfg_state.select(Some(*selected));
                    frame.render_stateful_widget(
                        List::new(list_items),
                        body_split[1],
                        &mut self.help_cfg_state,
                    );
                    render_inner_scrollbar(
                        frame,
                        body_split[1],
                        rows.len(),
                        body_split[1].height as usize,
                        *selected,
                        theme::SCROLL_THUMB,
                    );
                } else {
                    let doc_md = match *tab {
                        0 => {
                            "# HyprPilot TUI — Overview & Modal Architecture\n\n\
                              HyprPilot TUI combines **Neovim-style modal editing** with **Emacs-friendly Ctrl/Alt chords**.\n\n\
                              ## Modes\n\
                              - **INSERT** (`i` / `a` / `o` or startup default): Type prompts directly, `Enter` sends, `Ctrl+Backspace`/`Ctrl+W` deletes previous word, `Ctrl+U` clears line.\n\
                              - **NORMAL** (`Esc` from Insert): Zero-chord navigation (`j`/`k`, `gg`/`G`, `/`, `:`, `p`, `y`, `s`). Press `q` or `Esc` again to hide.\n\
                              - **SEARCH** (`/` in Normal): Incremental transcript search with highlighted matches (`n` next, `N` previous).\n\
                              - **COMMAND** (`:` in Normal): Ex-style command line (`:new`, `:p`, `:layout 20 60 20`, `:config`, `:q`).\n\n\
                              ## Adaptive Window Geometry\n\
                              - **50% Floating Popup** (`Alt+Shift+Space`): Shows **Chat only** for distraction-free speed.\n\
                              - **Fullscreen / Wide** (`width >= 150`): Expands to **20% Recent Chats | 60% Center Chat | 20% Model Specs & Tips** (configurable)."
                        }
                        1 => {
                            "# Neovim & Emacs Motions, Editing & Search\n\n\
                              ## Scrolling & Jumping (Normal Mode)\n\
                              - `j` / `Down` : Scroll down 2 lines (or move list cursor in sidebars)\n\
                              - `k` / `Up`   : Scroll up 2 lines\n\
                              - `Ctrl+D` / `Ctrl+U` : Half-page down / up (works in both Chat & Preview)\n\
                              - `gg` / `G`   : Jump to top / bottom of conversation or preview\n\n\
                              ## Insert Mode Editing (Emacs / Readline Style)\n\
                              - `Ctrl+W` / `Ctrl+Backspace` / `Alt+Backspace` : Kill previous word\n\
                              - `Ctrl+U`     : Clear prompt input buffer\n\
                              - `Ctrl+P` / `F2` : Switch AI Provider\n\
                              - `Ctrl+M` / `F3` : Switch Model\n\
                              - `Ctrl+K`        : Manage Provider API Keys (interactive modal + storage path)\n\
                              - `Alt+A`         : Toggle System Agent Mode (local/SSH tools + unified diffs)\n\
                              - `Alt+F`         : Toggle Auto-Failover Mode (retry + switch provider on token limits)\n\
                              - `Ctrl+G` / `F4` : Browse SQLite Chat History\n\n\
                              ## Incremental Search\n\
                              - `/`          : Enter Search mode and type pattern\n\
                              - `Enter`      : Lock pattern and jump to first match\n\
                              - `n` / `N`    : Jump to next / previous match with `[i/N]` counter"
                        }
                        2 => {
                            "# 3-Pane Workspace, Artifact Preview & Clean Copy\n\n\
                              ## Switching Panes (Works in Insert & Normal)\n\
                              - `Alt+1` / `Alt+2` / `Alt+3` : Focus Left (History), Center (Chat), or Right (Specs/Preview)\n\
                              - `F6` / `Ctrl+Left` / `Ctrl+Right` : Cycle pane focus\n\
                              - `Ctrl+W h` / `Ctrl+W l` / `Ctrl+W w` : Neovim window navigation\n\
                              - `Ctrl+B`     : Force-toggle 3-pane layout at any width\n\
                              - `Enter`      : In Left pane loads selected chat; in Right pane switches to highlighted model\n\n\
                              ## Live Markdown / HTML / SVG Artifact Preview\n\
                              - Auto-opens on your configured side (`right` by default) when a reply contains ```markdown / ```md / ```html / ```svg.\n\
                              - `p` / `Ctrl+E` : Toggle Artifact Preview manually\n\
                              - `s`            : Swap Preview side (`left` <-> `right`, saved to `tui.toml`)\n\
                              - `[` / `]`      : Cycle between artifacts in current reply; `x` closes preview\n\n\
                              ## Clean Clipboard Copy (Zero TUI Borders)\n\
                              - `Ctrl+Y` / `y` : Open Section Picker (`1-9` quick copy, `a` full reply, `v` Visual Line-Range mode)"
                        }
                        _ => {
                            "# `:ex` Command-Line Reference\n\n\
                              Press `:` in Normal mode to run any command:\n\n\
                              - `:new` / `:clear`        Start a fresh conversation\n\
                              - `:p` / `:preview`        Toggle live Artifact Preview pane\n\
                              - `:close` / `:pc`         Close Artifact Preview pane\n\
                              - `:side left | right`     Move Artifact Preview side (saved to `tui.toml`)\n\
                              - `:layout <L> <C> <R>`    Set pane percentages (sum=100, e.g. `:layout 20 60 20`)\n\
                              - `:layout save|load|delete <name>`, `:layout list`  Named layout presets\n\
                              - `:edit [N]`              Edit your Nth prompt (default: last) and resend it as a new branch\n\
                              - `:panes`                 Force-toggle 3-pane mode\n\
                              - `:agent`                 Toggle System Agent Mode (local/SSH tools + diffs)\n\
                              - `:web`                   Toggle Live Web Search & Weather (`Alt+W`)\n\
                              - `:failover [on|off|order <ids>|status]` Auto-Failover Mode (`Alt+F`)\n\
                              - `:profile [on|off|refresh|clear|notes <text>]` Adaptive prompt context\n\
                              - `:workspace [on|off]`    Toggle workspace instructions (`AGENTS.md` / `.hyprpilot.md`)\n\
                              - `:mcp [list|refresh|add|toggle|remove]` Manage MCP tool servers\n\
                              - `:keyring [on|off|status]` Store API keys in OS keyring\n\
                              - `:retry` / `:regen`      Regenerate last reply (`R` in Normal mode)\n\
                              - `:holo` / `Ctrl+T`       Open interactive Star Wars Tactical Holotable\n\
                              - `:trace`                 Expand or compact tool outputs and execution graph\n\
                              - `:telemetry [args]`      Opt-in anonymous analytics (`on|off|status|reset|url`)\n\
                              - `:keys` / `:apikey`      Open interactive API Key Manager (shows `config.toml` path)\n\
                              - `:guide`                 Open Onboarding & API Key Setup Guide\n\
                              - `:model` / `:provider`   Open Model or Provider selector\n\
                              - `:attach <path>`         Attach image/PDF/file to next prompt (`:attach clear` to clear)\n\
                              - `:export [md|html|json]` Export active chat; `:import <file.json>` to import\n\
                              - `:bugs` / `:report`      Report a bug or track GitHub issue status\n\
                              - `:history` / `:open`     Open History or `.md`/`.html`/`.pdf` file picker\n\
                              - `:copy` / `:yank`        Open Clean Section Copy & Visual Line-Range modal\n\
                              - `:refresh`               Fetch latest models from active provider API\n\
                              - `:config` / `:cfg`       Open TUI-only Configurator (`tui.toml`)\n\
                              - `:edit-config`           View raw `~/.config/hyprpilot/tui.toml`\n\
                              - `:q` / `:quit`           Hide / Exit HyprPilot TUI"
                        }
                    };
                    let doc_w = parts[2].width.saturating_sub(2).max(24) as usize;
                    let doc_lines = prewrap_lines(
                        render_markdown_lines(doc_md, None, doc_w),
                        parts[2].width.saturating_sub(1) as usize,
                    );
                    let total_doc = doc_lines.len();
                    self.modal_max_scroll = u16::try_from(total_doc)
                        .unwrap_or(u16::MAX)
                        .saturating_sub(parts[2].height);
                    *scroll = (*scroll).min(self.modal_max_scroll);
                    let doc_view = Paragraph::new(doc_lines)
                        .wrap(Wrap { trim: false })
                        .scroll((*scroll, 0));
                    frame.render_widget(doc_view, parts[2]);
                    render_inner_scrollbar(
                        frame,
                        parts[2],
                        total_doc,
                        parts[2].height as usize,
                        *scroll as usize,
                        theme::SCROLL_THUMB,
                    );
                }

                render_modal_footer(
                    frame,
                    parts[3],
                    parts[4],
                    &[
                        ("1-5/Tab", "Tabs"),
                        ("j/k", if *tab == 4 { "Select" } else { "Scroll" }),
                        ("Enter", if *tab == 4 { "Toggle/Bind" } else { "—" }),
                        ("e", "tui.toml"),
                        ("R", "Reset"),
                        ("Esc/q", "Close"),
                    ],
                );
            }
            Modal::Provider(st) => {
                let list_src = self.filtered_providers();
                let mut st_owned = st.clone();
                let items: Vec<ListItem<'_>> = if list_src.is_empty() {
                    vec![ListItem::new(Span::styled(
                        "  No providers match — press Esc to clear filter",
                        Style::default().fg(theme::TEXT_MUTED),
                    ))]
                } else {
                    list_src
                        .iter()
                        .map(|(id, name, model)| {
                            let active = id == &self.snap.provider_id;
                            let configured = self.is_provider_configured(id);
                            let mut spans = vec![
                                Span::styled(
                                    if active { " ● " } else { "   " },
                                    Style::default().fg(if active {
                                        theme::ACCENT_OK
                                    } else {
                                        theme::TEXT_MUTED
                                    }),
                                ),
                                Span::styled(
                                    name.clone(),
                                    Style::default()
                                        .fg(if !configured {
                                            theme::TEXT_MUTED
                                        } else if active {
                                            theme::ACCENT_OK
                                        } else {
                                            theme::ACCENT_PRIMARY
                                        })
                                        .add_modifier(if configured {
                                            Modifier::BOLD
                                        } else {
                                            Modifier::empty()
                                        }),
                                ),
                                Span::styled(" — ", Style::default().fg(theme::TEXT_MUTED)),
                                Span::styled(
                                    model.clone(),
                                    Style::default().fg(if configured {
                                        theme::ACCENT_WARM
                                    } else {
                                        theme::TEXT_MUTED
                                    }),
                                ),
                            ];
                            if !configured {
                                spans.push(Span::raw("  "));
                                spans.push(Span::styled(
                                    " no key ",
                                    Style::default()
                                        .bg(theme::BG_CHIP_LABEL)
                                        .fg(theme::TEXT_SECONDARY),
                                ));
                            }
                            ListItem::new(Line::from(spans))
                        })
                        .collect()
                };
                let title = if self.modal_filter_active || !self.modal_filter.is_empty() {
                    format!(" Select Provider [/{}] ", self.modal_filter)
                } else {
                    " Select Provider (/ Filter · a API Keys) ".to_string()
                };
                self.last_modal_rect = Some(centered_rect(72, 65, frame.area()));
                let list_rect = render_modal_list(
                    frame,
                    &title,
                    items,
                    &mut st_owned,
                    &[
                        ("j/k", "Move"),
                        ("/", "Filter"),
                        ("a", "API Keys"),
                        ("Enter", "Select"),
                        ("Esc/q", "Close"),
                    ],
                );
                *st = st_owned;
                self.last_modal_list_rect = Some(list_rect);
            }
            Modal::Model(st) => {
                let list_src = self.filtered_models();
                let mut st_owned = st.clone();
                let items: Vec<ListItem<'_>> = if list_src.is_empty() {
                    vec![ListItem::new(Span::styled(
                        if self.snap.models.is_empty() {
                            "  No models cached — press r to fetch"
                        } else {
                            "  No models match filter — press Esc to reset"
                        },
                        Style::default().fg(theme::TEXT_MUTED),
                    ))]
                } else {
                    list_src
                        .iter()
                        .map(|m| {
                            let active = m == &self.snap.model;
                            let tier = hyprpilot::ai::models::classify_model_tier(m);
                            let tier_color = match tier {
                                hyprpilot::ai::models::ModelTier::Free => theme::ACCENT_OK,
                                hyprpilot::ai::models::ModelTier::Fast => theme::ACCENT_PRIMARY,
                                hyprpilot::ai::models::ModelTier::Standard => theme::TEXT_PRIMARY,
                                hyprpilot::ai::models::ModelTier::Flagship => theme::ACCENT_WARM,
                            };
                            ListItem::new(Line::from(vec![
                                Span::styled(
                                    if active { " ★ " } else { "   " },
                                    Style::default().fg(theme::ACCENT_WARM),
                                ),
                                Span::styled(
                                    format!("[{:5}] ", tier.label()),
                                    Style::default().fg(tier_color).add_modifier(Modifier::DIM),
                                ),
                                Span::styled(
                                    m.clone(),
                                    Style::default().fg(tier_color).add_modifier(if active {
                                        Modifier::BOLD
                                    } else {
                                        Modifier::empty()
                                    }),
                                ),
                            ]))
                        })
                        .collect()
                };
                let title = if self.modal_filter_active || !self.modal_filter.is_empty() {
                    format!(" Select Model [/{}] ", self.modal_filter)
                } else {
                    " Select Model (/ Filter) ".to_string()
                };
                self.last_modal_rect = Some(centered_rect(72, 65, frame.area()));
                let list_rect = render_modal_list(
                    frame,
                    &title,
                    items,
                    &mut st_owned,
                    &[
                        ("j/k", "Move"),
                        ("/", "Filter"),
                        ("r", "Fetch"),
                        ("Enter", "Select"),
                        ("Esc/q", "Close"),
                    ],
                );
                *st = st_owned;
                self.last_modal_list_rect = Some(list_rect);
            }
            Modal::History(st) => {
                let list_src = self.filtered_history();
                let mut st_owned = st.clone();
                let spinner =
                    ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"][(self.tick / 2) % 10];
                let items: Vec<ListItem<'_>> = if list_src.is_empty() {
                    vec![ListItem::new(Span::styled(
                        if self.snap.history.is_empty() {
                            "  No saved conversations yet"
                        } else {
                            "  No conversations match filter"
                        },
                        Style::default().fg(theme::TEXT_MUTED),
                    ))]
                } else {
                    list_src
                        .iter()
                        .map(|c| {
                            let is_live = self.snap.active_chat_ids.contains(&c.id);
                            let is_active = self.snap.active_conversation_id == Some(c.id);
                            if is_live {
                                ListItem::new(Line::from(vec![
                                    Span::styled(
                                        format!(" {spinner} "),
                                        Style::default()
                                            .fg(theme::ACCENT_BRAND)
                                            .add_modifier(Modifier::BOLD),
                                    ),
                                    Span::styled(
                                        c.title.clone(),
                                        Style::default()
                                            .fg(theme::ACCENT_WARM)
                                            .add_modifier(Modifier::BOLD),
                                    ),
                                    Span::styled(
                                        format!("  • generating ({})", c.model),
                                        Style::default().fg(theme::ACCENT_BRAND),
                                    ),
                                ]))
                            } else {
                                ListItem::new(Line::from(vec![
                                    Span::styled(
                                        if is_active { " ● " } else { "   " },
                                        Style::default().fg(theme::ACCENT_OK),
                                    ),
                                    Span::styled(
                                        c.title.clone(),
                                        Style::default()
                                            .fg(if is_active {
                                                theme::ACCENT_OK
                                            } else {
                                                theme::TEXT_PRIMARY
                                            })
                                            .add_modifier(if is_active {
                                                Modifier::BOLD
                                            } else {
                                                Modifier::empty()
                                            }),
                                    ),
                                    Span::styled(
                                        format!("  [{}]", c.model),
                                        Style::default().fg(theme::TEXT_MUTED),
                                    ),
                                ]))
                            }
                        })
                        .collect()
                };
                let title = if self.modal_filter_active || !self.modal_filter.is_empty() {
                    format!(" Chat History [/{}] ", self.modal_filter)
                } else {
                    " Chat History (/ Filter) ".to_string()
                };
                self.last_modal_rect = Some(centered_rect(72, 65, frame.area()));
                let mut hints = vec![
                    ("j/k", "Move"),
                    ("/", "Filter"),
                    ("d", "Delete"),
                    ("Enter", "Open"),
                ];
                if self.history_search_has_more {
                    hints.push(("m", "More"));
                }
                hints.push(("Esc/q", "Close"));
                let list_rect = render_modal_list(frame, &title, items, &mut st_owned, &hints);
                *st = st_owned;
                self.last_modal_list_rect = Some(list_rect);
            }
            Modal::MarkdownPicker {
                files,
                list_state,
                path_input,
            } => {
                let area = centered_rect(76, 65, frame.area());
                self.last_modal_rect = Some(area);
                let inner = render_modal_shell(
                    frame,
                    area,
                    " Open Document (.md / .html / .pdf / .txt) ",
                    theme::BORDER_ACTIVE,
                    theme::ACCENT_PRIMARY,
                );
                if inner.height < 6 || inner.width < 20 {
                    return;
                }
                let parts = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(1),
                        Constraint::Length(1),
                        Constraint::Min(3),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ])
                    .split(inner);

                let path_box = Paragraph::new(Line::from(vec![
                    Span::styled(
                        " Path ",
                        Style::default()
                            .bg(theme::BG_BADGE_INFO)
                            .fg(theme::ACCENT_PRIMARY)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" "),
                    Span::styled(path_input.clone(), Style::default().fg(theme::TEXT_PRIMARY)),
                    Span::styled("█", Style::default().fg(theme::ACCENT_PRIMARY)),
                ]));
                frame.render_widget(path_box, parts[0]);
                frame.render_widget(
                    Paragraph::new(Line::from(Span::styled(
                        "─".repeat(parts[1].width as usize),
                        Style::default().fg(theme::RULE_SUBTLE),
                    ))),
                    parts[1],
                );

                let items: Vec<ListItem<'_>> = if files.is_empty() {
                    vec![ListItem::new(Span::styled(
                        "  No previewable files in working directory — type a path above",
                        Style::default().fg(theme::TEXT_MUTED),
                    ))]
                } else {
                    files
                        .iter()
                        .map(|f| {
                            ListItem::new(Line::from(vec![
                                Span::styled("   ", Style::default()),
                                Span::styled(f.clone(), Style::default().fg(theme::ACCENT_WARM)),
                            ]))
                        })
                        .collect()
                };
                self.last_modal_list_rect = Some(parts[2]);
                let list = List::new(items).highlight_style(
                    Style::default()
                        .bg(theme::BG_SELECT)
                        .fg(theme::TEXT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                );
                frame.render_stateful_widget(list, parts[2], list_state);
                render_inner_scrollbar(
                    frame,
                    parts[2],
                    files.len(),
                    parts[2].height as usize,
                    list_state.selected().unwrap_or(0),
                    theme::SCROLL_THUMB,
                );
                render_modal_footer(
                    frame,
                    parts[3],
                    parts[4],
                    &[("Enter", "Open"), ("j/k", "Select"), ("Esc", "Cancel")],
                );
            }
            Modal::HoloGraph {
                selected,
                domain_filter,
                output_scroll,
                snapshot_nodes,
                model,
            } => {
                const FILTERS: [Option<&str>; 6] = [
                    None,
                    Some("sys"),
                    Some("ssh"),
                    Some("web"),
                    Some("fs"),
                    Some("diff"),
                ];
                let live_active = self.snap.streaming && !self.snap.tool_trace.is_empty();
                let all_nodes = if live_active {
                    self.snap.tool_trace.clone()
                } else {
                    snapshot_nodes.clone()
                };
                let filter_opt = FILTERS[*domain_filter % FILTERS.len()];
                let filter_lbl = filter_opt.unwrap_or("all").to_ascii_uppercase();
                let visible_nodes: Vec<hyprpilot::agent::ToolTraceNode> = all_nodes
                    .iter()
                    .filter(|n| {
                        filter_opt.is_none_or(|f| {
                            hyprpilot::agent::effective_domain(n).eq_ignore_ascii_case(f)
                        })
                    })
                    .cloned()
                    .collect();
                let sel_clamped = (*selected).min(visible_nodes.len());

                let area = centered_rect(90, 84, frame.area());
                self.last_modal_rect = Some(area);
                let title = format!(
                    " ✦ TACTICAL HOLOTABLE [{}] · FILTER: {} · {} OPS ",
                    if live_active { "LIVE" } else { "ARCHIVE" },
                    filter_lbl,
                    visible_nodes.len()
                );
                let inner = render_modal_shell(
                    frame,
                    area,
                    &title,
                    Color::Rgb(77, 217, 255),
                    Color::Rgb(143, 228, 255),
                );
                if inner.height < 8 || inner.width < 32 {
                    return;
                }
                let rows = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Min(6),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ])
                    .split(inner);

                let panes = if rows[0].width >= 92 {
                    Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
                        .split(rows[0])
                } else {
                    Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([Constraint::Percentage(52), Constraint::Percentage(48)])
                        .split(rows[0])
                };

                // Group visible nodes by reasoning turn for Braille tactical topology
                let mut turn_groups: std::collections::BTreeMap<
                    usize,
                    Vec<(usize, hyprpilot::agent::ToolTraceNode)>,
                > = std::collections::BTreeMap::new();
                for (vidx, node) in visible_nodes.iter().enumerate() {
                    turn_groups
                        .entry(node.turn.max(1))
                        .or_default()
                        .push((vidx + 1, node.clone()));
                }
                let tick = self.tick;
                let phase = ((tick % 40) as f64) / 40.0;
                let mut node_coords: Vec<(usize, f64, f64, hyprpilot::agent::ToolTraceNode)> =
                    Vec::new();
                let num_cols = turn_groups.len().max(1);
                for (col_idx, (_, group)) in turn_groups.into_iter().enumerate() {
                    let cx = if num_cols == 1 {
                        54.0
                    } else {
                        32.0 + (col_idx as f64 / (num_cols - 1) as f64) * 40.0
                    };
                    let n_in_col = group.len();
                    for (slot, (vnum, node)) in group.into_iter().enumerate() {
                        let cy = 16.0
                            + ((slot as f64 + 0.5) / n_in_col as f64) * 68.0;
                        node_coords.push((vnum, cx, cy, node));
                    }
                }
                node_coords.sort_by_key(|item| item.0);

                let core_xy = (13.0, 50.0);
                let holo_canvas = Canvas::default()
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .border_style(Style::default().fg(Color::Rgb(42, 92, 128)))
                            .title(" ◈ HOLOGRAPHIC TOPOLOGY ")
                            .style(Style::default().bg(Color::Rgb(7, 13, 24))),
                    )
                    .background_color(Color::Rgb(7, 13, 24))
                    .marker(Marker::Braille)
                    .x_bounds([0.0, 100.0])
                    .y_bounds([0.0, 100.0])
                    .paint(|ctx| {
                        // Outer HUD corner frames
                        let hud_c = Color::Rgb(56, 138, 178);
                        ctx.draw(&CanvasLine {
                            x1: 3.0,
                            y1: 94.0,
                            x2: 12.0,
                            y2: 94.0,
                            color: hud_c,
                        });
                        ctx.draw(&CanvasLine {
                            x1: 3.0,
                            y1: 94.0,
                            x2: 3.0,
                            y2: 85.0,
                            color: hud_c,
                        });
                        ctx.draw(&CanvasLine {
                            x1: 88.0,
                            y1: 6.0,
                            x2: 97.0,
                            y2: 6.0,
                            color: hud_c,
                        });
                        ctx.draw(&CanvasLine {
                            x1: 97.0,
                            y1: 6.0,
                            x2: 97.0,
                            y2: 15.0,
                            color: hud_c,
                        });

                        // Conduits & traveling photon packets
                        let mut prev_turn_pts: Vec<(f64, f64)> = vec![core_xy];
                        let mut by_t: std::collections::BTreeMap<
                            usize,
                            Vec<(usize, f64, f64, &hyprpilot::agent::ToolTraceNode)>,
                        > = std::collections::BTreeMap::new();
                        for (vnum, x, y, n) in &node_coords {
                            by_t.entry(n.turn.max(1))
                                .or_default()
                                .push((*vnum, *x, *y, n));
                        }
                        for (_t, grp) in by_t {
                            let mut next_prev = Vec::new();
                            for &(_vn, nx, ny, node) in &grp {
                                let dom = hyprpilot::agent::effective_domain(node);
                                let d_col = match dom {
                                    "ssh" => Color::Rgb(196, 148, 232),
                                    "web" => Color::Rgb(56, 217, 192),
                                    "fs" => Color::Rgb(232, 186, 98),
                                    "diff" => Color::Rgb(118, 208, 152),
                                    _ => Color::Rgb(77, 217, 255),
                                };
                                for &(px, py) in &prev_turn_pts {
                                    ctx.draw(&CanvasLine {
                                        x1: px,
                                        y1: py,
                                        x2: nx,
                                        y2: ny,
                                        color: d_col,
                                    });
                                    if live_active
                                        || hyprpilot::agent::is_trace_node_active(&node.status)
                                    {
                                        let pkt_x = px + (nx - px) * phase;
                                        let pkt_y = py + (ny - py) * phase;
                                        ctx.draw(&Points {
                                            coords: &[(pkt_x, pkt_y)],
                                            color: Color::Rgb(236, 248, 255),
                                        });
                                    }
                                }
                                next_prev.push((nx, ny));
                            }
                            prev_turn_pts = next_prev;
                        }

                        // Pulsing radar ring on selected/active target
                        let (pulse_x, pulse_y, pulse_col) = if sel_clamped == 0 {
                            (core_xy.0, core_xy.1, Color::Rgb(105, 190, 225))
                        } else if let Some((_, x, y, n)) = node_coords.get(sel_clamped - 1) {
                            let c = match hyprpilot::agent::effective_domain(n) {
                                "ssh" => Color::Rgb(196, 148, 232),
                                "web" => Color::Rgb(56, 217, 192),
                                "fs" => Color::Rgb(232, 186, 98),
                                "diff" => Color::Rgb(118, 208, 152),
                                _ => Color::Rgb(77, 217, 255),
                            };
                            (*x, *y, c)
                        } else {
                            (core_xy.0, core_xy.1, Color::Rgb(105, 190, 225))
                        };
                        let radar_r = 6.5 + (phase * 7.0);
                        ctx.draw(&CanvasCircle {
                            x: pulse_x,
                            y: pulse_y,
                            radius: radar_r,
                            color: pulse_col,
                        });

                        // AI CORE diamond + label
                        let core_r = 5.5;
                        for (ax, ay, bx, by) in [
                            (core_xy.0, core_xy.1 + core_r, core_xy.0 + core_r, core_xy.1),
                            (core_xy.0 + core_r, core_xy.1, core_xy.0, core_xy.1 - core_r),
                            (core_xy.0, core_xy.1 - core_r, core_xy.0 - core_r, core_xy.1),
                            (core_xy.0 - core_r, core_xy.1, core_xy.0, core_xy.1 + core_r),
                        ] {
                            ctx.draw(&CanvasLine {
                                x1: ax,
                                y1: ay,
                                x2: bx,
                                y2: by,
                                color: if sel_clamped == 0 {
                                    Color::Rgb(236, 248, 255)
                                } else {
                                    Color::Rgb(105, 190, 225)
                                },
                            });
                        }
                        let core_lbl = if sel_clamped == 0 {
                            "[AI CORE]"
                        } else {
                            "AI CORE"
                        };
                        ctx.print(
                            core_xy.0 - 5.0,
                            core_xy.1 - 10.0,
                            Span::styled(
                                core_lbl,
                                Style::default()
                                    .fg(Color::Rgb(143, 228, 255))
                                    .add_modifier(Modifier::BOLD),
                            ),
                        );

                        // Tool emitter nodes
                        for (vnum, nx, ny, node) in &node_coords {
                            let dom = hyprpilot::agent::effective_domain(node);
                            let d_col = match dom {
                                "ssh" => Color::Rgb(196, 148, 232),
                                "web" => Color::Rgb(56, 217, 192),
                                "fs" => Color::Rgb(232, 186, 98),
                                "diff" => Color::Rgb(118, 208, 152),
                                _ => Color::Rgb(77, 217, 255),
                            };
                            let is_sel = *vnum == sel_clamped;
                            let r = if is_sel { 5.2 } else { 4.0 };
                            let ring_col = if is_sel {
                                Color::Rgb(236, 248, 255)
                            } else {
                                d_col
                            };
                            for (ax, ay, bx, by) in [
                                (*nx, *ny + r, *nx + r, *ny),
                                (*nx + r, *ny, *nx, *ny - r),
                                (*nx, *ny - r, *nx - r, *ny),
                                (*nx - r, *ny, *nx, *ny + r),
                            ] {
                                ctx.draw(&CanvasLine {
                                    x1: ax,
                                    y1: ay,
                                    x2: bx,
                                    y2: by,
                                    color: ring_col,
                                });
                            }
                            let tag = if is_sel {
                                format!("[{:02} {}]", node.step, truncate_ellipsis(&node.tool, 10))
                            } else {
                                format!("{:02} {}", node.step, truncate_ellipsis(&node.tool, 10))
                            };
                            ctx.print(
                                (nx - 6.0).clamp(4.0, 74.0),
                                (ny + 6.5).clamp(6.0, 92.0),
                                Span::styled(
                                    tag,
                                    Style::default().fg(d_col).add_modifier(if is_sel {
                                        Modifier::BOLD
                                    } else {
                                        Modifier::empty()
                                    }),
                                ),
                            );
                        }
                    });
                frame.render_widget(holo_canvas, panes[0]);

                // Engineering Telemetry Inspector pane
                let insp_block = Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(Color::Rgb(58, 92, 128)))
                    .title(" ✦ TELEMETRY INSPECTOR ")
                    .style(Style::default().bg(theme::BG_MODAL));
                let insp_inner = insp_block.inner(panes[1]);
                frame.render_widget(insp_block, panes[1]);

                let mut insp_lines: Vec<Line<'static>> = Vec::new();
                if sel_clamped == 0 || visible_nodes.is_empty() {
                    let total_ms: u64 = all_nodes.iter().filter_map(|n| n.duration_ms).sum();
                    let ok_cnt = all_nodes.iter().filter(|n| n.status == "ok").count();
                    let turns = all_nodes.iter().map(|n| n.turn.max(1)).max().unwrap_or(0);
                    insp_lines.push(Line::from(Span::styled(
                        "AI CORE · MISSION OVERVIEW",
                        Style::default()
                            .fg(Color::Rgb(143, 228, 255))
                            .add_modifier(Modifier::BOLD),
                    )));
                    insp_lines.push(Line::from(Span::styled(
                        format!("Model:       {}", if model.is_empty() { "active" } else { model }),
                        Style::default().fg(theme::TEXT_PRIMARY),
                    )));
                    insp_lines.push(Line::from(Span::styled(
                        format!("Operations:  {ok_cnt}/{} succeeded ({turns} turns)", all_nodes.len()),
                        Style::default().fg(theme::ACCENT_OK),
                    )));
                    insp_lines.push(Line::from(Span::styled(
                        format!("Tool Time:   {total_ms}ms total"),
                        Style::default().fg(theme::ACCENT_WARM),
                    )));
                    insp_lines.push(Line::from(Span::styled(
                        format!("Filter:      {filter_lbl} ({} visible)", visible_nodes.len()),
                        Style::default().fg(theme::TEXT_SECONDARY),
                    )));
                    insp_lines.push(Line::raw(""));
                    insp_lines.push(Line::from(Span::styled(
                        "Press → or l / j to step into emitter nodes 01..N.",
                        Style::default().fg(theme::TEXT_MUTED),
                    )));
                } else if let Some(node) = visible_nodes.get(sel_clamped - 1) {
                    let dom = hyprpilot::agent::effective_domain(node).to_ascii_uppercase();
                    let dur = node
                        .duration_ms
                        .map(|ms| format!("{ms}ms"))
                        .unwrap_or_else(|| "live".into());
                    insp_lines.push(Line::from(vec![
                        Span::styled(
                            format!("STEP {:02} ", node.step),
                            Style::default()
                                .fg(Color::Rgb(77, 217, 255))
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            node.tool.clone(),
                            Style::default()
                                .fg(theme::TEXT_PRIMARY)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(
                            format!("  [{dom}] · {} · {dur}", node.status.to_ascii_uppercase()),
                            Style::default().fg(theme::ACCENT_WARM),
                        ),
                    ]));
                    if !node.risk.is_empty() || !node.target.is_empty() {
                        insp_lines.push(Line::from(Span::styled(
                            format!(
                                "Risk: {}   Target: {}",
                                if node.risk.is_empty() { "auto" } else { &node.risk },
                                if node.target.is_empty() { "localhost" } else { &node.target }
                            ),
                            Style::default().fg(theme::TEXT_SECONDARY),
                        )));
                    }
                    insp_lines.push(Line::raw(""));
                    insp_lines.push(Line::from(Span::styled(
                        "INTENT",
                        Style::default()
                            .fg(Color::Rgb(105, 190, 225))
                            .add_modifier(Modifier::BOLD),
                    )));
                    insp_lines.push(Line::from(Span::styled(
                        node.purpose.clone(),
                        Style::default().fg(theme::TEXT_PRIMARY),
                    )));
                    insp_lines.push(Line::raw(""));
                    insp_lines.push(Line::from(Span::styled(
                        "INVOCATION",
                        Style::default()
                            .fg(Color::Rgb(105, 190, 225))
                            .add_modifier(Modifier::BOLD),
                    )));
                    insp_lines.push(Line::from(Span::styled(
                        format!("$ {}", node.summary),
                        Style::default().fg(Color::Rgb(150, 215, 245)),
                    )));
                    if !node.args_preview.trim().is_empty() {
                        insp_lines.push(Line::raw(""));
                        insp_lines.push(Line::from(Span::styled(
                            "ARGUMENTS",
                            Style::default()
                                .fg(Color::Rgb(105, 190, 225))
                                .add_modifier(Modifier::BOLD),
                        )));
                        for l in node.args_preview.lines() {
                            insp_lines.push(Line::from(Span::styled(
                                l.to_string(),
                                Style::default().fg(theme::TEXT_SECONDARY),
                            )));
                        }
                    }
                    if !node.output_preview.trim().is_empty() {
                        insp_lines.push(Line::raw(""));
                        let cap = if node.truncated { " · TRUNCATED" } else { "" };
                        insp_lines.push(Line::from(Span::styled(
                            format!("OUTPUT TELEMETRY ({} B{cap})", node.output_bytes),
                            Style::default()
                                .fg(Color::Rgb(105, 190, 225))
                                .add_modifier(Modifier::BOLD),
                        )));
                        for l in node.output_preview.lines() {
                            insp_lines.push(Line::from(Span::styled(
                                l.to_string(),
                                Style::default().fg(theme::TEXT_PRIMARY),
                            )));
                        }
                    }
                }

                let insp_w = insp_inner.width.saturating_sub(2).max(16) as usize;
                let wrapped_insp = prewrap_lines(insp_lines, insp_w);
                let total_insp = wrapped_insp.len();
                self.modal_max_scroll = u16::try_from(total_insp)
                    .unwrap_or(u16::MAX)
                    .saturating_sub(insp_inner.height);
                let scroll_y = (*output_scroll).min(self.modal_max_scroll);
                let insp_para = Paragraph::new(wrapped_insp)
                    .wrap(Wrap { trim: false })
                    .scroll((scroll_y, 0));
                frame.render_widget(insp_para, insp_inner);
                render_inner_scrollbar(
                    frame,
                    insp_inner,
                    total_insp,
                    insp_inner.height as usize,
                    scroll_y as usize,
                    Color::Rgb(77, 217, 255),
                );

                render_modal_footer(
                    frame,
                    rows[1],
                    rows[2],
                    &[
                        ("←/→", "Node"),
                        ("↑/↓", "Scroll"),
                        ("f", "Filter"),
                        ("c", "Copy Cmd"),
                        ("y", "Copy Out"),
                        ("Esc", "Close"),
                    ],
                );
            }
            Modal::ModelSpecs { scroll } => {
                let area = centered_rect(76, 76, frame.area());
                self.last_modal_rect = Some(area);
                let inner = render_modal_shell(
                    frame,
                    area,
                    " Model & Session Specifications ",
                    theme::BORDER_ACTIVE,
                    theme::ACCENT_PRIMARY,
                );
                if inner.height < 6 || inner.width < 24 {
                    return;
                }
                let parts = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Min(4),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ])
                    .split(inner);

                let (ctx_win, tier, api_proto) =
                    infer_model_specs(&self.snap.model, &self.snap.provider_kind);
                let mut total_in = 0u64;
                let mut total_out = 0u64;
                let mut total_tok = 0u64;
                let mut total_ms = 0u64;
                let mut stat_count = 0u64;
                for m in &self.snap.messages {
                    if let Some(ref st) = m.stats {
                        total_in += st.input_tokens.unwrap_or(0);
                        total_out += st.output_tokens.unwrap_or(0);
                        total_tok += st.total_tokens.unwrap_or(
                            st.input_tokens.unwrap_or(0) + st.output_tokens.unwrap_or(0),
                        );
                        total_ms += st.duration_ms;
                        stat_count += 1;
                    }
                }
                let avg_s = if stat_count > 0 {
                    format!("{:.2}s", (total_ms as f64 / stat_count as f64) / 1000.0)
                } else {
                    "—".into()
                };

                let val_max = parts[0].width.saturating_sub(23).max(10) as usize;
                let kv = |k: &'static str, v: String, c: Color| {
                    Line::from(vec![
                        Span::styled(
                            format!("  {k:<18} "),
                            Style::default().fg(theme::TEXT_MUTED),
                        ),
                        Span::styled(
                            truncate_ellipsis(&v, val_max),
                            Style::default().fg(c).add_modifier(Modifier::BOLD),
                        ),
                    ])
                };
                let rule_line = Line::from(Span::styled(
                    format!(
                        "  {}",
                        "─".repeat(parts[0].width.saturating_sub(4) as usize)
                    ),
                    Style::default().fg(theme::RULE_SUBTLE),
                ));
                let spec_lines = vec![
                    Line::from(Span::styled(
                        "  Active Model & Provider",
                        Style::default()
                            .fg(theme::ACCENT_PRIMARY)
                            .add_modifier(Modifier::BOLD),
                    )),
                    rule_line.clone(),
                    kv(
                        "Provider",
                        self.snap.provider_name.clone(),
                        theme::ACCENT_PRIMARY,
                    ),
                    kv("Model ID", self.snap.model.clone(), theme::ACCENT_WARM),
                    kv("Context Window", ctx_win.to_string(), theme::ACCENT_OK),
                    kv(
                        "Speed / Cost Tier",
                        tier.to_string(),
                        theme::ACCENT_SECONDARY,
                    ),
                    kv("API Protocol", api_proto.to_string(), theme::TEXT_PRIMARY),
                    kv(
                        "Auth Mode",
                        self.snap.provider_auth.clone(),
                        theme::TEXT_SECONDARY,
                    ),
                    kv(
                        "Endpoint URL",
                        self.snap.provider_base_url.clone(),
                        theme::TEXT_SECONDARY,
                    ),
                    kv(
                        "Cached Models",
                        format!("{} available", self.snap.models.len()),
                        theme::ACCENT_WARM,
                    ),
                    Line::from(""),
                    Line::from(Span::styled(
                        "  Current Session Telemetry",
                        Style::default()
                            .fg(theme::ACCENT_OK)
                            .add_modifier(Modifier::BOLD),
                    )),
                    rule_line,
                    kv(
                        "Messages",
                        format!("{}", self.snap.messages.len()),
                        theme::TEXT_PRIMARY,
                    ),
                    kv("Input Tokens", format!("{total_in}"), theme::ACCENT_PRIMARY),
                    kv("Output Tokens", format!("{total_out}"), theme::ACCENT_OK),
                    kv("Total Tokens", format!("{total_tok}"), theme::ACCENT_WARM),
                    kv("Avg Latency", avg_s, theme::ACCENT_SECONDARY),
                ];

                let spec_total = spec_lines.len();
                self.modal_max_scroll = u16::try_from(spec_total)
                    .unwrap_or(u16::MAX)
                    .saturating_sub(parts[0].height);
                *scroll = (*scroll).min(self.modal_max_scroll);
                let p = Paragraph::new(spec_lines).scroll((*scroll, 0));
                frame.render_widget(p, parts[0]);
                render_inner_scrollbar(
                    frame,
                    parts[0],
                    spec_total,
                    parts[0].height as usize,
                    *scroll as usize,
                    theme::SCROLL_THUMB,
                );
                render_modal_footer(
                    frame,
                    parts[1],
                    parts[2],
                    &[
                        ("m", "Switch Model"),
                        ("p", "Provider"),
                        ("r", "Refresh"),
                        ("Esc/q", "Close"),
                    ],
                );
            }
            Modal::PreviewFull {
                title,
                lines,
                scroll,
                ..
            } => {
                let area = centered_rect(90, 88, frame.area());
                self.last_modal_rect = Some(area);
                let inner = render_modal_shell(
                    frame,
                    area,
                    &format!(" {title} — Preview "),
                    theme::ACCENT_OK,
                    theme::ACCENT_OK,
                );
                if inner.height < 6 || inner.width < 20 {
                    return;
                }
                let parts = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(1),
                        Constraint::Length(1),
                        Constraint::Min(4),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ])
                    .split(inner);

                let copy_pill_lbl = " Copy All (y) ";
                self.preview_full_copy_rect = Some(Rect {
                    x: parts[0].x,
                    y: parts[0].y,
                    width: copy_pill_lbl.chars().count() as u16,
                    height: 1,
                });
                let top_bar = Paragraph::new(Line::from(vec![
                    Span::styled(
                        copy_pill_lbl,
                        Style::default()
                            .bg(theme::BG_COPY_PILL)
                            .fg(theme::ACCENT_OK)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" "),
                    Span::styled(
                        format!(" {} lines ", lines.len()),
                        Style::default()
                            .bg(theme::BG_BADGE_INFO)
                            .fg(theme::ACCENT_PRIMARY),
                    ),
                    Span::styled(
                        "  Use j/k or mouse wheel to scroll",
                        Style::default().fg(theme::TEXT_MUTED),
                    ),
                ]));
                frame.render_widget(top_bar, parts[0]);
                frame.render_widget(
                    Paragraph::new(Line::from(Span::styled(
                        "─".repeat(parts[1].width as usize),
                        Style::default().fg(theme::RULE_SUBTLE),
                    ))),
                    parts[1],
                );

                let lines = prewrap_lines(lines.clone(), parts[2].width.saturating_sub(1) as usize);
                let total_pv = lines.len();
                self.modal_max_scroll = u16::try_from(total_pv)
                    .unwrap_or(u16::MAX)
                    .saturating_sub(parts[2].height);
                *scroll = (*scroll).min(self.modal_max_scroll);
                let viewer = Paragraph::new(lines.clone())
                    .wrap(Wrap { trim: false })
                    .scroll((*scroll, 0));
                frame.render_widget(viewer, parts[2]);
                render_inner_scrollbar(
                    frame,
                    parts[2],
                    total_pv,
                    parts[2].height as usize,
                    *scroll as usize,
                    theme::ACCENT_OK,
                );
                render_modal_footer(
                    frame,
                    parts[3],
                    parts[4],
                    &[
                        ("y", "Copy All"),
                        ("j/k", "Scroll"),
                        ("PgUp/Dn", "Page"),
                        ("Esc/q", "Close"),
                    ],
                );
            }
            Modal::MarkdownViewer {
                title,
                lines,
                scroll,
            } => {
                let area = centered_rect(92, 88, frame.area());
                self.last_modal_rect = Some(area);
                let inner = render_modal_shell(
                    frame,
                    area,
                    &format!(" {title} "),
                    theme::BORDER_ACTIVE,
                    theme::ACCENT_PRIMARY,
                );
                if inner.height < 5 || inner.width < 20 {
                    return;
                }
                let parts = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Min(3),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ])
                    .split(inner);
                let lines = prewrap_lines(lines.clone(), parts[0].width.saturating_sub(1) as usize);
                let total_mv = lines.len();
                self.modal_max_scroll = u16::try_from(total_mv)
                    .unwrap_or(u16::MAX)
                    .saturating_sub(parts[0].height);
                *scroll = (*scroll).min(self.modal_max_scroll);
                let viewer = Paragraph::new(lines.clone())
                    .wrap(Wrap { trim: false })
                    .scroll((*scroll, 0));
                frame.render_widget(viewer, parts[0]);
                render_inner_scrollbar(
                    frame,
                    parts[0],
                    total_mv,
                    parts[0].height as usize,
                    *scroll as usize,
                    theme::SCROLL_THUMB,
                );
                render_modal_footer(
                    frame,
                    parts[1],
                    parts[2],
                    &[("j/k", "Scroll"), ("PgUp/Dn", "Page"), ("Esc/q", "Close")],
                );
            }
            Modal::EditPicker {
                prompts,
                list_state,
            } => {
                let area = centered_rect(76, 65, frame.area());
                self.last_modal_rect = Some(area);
                let inner = render_modal_shell(
                    frame,
                    area,
                    " Edit & Branch Prompt ",
                    theme::BORDER_ACTIVE,
                    theme::ACCENT_PRIMARY,
                );
                if inner.height < 5 || inner.width < 24 {
                    return;
                }
                let parts = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Min(3),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ])
                    .split(inner);

                let max_w = parts[0].width.saturating_sub(10).max(10) as usize;
                let items: Vec<ListItem<'_>> = prompts
                    .iter()
                    .map(|(num, text)| {
                        let single = text.replace('\n', " ");
                        ListItem::new(Line::from(vec![
                            Span::styled(
                                format!(" [{num}] "),
                                Style::default()
                                    .fg(theme::ACCENT_PRIMARY)
                                    .add_modifier(Modifier::BOLD),
                            ),
                            Span::styled(
                                truncate_ellipsis(&single, max_w),
                                Style::default().fg(theme::TEXT_PRIMARY),
                            ),
                        ]))
                    })
                    .collect();

                self.last_modal_list_rect = Some(parts[0]);
                let list = List::new(items).highlight_style(
                    Style::default()
                        .bg(theme::BG_SELECT)
                        .fg(theme::TEXT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                );
                frame.render_stateful_widget(list, parts[0], list_state);
                render_inner_scrollbar(
                    frame,
                    parts[0],
                    prompts.len(),
                    parts[0].height as usize,
                    list_state.selected().unwrap_or(0),
                    theme::SCROLL_THUMB,
                );
                render_modal_footer(
                    frame,
                    parts[1],
                    parts[2],
                    &[
                        ("↑/↓", "Select"),
                        ("1-9", "Quick pick"),
                        ("Enter", "Edit & branch"),
                        ("Esc", "Cancel"),
                    ],
                );
            }
            Modal::Update { state, scroll } => {
                let area = centered_rect(82, 78, frame.area());
                self.last_modal_rect = Some(area);
                let title_str = match state {
                    UpdateModalState::Available(info) if info.skipped_releases.len() > 1 => {
                        format!(
                            " What's New: v{} → {} ({} releases) ",
                            info.current_version,
                            info.tag_name,
                            info.skipped_releases.len()
                        )
                    }
                    UpdateModalState::Available(info) => {
                        format!(" What's New in {} ", info.tag_name)
                    }
                    _ => " HyprPilot Updater ".to_string(),
                };
                let inner = render_modal_shell(
                    frame,
                    area,
                    &title_str,
                    theme::BORDER_ACTIVE,
                    theme::ACCENT_BRAND,
                );
                if inner.height < 5 || inner.width < 28 {
                    return;
                }
                let parts = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Min(3),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ])
                    .split(inner);

                let body_w = parts[0].width.saturating_sub(2).max(24) as usize;
                let (body_lines, footer_hints): (Vec<Line<'static>>, &[(&str, &str)]) = match state
                {
                    UpdateModalState::Checking => (
                        vec![
                            Line::from(""),
                            Line::from(Span::styled(
                                format!("  Current version: v{}", hyprpilot::APP_VERSION),
                                Style::default().fg(theme::TEXT_SECONDARY),
                            )),
                            Line::from(Span::styled(
                                "  Checking GitHub Releases & changelog history...",
                                Style::default()
                                    .fg(theme::ACCENT_PRIMARY)
                                    .add_modifier(Modifier::BOLD),
                            )),
                        ],
                        &[("Esc", "Close")],
                    ),
                    UpdateModalState::UpToDate { current, latest } => (
                        vec![
                            Line::from(""),
                            Line::from(Span::styled(
                                format!(
                                    "  ✓ HyprPilot v{current} is up to date (latest: v{latest})."
                                ),
                                Style::default()
                                    .fg(theme::ACCENT_OK)
                                    .add_modifier(Modifier::BOLD),
                            )),
                        ],
                        &[("c", "Re-check"), ("Esc", "Close")],
                    ),
                    UpdateModalState::Available(info) => {
                        let mut ls = vec![
                            Line::from(vec![
                                Span::styled("  Current: ", Style::default().fg(theme::TEXT_MUTED)),
                                Span::styled(
                                    format!("v{}", info.current_version),
                                    Style::default().fg(theme::TEXT_SECONDARY),
                                ),
                                Span::styled(
                                    "   →   Latest: ",
                                    Style::default().fg(theme::TEXT_MUTED),
                                ),
                                Span::styled(
                                    info.tag_name.clone(),
                                    Style::default()
                                        .fg(theme::ACCENT_OK)
                                        .add_modifier(Modifier::BOLD),
                                ),
                            ]),
                            Line::from(Span::styled(
                                format!("  Release: {}", info.release_url),
                                Style::default().fg(theme::ACCENT_PRIMARY),
                            )),
                            Line::from(""),
                        ];
                        let notes_md = if !info.cumulative_changelog.trim().is_empty() {
                            info.cumulative_changelog.as_str()
                        } else {
                            info.release_notes.as_str()
                        };
                        if !notes_md.trim().is_empty() {
                            let rendered = hyprpilot::markdown::render_markdown_lines(
                                notes_md,
                                Some(Span::raw("  ")),
                                body_w,
                            );
                            ls.extend(rendered);
                        }
                        (
                            prewrap_lines(ls, body_w),
                            &[
                                ("Enter/y", "Install"),
                                ("j/k", "Scroll"),
                                ("c", "Re-check"),
                                ("Esc", "Cancel"),
                            ],
                        )
                    }
                    UpdateModalState::Installing { version, progress } => (
                        vec![
                            Line::from(""),
                            Line::from(Span::styled(
                                format!("  Updating HyprPilot to v{version}..."),
                                Style::default()
                                    .fg(theme::ACCENT_BRAND)
                                    .add_modifier(Modifier::BOLD),
                            )),
                            Line::from(""),
                            Line::from(Span::styled(
                                format!("  {progress}"),
                                Style::default().fg(theme::ACCENT_PRIMARY),
                            )),
                        ],
                        &[("Esc", "Hide (continues in background)")],
                    ),
                    UpdateModalState::Installed {
                        version,
                        install_dir,
                        ..
                    } => (
                        vec![
                            Line::from(""),
                            Line::from(Span::styled(
                                format!("  ✓ Installed HyprPilot v{version}!"),
                                Style::default()
                                    .fg(theme::ACCENT_OK)
                                    .add_modifier(Modifier::BOLD),
                            )),
                            Line::from(Span::styled(
                                format!("  Location: {install_dir}"),
                                Style::default().fg(theme::TEXT_SECONDARY),
                            )),
                            Line::from(""),
                            Line::from(Span::styled(
                                "  Press 'r' or Enter to restart the TUI into the new version now.",
                                Style::default().fg(theme::TEXT_PRIMARY),
                            )),
                        ],
                        &[("r / Enter", "Restart TUI"), ("Esc", "Close")],
                    ),
                    UpdateModalState::Error(err) => (
                        vec![
                            Line::from(""),
                            Line::from(Span::styled(
                                "  ✗ Update failed:",
                                Style::default()
                                    .fg(theme::BORDER_WARN)
                                    .add_modifier(Modifier::BOLD),
                            )),
                            Line::from(Span::styled(
                                format!("  {err}"),
                                Style::default().fg(theme::TEXT_SECONDARY),
                            )),
                        ],
                        &[("c", "Retry Check"), ("Esc", "Close")],
                    ),
                };

                let total_rows = body_lines.len();
                self.modal_max_scroll = u16::try_from(total_rows)
                    .unwrap_or(u16::MAX)
                    .saturating_sub(parts[0].height);
                *scroll = (*scroll).min(self.modal_max_scroll);
                frame.render_widget(Paragraph::new(body_lines).scroll((*scroll, 0)), parts[0]);
                render_inner_scrollbar(
                    frame,
                    parts[0],
                    total_rows,
                    parts[0].height as usize,
                    *scroll as usize,
                    theme::SCROLL_THUMB,
                );
                render_modal_footer(frame, parts[1], parts[2], footer_hints);
            }
            Modal::ApiKeys {
                list_state,
                entries,
                editing,
                input,
                reveal,
                status,
            } => {
                let area = centered_rect(78, 72, frame.area());
                self.last_modal_rect = Some(area);
                let inner = render_modal_shell(
                    frame,
                    area,
                    " API Keys & Provider Credentials (:keys) ",
                    theme::BORDER_ACTIVE,
                    theme::ACCENT_BRAND,
                );
                if inner.height < 8 || inner.width < 34 {
                    return;
                }
                let cfg_path = hyprpilot::storage::config::config_path();
                let parts = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(2), // storage path info
                        Constraint::Min(4),    // provider list
                        Constraint::Length(3), // editor / status box
                        Constraint::Length(1), // divider
                        Constraint::Length(1), // footer
                    ])
                    .split(inner);

                let path_para = Paragraph::new(vec![
                    Line::from(vec![
                        Span::styled("  Stored in: ", Style::default().fg(theme::TEXT_MUTED)),
                        Span::styled(
                            cfg_path.display().to_string(),
                            Style::default().fg(theme::ACCENT_PRIMARY),
                        ),
                    ]),
                    Line::from(Span::styled(
                        "  Shared between GUI & TUI (permissions 0600 on Unix).",
                        Style::default().fg(theme::TEXT_MUTED),
                    )),
                ]);
                frame.render_widget(path_para, parts[0]);

                let items: Vec<ListItem<'_>> = entries
                    .iter()
                    .map(|(id, name, req, masked)| {
                        let active = id == &self.snap.provider_id;
                        let (badge, badge_color, name_color) = if !*req {
                            (
                                "○ Local (no key needed)".to_string(),
                                theme::ACCENT_PRIMARY,
                                theme::TEXT_PRIMARY,
                            )
                        } else if !masked.is_empty() {
                            (format!("✓ {masked}"), theme::ACCENT_OK, theme::TEXT_PRIMARY)
                        } else {
                            (
                                "✗ No API key".to_string(),
                                theme::TEXT_MUTED,
                                theme::TEXT_MUTED,
                            )
                        };
                        ListItem::new(Line::from(vec![
                            Span::styled(
                                if active { " ● " } else { "   " },
                                Style::default().fg(if active {
                                    theme::ACCENT_OK
                                } else {
                                    theme::TEXT_MUTED
                                }),
                            ),
                            Span::styled(
                                format!("{name:<22}"),
                                Style::default().fg(name_color).add_modifier(Modifier::BOLD),
                            ),
                            Span::styled("  ", Style::default()),
                            Span::styled(badge, Style::default().fg(badge_color)),
                        ]))
                    })
                    .collect();

                let list = List::new(items)
                    .highlight_style(
                        Style::default()
                            .bg(theme::BG_SELECT)
                            .add_modifier(Modifier::BOLD),
                    )
                    .highlight_symbol("▸ ");
                frame.render_stateful_widget(list, parts[1], list_state);
                self.last_modal_list_rect = Some(parts[1]);

                let editor_block = Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(if *editing {
                        theme::ACCENT_BRAND
                    } else {
                        theme::BORDER_IDLE
                    }))
                    .title(if *editing {
                        if *reveal {
                            " Enter API Key (visible — Tab to mask) "
                        } else {
                            " Enter API Key (masked — Tab to reveal) "
                        }
                    } else {
                        " Status "
                    });
                let editor_text = if *editing {
                    let display = if *reveal {
                        input.clone()
                    } else {
                        "•".repeat(input.chars().count())
                    };
                    Line::from(vec![
                        Span::styled(" ", Style::default()),
                        Span::styled(display, Style::default().fg(theme::TEXT_PRIMARY)),
                        Span::styled("▎", Style::default().fg(theme::ACCENT_BRAND)),
                    ])
                } else {
                    Line::from(Span::styled(
                        format!(
                            " {}",
                            status
                                .as_deref()
                                .unwrap_or("Select a provider and press Enter to set its API key.")
                        ),
                        Style::default().fg(theme::TEXT_SECONDARY),
                    ))
                };
                frame.render_widget(Paragraph::new(editor_text).block(editor_block), parts[2]);

                let hints: &[(&str, &str)] = if *editing {
                    &[("Enter", "Save"), ("Tab", "Mask/Reveal"), ("Esc", "Cancel")]
                } else {
                    &[
                        ("j/k", "Move"),
                        ("Enter/e", "Set Key"),
                        ("t", "Test"),
                        ("d", "Clear Key"),
                        ("Esc/q", "Close"),
                    ]
                };
                render_modal_footer(frame, parts[3], parts[4], hints);
            }
            Modal::AgentPrompt { req, input, reveal } => {
                let is_ssh = req.kind == hyprpilot::agent::AgentPromptKind::SshPassword;
                let area = centered_rect(76, 48, frame.area());
                self.last_modal_rect = Some(area);
                let title = if is_ssh {
                    format!(" 🔒 {} ", req.title)
                } else {
                    format!(" ⚠ {} ", req.title)
                };
                let (b_col, t_col) = if is_ssh {
                    (theme::BORDER_ACTIVE, theme::ACCENT_PRIMARY)
                } else {
                    (theme::BORDER_WARN, theme::ACCENT_WARM)
                };
                let inner = render_modal_shell(frame, area, &title, b_col, t_col);
                if inner.height < 6 || inner.width < 32 {
                    return;
                }
                let parts = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Min(3),
                        Constraint::Length(if is_ssh { 3 } else { 0 }),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ])
                    .split(inner);

                let mut body_lines = vec![Line::from(vec![
                    Span::styled("  Command: ", Style::default().fg(theme::TEXT_MUTED)),
                    Span::styled(
                        req.command.clone(),
                        Style::default()
                            .fg(theme::ACCENT_PRIMARY)
                            .add_modifier(Modifier::BOLD),
                    ),
                ])];
                if self.snap.active_conversation_id != Some(req.conversation_id)
                    && !req.conversation_title.trim().is_empty()
                {
                    body_lines.push(Line::from(vec![
                        Span::styled("  From chat: ", Style::default().fg(theme::TEXT_MUTED)),
                        Span::styled(
                            req.conversation_title.clone(),
                            Style::default().fg(theme::ACCENT_OK),
                        ),
                    ]));
                }
                body_lines.push(Line::from(""));
                body_lines.push(Line::from(Span::styled(
                    format!("  {}", req.detail),
                    Style::default().fg(theme::TEXT_SECONDARY),
                )));
                let body = Paragraph::new(body_lines).wrap(Wrap { trim: false });
                frame.render_widget(body, parts[0]);

                if is_ssh {
                    let display = if *reveal {
                        input.clone()
                    } else {
                        "•".repeat(input.chars().count())
                    };
                    let pw_block = Block::default()
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::default().fg(theme::ACCENT_BRAND))
                        .title(if *reveal {
                            " SSH Password (visible — Tab to mask) "
                        } else {
                            " SSH Password (masked — Tab to reveal) "
                        });
                    frame.render_widget(
                        Paragraph::new(Line::from(vec![
                            Span::raw(" "),
                            Span::styled(display, Style::default().fg(theme::TEXT_PRIMARY)),
                            Span::styled("▎", Style::default().fg(theme::ACCENT_BRAND)),
                        ]))
                        .block(pw_block),
                        parts[1],
                    );
                }

                let hints: &[(&str, &str)] = if is_ssh {
                    &[
                        ("Enter", "Connect"),
                        ("Tab", "Mask/Reveal"),
                        ("Esc", "Cancel"),
                    ]
                } else {
                    &[("y / Enter", "Approve"), ("n / Esc", "Reject")]
                };
                render_modal_footer(frame, parts[2], parts[3], hints);
            }
            Modal::CopyPicker {
                sections,
                list_state,
                ..
            } => {
                let area = centered_rect(88, 80, frame.area());
                self.last_modal_rect = Some(area);
                let inner = render_modal_shell(
                    frame,
                    area,
                    " Clean Section Copy (Zero TUI Borders) ",
                    theme::BORDER_ACTIVE,
                    theme::ACCENT_PRIMARY,
                );
                if inner.height < 8 || inner.width < 24 {
                    return;
                }
                let parts = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Percentage(44),
                        Constraint::Length(1),
                        Constraint::Min(4),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ])
                    .split(inner);

                let lbl_max = parts[0].width.saturating_sub(14).max(10) as usize;
                let items: Vec<ListItem<'_>> = sections
                    .iter()
                    .enumerate()
                    .map(|(i, sec)| {
                        let badge_color = match sec.kind {
                            "CODE" => theme::ACCENT_OK,
                            "HEAD" => theme::ACCENT_BRAND,
                            "ALL" => theme::ACCENT_PRIMARY,
                            _ => theme::ACCENT_WARM,
                        };
                        let num = if i < 9 {
                            format!(" {} ", i + 1)
                        } else {
                            "   ".into()
                        };
                        ListItem::new(Line::from(vec![
                            Span::styled(num, Style::default().fg(theme::TEXT_MUTED)),
                            Span::styled(
                                format!("[{}] ", sec.kind),
                                Style::default()
                                    .fg(badge_color)
                                    .add_modifier(Modifier::BOLD),
                            ),
                            Span::styled(
                                truncate_ellipsis(&sec.label, lbl_max),
                                Style::default().fg(theme::TEXT_PRIMARY),
                            ),
                        ]))
                    })
                    .collect();

                self.last_modal_list_rect = Some(parts[0]);
                let list = List::new(items).highlight_style(
                    Style::default()
                        .bg(theme::BG_SELECT)
                        .fg(theme::TEXT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                );
                frame.render_stateful_widget(list, parts[0], list_state);
                render_inner_scrollbar(
                    frame,
                    parts[0],
                    sections.len(),
                    parts[0].height as usize,
                    list_state.selected().unwrap_or(0),
                    theme::SCROLL_THUMB,
                );

                let pv_label = " Clean Preview (PgUp/Dn or [ / ] to scroll) ";
                let dash_rem = parts[1]
                    .width
                    .saturating_sub(pv_label.chars().count() as u16 + 2)
                    as usize;
                let sep = Paragraph::new(Line::from(vec![
                    Span::styled("──", Style::default().fg(theme::RULE_SUBTLE)),
                    Span::styled(
                        pv_label,
                        Style::default()
                            .fg(theme::ACCENT_OK)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        "─".repeat(dash_rem),
                        Style::default().fg(theme::RULE_SUBTLE),
                    ),
                ]));
                frame.render_widget(sep, parts[1]);

                let preview_text = list_state
                    .selected()
                    .and_then(|idx| sections.get(idx))
                    .map(|s| s.content.as_str())
                    .unwrap_or("");
                let pv_lines =
                    wrapped_row_count(preview_text, parts[2].width.saturating_sub(1) as usize);
                self.modal_max_scroll = u16::try_from(pv_lines)
                    .unwrap_or(u16::MAX)
                    .saturating_sub(parts[2].height);
                self.modal_copy_preview_scroll =
                    self.modal_copy_preview_scroll.min(self.modal_max_scroll);
                let preview = Paragraph::new(preview_text)
                    .style(Style::default().fg(theme::TEXT_PRIMARY))
                    .wrap(Wrap { trim: false })
                    .scroll((self.modal_copy_preview_scroll, 0));
                frame.render_widget(preview, parts[2]);
                render_inner_scrollbar(
                    frame,
                    parts[2],
                    pv_lines,
                    parts[2].height as usize,
                    self.modal_copy_preview_scroll as usize,
                    theme::ACCENT_OK,
                );

                render_modal_footer(
                    frame,
                    parts[3],
                    parts[4],
                    &[
                        ("Enter/y", "Copy"),
                        ("1-9", "Quick"),
                        ("v", "Visual Lines"),
                        ("a", "All"),
                        ("Esc", "Close"),
                    ],
                );
            }
            Modal::CopyLines {
                lines,
                cursor,
                anchor,
                scroll,
            } => {
                let area = centered_rect(90, 84, frame.area());
                self.last_modal_rect = Some(area);
                let is_range = anchor.is_some();
                let inner = render_modal_shell(
                    frame,
                    area,
                    if is_range {
                        " Line Picker — Visual Range Selection "
                    } else {
                        " Line Picker — Cursor Selection "
                    },
                    if is_range {
                        theme::ACCENT_OK
                    } else {
                        theme::BORDER_ACTIVE
                    },
                    if is_range {
                        theme::ACCENT_OK
                    } else {
                        theme::ACCENT_PRIMARY
                    },
                );
                if inner.height < 6 || inner.width < 20 {
                    return;
                }
                let parts = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(1),
                        Constraint::Length(1),
                        Constraint::Min(3),
                        Constraint::Length(1),
                        Constraint::Length(1),
                    ])
                    .split(inner);

                let (sel_lo, sel_hi) = if let Some(a) = *anchor {
                    (a.min(*cursor), a.max(*cursor))
                } else {
                    (*cursor, *cursor)
                };
                let count = if is_range { sel_hi - sel_lo + 1 } else { 1 };
                let bar = Paragraph::new(Line::from(vec![
                    Span::styled(
                        if is_range { " VISUAL " } else { " CURSOR " },
                        Style::default()
                            .bg(if is_range {
                                theme::BG_COPY_PILL
                            } else {
                                theme::BG_BADGE_INFO
                            })
                            .fg(if is_range {
                                theme::ACCENT_OK
                            } else {
                                theme::ACCENT_PRIMARY
                            })
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!(
                            "  Line {}/{}  ({} selected)",
                            *cursor + 1,
                            lines.len().max(1),
                            count
                        ),
                        Style::default().fg(theme::TEXT_SECONDARY),
                    ),
                ]));
                frame.render_widget(bar, parts[0]);
                frame.render_widget(
                    Paragraph::new(Line::from(Span::styled(
                        "─".repeat(parts[1].width as usize),
                        Style::default().fg(theme::RULE_SUBTLE),
                    ))),
                    parts[1],
                );

                let rendered: Vec<Line<'static>> = lines
                    .iter()
                    .enumerate()
                    .map(|(i, text)| {
                        let in_range = i >= sel_lo && i <= sel_hi;
                        let is_cursor = i == *cursor;
                        let bg = if is_cursor {
                            theme::BG_SELECT
                        } else if in_range && is_range {
                            Color::Rgb(30, 50, 74)
                        } else {
                            Color::Reset
                        };
                        Line::from(vec![
                            Span::styled(
                                format!("{:>4} │ ", i + 1),
                                Style::default()
                                    .fg(if is_cursor {
                                        theme::ACCENT_PRIMARY
                                    } else {
                                        theme::TEXT_MUTED
                                    })
                                    .bg(bg),
                            ),
                            Span::styled(
                                text.clone(),
                                Style::default().fg(theme::TEXT_PRIMARY).bg(bg),
                            ),
                        ])
                    })
                    .collect();

                let total_cl = rendered.len();
                self.modal_body_height = parts[2].height;
                self.modal_max_scroll = u16::try_from(total_cl)
                    .unwrap_or(u16::MAX)
                    .saturating_sub(parts[2].height);
                *scroll = (*scroll).min(self.modal_max_scroll);
                // No wrapping: one row per source line keeps the cursor, the selection range
                // and the scroll limit in step (long lines are clipped, not wrapped).
                let viewer = Paragraph::new(rendered).scroll((*scroll, 0));
                frame.render_widget(viewer, parts[2]);
                render_inner_scrollbar(
                    frame,
                    parts[2],
                    total_cl,
                    parts[2].height as usize,
                    *scroll as usize,
                    if is_range {
                        theme::ACCENT_OK
                    } else {
                        theme::SCROLL_THUMB
                    },
                );
                render_modal_footer(
                    frame,
                    parts[3],
                    parts[4],
                    &[
                        ("j/k", "Move"),
                        ("Space/v", if is_range { "Reset" } else { "Range" }),
                        ("y/Enter", "Copy"),
                        ("Esc", "Close"),
                    ],
                );
            }
        }
    }
}

fn highlight_line_range(line: &mut Line<'static>, lo: usize, hi: usize, bg: Color) {
    if lo >= hi {
        return;
    }
    let mut new_spans: Vec<Span<'static>> = Vec::with_capacity(line.spans.len() + 2);
    let mut col = 0usize;
    for sp in line.spans.drain(..) {
        let len = sp.content.chars().count();
        let end = col + len;
        if end <= lo || col >= hi {
            new_spans.push(sp);
        } else {
            let chars: Vec<char> = sp.content.chars().collect();
            let a = lo.saturating_sub(col);
            let b = (hi - col).min(len);
            if a > 0 {
                new_spans.push(Span::styled(
                    chars[..a].iter().collect::<String>(),
                    sp.style,
                ));
            }
            if b > a {
                new_spans.push(Span::styled(
                    chars[a..b].iter().collect::<String>(),
                    sp.style.bg(bg),
                ));
            }
            if b < len {
                new_spans.push(Span::styled(
                    chars[b..].iter().collect::<String>(),
                    sp.style,
                ));
            }
        }
        col = end;
    }
    line.spans = new_spans;
}

fn highlight_line_substring(line: &mut Line<'static>, query: &str, bg: Color) {
    let q_chars: Vec<char> = query.to_ascii_lowercase().chars().collect();
    if q_chars.is_empty() {
        return;
    }
    let plain_lc: Vec<char> = line
        .spans
        .iter()
        .flat_map(|s| {
            s.content
                .to_ascii_lowercase()
                .chars()
                .collect::<Vec<char>>()
        })
        .collect();
    if plain_lc.len() < q_chars.len() {
        return;
    }
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i + q_chars.len() <= plain_lc.len() {
        if plain_lc[i..i + q_chars.len()] == q_chars[..] {
            ranges.push((i, i + q_chars.len()));
            i += q_chars.len();
        } else {
            i += 1;
        }
    }
    for (lo, hi) in ranges.into_iter().rev() {
        highlight_line_range(line, lo, hi, bg);
    }
}

fn wrap_styled_line_preserving_prefix(
    line: Line<'static>,
    prefix_spans_count: usize,
    max_width: usize,
) -> Vec<Line<'static>> {
    let prefix: Vec<Span<'static>> = line
        .spans
        .iter()
        .take(prefix_spans_count)
        .cloned()
        .collect();
    let prefix_w: usize = prefix.iter().map(|s| s.content.width()).sum();
    let avail = max_width.saturating_sub(prefix_w).max(12);

    let body: Vec<Span<'static>> = line.spans.into_iter().skip(prefix_spans_count).collect();
    let body_w: usize = body.iter().map(|s| s.content.width()).sum();
    if body_w <= avail {
        let mut all = prefix;
        all.extend(body);
        return vec![Line::from(all)];
    }

    let mut rows: Vec<Line<'static>> = Vec::new();
    let mut cur_spans: Vec<Span<'static>> = prefix.clone();
    let mut cur_w = 0usize;

    for sp in body {
        let style = sp.style;
        let mut chunk = String::new();
        // Split preserving spaces so words wrap cleanly without breaking style
        for token in sp.content.split_inclusive(char::is_whitespace) {
            let tok_len = token.width();
            if cur_w + tok_len <= avail {
                chunk.push_str(token);
                cur_w += tok_len;
            } else {
                if !chunk.is_empty() {
                    cur_spans.push(Span::styled(std::mem::take(&mut chunk), style));
                }
                if cur_w > 0 && tok_len <= avail {
                    rows.push(Line::from(std::mem::replace(
                        &mut cur_spans,
                        prefix.clone(),
                    )));
                    cur_w = 0;
                    let trimmed = token.trim_start();
                    let tlen = trimmed.width();
                    chunk.push_str(trimmed);
                    cur_w += tlen;
                } else {
                    // Long unbroken token (e.g., URL or code identifier): char-wrap cleanly
                    for ch in token.chars() {
                        let cw = ch.width().unwrap_or(0);
                        if cur_w + cw > avail && cur_w > 0 {
                            if !chunk.is_empty() {
                                cur_spans.push(Span::styled(std::mem::take(&mut chunk), style));
                            }
                            rows.push(Line::from(std::mem::replace(
                                &mut cur_spans,
                                prefix.clone(),
                            )));
                            cur_w = 0;
                        }
                        chunk.push(ch);
                        cur_w += cw;
                    }
                }
            }
        }
        if !chunk.is_empty() {
            cur_spans.push(Span::styled(chunk, style));
        }
    }
    if cur_spans.len() > prefix.len() || rows.is_empty() {
        rows.push(Line::from(cur_spans));
    }
    rows
}

/// Wraps every line to `width` columns up front so `lines.len()` equals the rendered row count
/// (scroll limits computed from it then match what a wrapping `Paragraph` displays).
fn prewrap_lines(lines: Vec<Line<'static>>, width: usize) -> Vec<Line<'static>> {
    if width == 0 {
        return lines;
    }
    lines
        .into_iter()
        .flat_map(|l| wrap_styled_line_preserving_prefix(l, 0, width))
        .collect()
}

/// Rows `text` occupies when word-wrapped to `width` columns.
fn wrapped_row_count(text: &str, width: usize) -> usize {
    text.lines()
        .map(|l| {
            prewrap_lines(vec![Line::from(l.to_string())], width)
                .len()
                .max(1)
        })
        .sum::<usize>()
        .max(1)
}

fn strip_transcript_row_prefix(row: &str) -> &str {
    if let Some(rest) = row
        .strip_prefix(" ┃ ❯ ")
        .or_else(|| row.strip_prefix(" ┃ "))
        .or_else(|| row.strip_prefix(" │ "))
        .or_else(|| row.strip_prefix("  ▍ "))
        .or_else(|| row.strip_prefix(" ▍ "))
    {
        rest
    } else if row.starts_with(" ╭─ ") || row.starts_with(" ╰──") {
        ""
    } else {
        row
    }
}

fn extract_pane_selection(
    rows: &[String],
    anchor: (usize, usize),
    cursor: (usize, usize),
) -> String {
    if rows.is_empty() {
        return String::new();
    }
    let ((r0, c0), (r1, c1)) = if anchor <= cursor {
        (anchor, cursor)
    } else {
        (cursor, anchor)
    };
    let r_start = r0.min(rows.len() - 1);
    let r_end = r1.min(rows.len() - 1);

    let mut out = Vec::new();
    for (idx, row) in rows.iter().enumerate().take(r_end + 1).skip(r_start) {
        let chars: Vec<char> = row.chars().collect();
        let lo = if idx == r_start {
            c0.min(chars.len())
        } else {
            0
        };
        let hi = if idx == r_end {
            c1.saturating_add(1).min(chars.len())
        } else {
            chars.len()
        };
        let slice: String = if lo < hi {
            chars[lo..hi].iter().collect()
        } else {
            String::new()
        };
        let cleaned = if lo == 0 {
            strip_transcript_row_prefix(&slice)
        } else {
            slice.as_str()
        };
        if !cleaned.trim().is_empty() {
            out.push(cleaned.trim_end().to_string());
        }
    }
    out.join("\n")
}

fn render_styled_message(
    out: &mut Vec<Line<'static>>,
    role: &str,
    content: &str,
    model_name: &str,
    is_streaming: bool,
    max_width: usize,
    stats: Option<&ResponseStats>,
    compact_tool_cards: bool,
) {
    render_styled_message_with_anim(
        out,
        role,
        content,
        model_name,
        is_streaming,
        max_width,
        stats,
        compact_tool_cards,
        None,
    );
}

#[allow(clippy::too_many_arguments)]
fn render_styled_message_with_anim(
    out: &mut Vec<Line<'static>>,
    role: &str,
    content: &str,
    model_name: &str,
    is_streaming: bool,
    max_width: usize,
    stats: Option<&ResponseStats>,
    compact_tool_cards: bool,
    anim_tick: Option<usize>,
) {
    if role == "user" {
        let parsed = hyprpilot::attachments::extract_prompt_parts(content);
        if !parsed.images.is_empty() {
            let mut chip_spans = vec![
                Span::styled(
                    " ┃ ",
                    Style::default()
                        .fg(theme::ACCENT_PRIMARY)
                        .bg(theme::BG_SURFACE_SUBTLE)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled("  ", Style::default().bg(theme::BG_SURFACE_SUBTLE)),
            ];
            for (idx, img) in parsed.images.iter().enumerate() {
                if idx > 0 {
                    chip_spans.push(Span::styled(
                        " ",
                        Style::default().bg(theme::BG_SURFACE_SUBTLE),
                    ));
                }
                chip_spans.push(Span::styled(
                    format!(" 📎 {} ", truncate_ellipsis(&img.filename, 28)),
                    Style::default()
                        .bg(theme::BG_BADGE_INFO)
                        .fg(theme::ACCENT_PRIMARY)
                        .add_modifier(Modifier::BOLD),
                ));
            }
            out.push(Line::from(chip_spans));
        }
        let mut any_line = false;
        for (i, line) in parsed.text.trim_end().lines().enumerate() {
            any_line = true;
            let lead = if i == 0 {
                Span::styled(
                    "❯ ",
                    Style::default()
                        .fg(theme::ACCENT_BRAND)
                        .bg(theme::BG_SURFACE_SUBTLE)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Span::styled("  ", Style::default().bg(theme::BG_SURFACE_SUBTLE))
            };
            let raw = Line::from(vec![
                Span::styled(
                    " ┃ ",
                    Style::default()
                        .fg(theme::ACCENT_PRIMARY)
                        .bg(theme::BG_SURFACE_SUBTLE)
                        .add_modifier(Modifier::BOLD),
                ),
                lead,
                Span::styled(
                    line.to_string(),
                    Style::default()
                        .fg(theme::TEXT_PRIMARY)
                        .bg(theme::BG_SURFACE_SUBTLE),
                ),
            ]);
            let mut wrapped = wrap_styled_line_preserving_prefix(raw, 2, max_width);
            for cont in wrapped.iter_mut().skip(1) {
                if cont.spans.len() > 1 {
                    cont.spans[1] =
                        Span::styled("  ", Style::default().bg(theme::BG_SURFACE_SUBTLE));
                }
            }
            out.extend(wrapped);
        }
        if !any_line {
            out.push(Line::from(vec![
                Span::styled(
                    " ┃ ",
                    Style::default()
                        .fg(theme::ACCENT_PRIMARY)
                        .bg(theme::BG_SURFACE_SUBTLE)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    "❯ ",
                    Style::default()
                        .fg(theme::ACCENT_BRAND)
                        .bg(theme::BG_SURFACE_SUBTLE)
                        .add_modifier(Modifier::BOLD),
                ),
            ]));
        }
        out.push(Line::from(""));
        return;
    }

    if role == "error" {
        let friendly = hyprpilot::ai::classify_friendly_error(content);
        let hint_cmd = match friendly.hint {
            hyprpilot::ai::ErrorRecoveryHint::OpenSettings => {
                ":keys (check API key)  •  R / :retry"
            }
            hyprpilot::ai::ErrorRecoveryHint::SwitchModel => "Ctrl+M (switch model)  •  R / :retry",
            hyprpilot::ai::ErrorRecoveryHint::CheckNetwork => {
                ":keys (verify endpoint)  •  R / :retry"
            }
            hyprpilot::ai::ErrorRecoveryHint::Retry => "Press R or :retry to retry this request",
        };
        out.push(Line::from(vec![
            Span::styled(
                format!(" ✖ {} ", friendly.headline),
                Style::default()
                    .bg(theme::ACCENT_BRAND_BG)
                    .fg(theme::TEXT_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("  {model_name}"),
                Style::default().fg(theme::TEXT_MUTED),
            ),
        ]));
        out.extend(wrap_styled_line_preserving_prefix(
            Line::from(vec![
                Span::styled(
                    " ┃ ",
                    Style::default()
                        .fg(theme::ACCENT_BRAND)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(friendly.guidance, Style::default().fg(theme::TEXT_PRIMARY)),
            ]),
            1,
            max_width,
        ));
        let mut any_line = false;
        for line in content.lines() {
            any_line = true;
            let raw = Line::from(vec![
                Span::styled(
                    " ┃ ",
                    Style::default()
                        .fg(theme::ACCENT_BRAND)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(line.to_string(), Style::default().fg(theme::ACCENT_WARM)),
            ]);
            out.extend(wrap_styled_line_preserving_prefix(raw, 1, max_width));
        }
        if !any_line {
            out.push(Line::from(Span::styled(
                " ┃ Request failed",
                Style::default().fg(theme::ACCENT_ERR),
            )));
        }
        out.push(Line::from(vec![
            Span::styled(
                " ┃ ",
                Style::default()
                    .fg(theme::ACCENT_BRAND)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(hint_cmd, Style::default().fg(theme::TEXT_MUTED)),
        ]));
        out.push(Line::from(""));
        return;
    }

    let model_budget = max_width.saturating_sub(28).max(12);
    let model_lbl = truncate_ellipsis(model_name, model_budget);
    let mut header_spans = vec![
        Span::styled(
            " ✦ ",
            Style::default()
                .fg(theme::ACCENT_BRAND)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "HyprPilot",
            Style::default()
                .fg(theme::TEXT_PRIMARY)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("  {model_lbl}"),
            Style::default().fg(theme::TEXT_MUTED),
        ),
    ];
    if is_streaming {
        header_spans.push(Span::styled(
            "  • streaming",
            Style::default()
                .fg(theme::ACCENT_WARM)
                .add_modifier(Modifier::BOLD),
        ));
    } else {
        header_spans.push(Span::raw("  "));
        header_spans.push(Span::styled(
            "[Copy]",
            Style::default()
                .bg(theme::BG_COPY_PILL)
                .fg(theme::ACCENT_OK)
                .add_modifier(Modifier::BOLD),
        ));
    }
    out.push(Line::from(header_spans));

    let indent = Span::raw("  ");
    let md_w = max_width.saturating_sub(3).max(30);
    let md_lines = if let Some(tick) = anim_tick {
        render_markdown_lines_with_trace_anim(
            content,
            Some(indent),
            md_w,
            compact_tool_cards,
            Some(tick),
        )
    } else {
        render_markdown_lines_cached_with_options(
            content,
            Some(indent),
            md_w,
            compact_tool_cards,
        )
    };
    for line in md_lines {
        let pfx_tok = line.spans.get(1).map(|s| s.content.as_ref());
        let is_end_connector = pfx_tok == Some("└ ");
        let pfx_cnt = if matches!(pfx_tok, Some("▍ ") | Some("│ ") | Some("└ "))
            || pfx_tok.is_some_and(|c| c.starts_with('▎'))
        {
            2
        } else {
            1
        };
        let mut wrapped = wrap_styled_line_preserving_prefix(line, pfx_cnt, max_width);
        if is_end_connector {
            for cont in wrapped.iter_mut().skip(1) {
                if cont.spans.len() > 1 {
                    cont.spans[1] = Span::raw("  ");
                }
            }
        }
        out.extend(wrapped);
    }

    if let Some(st) = stats {
        let summary = st.format_compact();
        if !summary.is_empty() {
            out.push(Line::from(Span::styled(
                format!("  · {summary}"),
                Style::default().fg(theme::TEXT_MUTED),
            )));
        }
    }
    out.push(Line::from(""));
}

fn render_modal_list(
    frame: &mut ratatui::Frame<'_>,
    title: &str,
    items: Vec<ListItem<'_>>,
    state: &mut ListState,
    chips: &[(&str, &str)],
) -> Rect {
    let area = centered_rect(72, 65, frame.area());
    let total = items.len();
    let inner = render_modal_shell(
        frame,
        area,
        title,
        theme::BORDER_ACTIVE,
        theme::ACCENT_PRIMARY,
    );
    if inner.height < 4 || inner.width < 12 {
        return inner;
    }
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(2),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let list = List::new(items).highlight_style(
        Style::default()
            .bg(theme::BG_SELECT)
            .fg(theme::TEXT_PRIMARY)
            .add_modifier(Modifier::BOLD),
    );
    frame.render_stateful_widget(list, parts[0], state);
    render_inner_scrollbar(
        frame,
        parts[0],
        total,
        parts[0].height as usize,
        state.selected().unwrap_or(0),
        theme::SCROLL_THUMB,
    );
    render_modal_footer(frame, parts[1], parts[2], chips);
    parts[0]
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

fn run_oneshot(prompt: String) -> Result<()> {
    let config = AppConfig::load_or_recover();
    let Some(provider) = config.active_provider().cloned() else {
        anyhow::bail!("No provider configured. Run hyprpilot GUI Settings to add an API key.");
    };
    let db = HistoryDb::open_default().ok();
    let conv_id = db.as_ref().and_then(|d| {
        let title = derive_title_from_prompt(&prompt);
        d.create_conversation(&title, &provider.id, &provider.model)
            .ok()
    });
    if let (Some(d), Some(cid)) = (&db, conv_id) {
        let _ = d.add_message(cid, "user", &prompt);
    }

    let rt = Runtime::new()?;
    let client = reqwest::Client::new();
    let (tx, mut rx) = mpsc::unbounded_channel();
    let sys = config.effective_system_prompt();
    let msgs = vec![AiMessage {
        role: "user".into(),
        content: prompt,
    }];
    rt.spawn(stream_chat(client, provider, sys, msgs, tx));

    let mut full = String::new();
    let mut stdout = io::stdout();
    rt.block_on(async {
        while let Some(ev) = rx.recv().await {
            match ev {
                StreamEvent::Delta(chunk) => {
                    full.push_str(&chunk);
                    let _ = write!(stdout, "{chunk}");
                    let _ = stdout.flush();
                }
                StreamEvent::Activity | StreamEvent::Stats(_) => {}
                StreamEvent::Done => break,
                StreamEvent::Error(e) => {
                    eprintln!("\n[Error: {e}]");
                    break;
                }
            }
        }
    });
    println!();
    if let (Some(d), Some(cid)) = (&db, conv_id) {
        if !full.is_empty() {
            let _ = d.add_message(cid, "assistant", &full);
        }
    }
    Ok(())
}

fn discover_previewable_files() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(".") {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    let e = ext.to_ascii_lowercase();
                    if matches!(
                        e.as_str(),
                        "md" | "markdown"
                            | "html"
                            | "htm"
                            | "pdf"
                            | "svg"
                            | "txt"
                            | "json"
                            | "toml"
                    ) {
                        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                            out.push(name.to_string());
                        }
                    }
                }
            }
        }
    }
    out
}

fn load_preview_lines_for_tui(path: &std::path::Path, width: usize) -> Result<Vec<Line<'static>>> {
    let kind = detect_preview_kind(path);
    let md_content = match kind {
        PreviewKind::Markdown => fs::read_to_string(path)?,
        PreviewKind::Html => html_to_readable_markdown(&fs::read_to_string(path)?),
        PreviewKind::Pdf => {
            let info = inspect_pdf(path)?;
            let text = extract_pdf_text(path, None)?;
            let title = info.title.unwrap_or_else(|| path.display().to_string());
            format!(
                "# {title}\n\n*PDF — {} page(s)*\n\n---\n\n{text}",
                info.pages
            )
        }
        PreviewKind::Image => {
            format!(
                "# Image Preview\n\nPath: `{}`\n\nRun `hyprpilot --preview {}` for GUI or `hyprpilot-tui --preview {}` in kitty for inline graphics.",
                path.display(),
                path.display(),
                path.display()
            )
        }
        PreviewKind::Svg | PreviewKind::CodeOrText => {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("txt");
            let body = fs::read_to_string(path)?;
            format!("```{ext}\n{body}\n```")
        }
    };
    Ok(render_markdown_lines(&md_content, None, width))
}

fn read_stdin_or_path_markdown(target: &str) -> Result<String> {
    if target == "-" {
        use std::io::Read;
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        return Ok(buf);
    }
    let path = expand_user_path(target);
    let kind = detect_preview_kind(&path);
    match kind {
        PreviewKind::Html => Ok(html_to_readable_markdown(&fs::read_to_string(&path)?)),
        PreviewKind::Pdf => {
            let info = inspect_pdf(&path)?;
            let text = extract_pdf_text(&path, None)?;
            let title = info.title.unwrap_or_else(|| path.display().to_string());
            Ok(format!(
                "# {title}\n\n*PDF — {} page(s)*\n\n---\n\n{text}",
                info.pages
            ))
        }
        PreviewKind::Markdown => Ok(fs::read_to_string(&path)?),
        PreviewKind::Image => Ok(format!(
            "Image: `{}` (use `--preview` in Kitty or GUI)",
            path.display()
        )),
        PreviewKind::Svg | PreviewKind::CodeOrText => {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("txt");
            let body = fs::read_to_string(&path)?;
            Ok(format!("```{ext}\n{body}\n```"))
        }
    }
}

fn render_file_stdout(target: &str) -> Result<()> {
    let content = read_stdin_or_path_markdown(target)?;
    let width = crossterm::terminal::size()
        .map(|(w, _)| w as usize)
        .unwrap_or(100);
    let rendered = render_markdown_ansi(&content, width);
    print!("{rendered}");
    Ok(())
}

fn preview_file_terminal(target: &str) -> Result<()> {
    let path = expand_user_path(target);
    let kind = detect_preview_kind(&path);
    let is_kitty = std::env::var("TERM").is_ok_and(|t| t.contains("kitty"));
    if is_kitty && kind == PreviewKind::Image {
        let status = Command::new("kitty")
            .args(["+kitten", "icat"])
            .arg(&path)
            .status();
        if status.is_ok_and(|s| s.success()) {
            return Ok(());
        }
    }
    if is_kitty && kind == PreviewKind::Pdf {
        let info = inspect_pdf(&path)?;
        println!("PDF: {} ({} page(s))", path.display(), info.pages);
        let cache = state_dir().join("pdf-preview");
        if let Ok(png) = render_pdf_page_png(&path, 1, 140, &cache) {
            let status = Command::new("kitty")
                .args(["+kitten", "icat"])
                .arg(&png)
                .status();
            if status.is_ok_and(|s| s.success()) {
                return Ok(());
            }
        }
    }
    render_file_stdout(target)
}

fn run_file_viewer(target: &str) -> Result<()> {
    let content = read_stdin_or_path_markdown(target)?;
    let _guard = TerminalGuard::enter(false)?;

    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    let width = terminal.size()?.width.saturating_sub(4) as usize;
    // Inside the rounded border: terminal width - 2 columns, height - 2 rows.
    let lines = prewrap_lines(render_markdown_lines(&content, None, width), width + 2);
    let mut scroll: u16 = 0;

    loop {
        let view_h = terminal.size()?.height.saturating_sub(2);
        let max_s = u16::try_from(lines.len())
            .unwrap_or(u16::MAX)
            .saturating_sub(view_h);
        terminal.draw(|frame| {
            let area = frame.area();
            let widget = Paragraph::new(lines.clone())
                .wrap(Wrap { trim: false })
                .scroll((scroll, 0))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::default().fg(Color::LightMagenta))
                        .title(Span::styled(
                            format!(" {target} (Up/Down/PgUp/PgDn, q/Esc: Exit) "),
                            Style::default()
                                .fg(Color::LightCyan)
                                .add_modifier(Modifier::BOLD),
                        )),
                );
            frame.render_widget(widget, area);
        })?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Esc | KeyCode::Char('q') => break,
                        KeyCode::Up | KeyCode::Char('k') => scroll = scroll.saturating_sub(2),
                        KeyCode::Down | KeyCode::Char('j') => scroll = (scroll + 2).min(max_s),
                        KeyCode::PageUp => scroll = scroll.saturating_sub(15),
                        KeyCode::PageDown => scroll = (scroll + 15).min(max_s),
                        KeyCode::Home | KeyCode::Char('g') => scroll = 0,
                        KeyCode::End | KeyCode::Char('G') => scroll = max_s,
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(())
}

/// Validates CLI arguments that fall through to one-shot prompt mode and returns the prompt.
///
/// Without this, a mistyped flag (`--verison`) or a missing file (`notes.md`) would be sent
/// to the AI provider as a prompt and saved to history. Anything starting with `-` is
/// rejected unless the user separates the prompt with `--`.
fn oneshot_prompt_from_args(args: &[String]) -> std::result::Result<String, String> {
    if args.first().map(String::as_str) == Some("--") {
        let prompt = args[1..].join(" ");
        if prompt.trim().is_empty() {
            return Err("no prompt given after '--'".to_string());
        }
        return Ok(prompt);
    }
    if let Some(flag) = args.iter().find(|a| a.starts_with('-') && a.len() > 1) {
        return Err(format!(
            "unknown option '{flag}' (use 'hyprpilot-tui -- {}' to send it as a prompt)",
            args.join(" ")
        ));
    }
    if let [single] = args {
        let lower = single.to_ascii_lowercase();
        let looks_like_file = !single.contains(char::is_whitespace)
            && [".md", ".markdown", ".html", ".htm", ".pdf", ".txt", ".svg"]
                .iter()
                .any(|ext| lower.ends_with(ext));
        if looks_like_file {
            return Err(format!("file not found: {single}"));
        }
    }
    let prompt = args.join(" ");
    if prompt.trim().is_empty() {
        return Err("empty prompt".to_string());
    }
    Ok(prompt)
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(first) = args.first() {
        match first.as_str() {
            "--daemon" => return run_daemon(),
            "--quit" => {
                if let Ok(mut s) = LocalStream::connect(&daemon_socket_path()) {
                    let line =
                        serde_json::to_string(&DaemonCmd::QuitDaemon { force: true })? + "\n";
                    let _ = s.write_all(line.as_bytes());
                }
                return Ok(());
            }
            "--render" => {
                let target = args
                    .get(1)
                    .context("usage: hyprpilot-tui --render <file | ->")?;
                return render_file_stdout(target);
            }
            "--preview" => {
                let target = args
                    .get(1)
                    .context("usage: hyprpilot-tui --preview <file>")?;
                return preview_file_terminal(target);
            }
            "--view" => {
                let target = args
                    .get(1)
                    .context("usage: hyprpilot-tui --view <file | ->")?;
                return run_file_viewer(target);
            }
            "--check-update" => return hyprpilot::updater::run_cli_check_update(),
            "--update" => return hyprpilot::updater::run_cli_update(),
            "--report-bug" => return hyprpilot::bug_report::run_cli_report_bug(&args[1..]),
            "--version" | "-V" => {
                println!(
                    "hyprpilot-tui {} (build {})",
                    hyprpilot::APP_VERSION,
                    hyprpilot::daemon::BUILD_ID
                );
                return Ok(());
            }
            "--help" | "-h" => {
                println!("{}", hyprpilot::cli_help::tui_help());
                return Ok(());
            }
            path if args.len() == 1
                && (path.ends_with(".md") || path.ends_with(".markdown"))
                && expand_user_path(path).is_file() =>
            {
                return render_file_stdout(path);
            }
            _ => {
                let prompt = oneshot_prompt_from_args(&args).map_err(|msg| {
                    anyhow::anyhow!("{msg}\nRun 'hyprpilot-tui --help' for usage.")
                })?;
                return run_oneshot(prompt);
            }
        }
    }

    let mut client = TuiClient::connect()?;

    let _guard = TerminalGuard::enter(true)?;

    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    while !client.should_quit {
        client.poll_server();
        client.tick = client.tick.wrapping_add(1);
        terminal.draw(|f| client.render(f))?;

        if event::poll(Duration::from_millis(45))? {
            match event::read()? {
                Event::Key(key) => {
                    if matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                        client.handle_key(key.code, key.modifiers);
                    }
                }
                Event::Mouse(me) => client.handle_mouse(me),
                Event::Paste(text) => client.handle_paste(&text),
                _ => {}
            }
        }
    }
    let restart_path = client.restart_after_update.take();
    drop(_guard);
    if let Some(bin_path) = restart_path {
        hyprpilot::daemon::stop_running_daemon_for_upgrade();
        hyprpilot::platform::process::exec_or_relaunch(&bin_path, &[])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn oneshot_args_reject_unknown_flags_and_missing_files() {
        assert!(oneshot_prompt_from_args(&argv(&["--verison"])).is_err());
        assert!(oneshot_prompt_from_args(&argv(&["-v"])).is_err());
        assert!(oneshot_prompt_from_args(&argv(&["explain", "--tui"])).is_err());
        assert!(oneshot_prompt_from_args(&argv(&["missing-notes.md"])).is_err());
        assert!(oneshot_prompt_from_args(&argv(&["--"])).is_err());
    }

    #[test]
    fn oneshot_args_accept_plain_prompts_and_double_dash() {
        assert_eq!(
            oneshot_prompt_from_args(&argv(&["how", "do", "I", "list", "ports?"])).unwrap(),
            "how do I list ports?"
        );
        assert_eq!(
            oneshot_prompt_from_args(&argv(&["what", "is", "2-3"])).unwrap(),
            "what is 2-3"
        );
        assert_eq!(
            oneshot_prompt_from_args(&argv(&["--", "-rf", "meaning"])).unwrap(),
            "-rf meaning"
        );
        assert_eq!(
            oneshot_prompt_from_args(&argv(&["summarize README.md for me"])).unwrap(),
            "summarize README.md for me"
        );
    }

    #[test]
    fn word_delete_removes_last_word_cleanly() {
        let mut s = "how to find a directory".to_string();
        while s.ends_with(char::is_whitespace) {
            s.pop();
        }
        while let Some(c) = s.chars().next_back() {
            if c.is_whitespace() {
                break;
            }
            s.pop();
        }
        assert_eq!(s, "how to find a ");
    }

    #[test]
    fn markdown_and_code_render_without_panicking() {
        let mut lines = Vec::new();
        render_styled_message(
            &mut lines,
            "assistant",
            "## Find Dir\nUse `find`:\n```bash\nfind / -type d -name foo # comment\n```",
            "gemini-2.5-flash-lite",
            false,
            90,
            None,
            false,
        );
        assert!(lines.len() >= 6);
    }

    #[test]
    fn trace_command_toggles_compact_tool_output_and_events_update_nodes() {
        let (mut client, tx, _) = make_test_client();
        assert!(client.compact_tool_outputs);
        client.execute_vim_command("trace");
        assert!(!client.compact_tool_outputs);

        client.snap.active_conversation_id = Some(42);
        let node = hyprpilot::agent::ToolTraceNode {
            step: 1,
            tool: "web_search".into(),
            summary: "latest release".into(),
            purpose: "Find the latest release".into(),
            status: "running".into(),
            ..Default::default()
        };
        tx.send(DaemonEvent::ToolTraceUpdated {
            conversation_id: 42,
            node: node.clone(),
        })
        .unwrap();
        client.poll_server();
        assert_eq!(client.snap.tool_trace, [node]);
    }

    #[test]
    fn extracts_clean_copy_sections_without_tui_borders() {
        let md = "## Overview\nRun this command:\n```bash\nls -la /tmp\n```\nDone.";
        let secs = extract_copy_sections(md);
        assert_eq!(secs.len(), 4);
        assert_eq!(secs[0].kind, "ALL");
        assert_eq!(secs[1].kind, "HEAD");
        assert_eq!(secs[2].kind, "CODE");
        assert_eq!(secs[2].content, "ls -la /tmp");
        assert!(!secs[2].content.contains("│"));
        assert_eq!(secs[3].kind, "TEXT");
        assert_eq!(secs[3].content, "Done.");
    }

    #[test]
    fn extracts_markdown_artifacts_and_infers_model_specs() {
        let msgs = vec![WireMessage {
            role: "assistant".into(),
            content: "Here is your doc:\n```markdown\n# Plan\n- Step 1\n```\n".into(),
            model: None,
            stats: None,
        }];
        assert!(has_rich_md_artifact(&msgs));
        let arts = extract_artifacts(&msgs);
        assert_eq!(arts.len(), 1);
        assert_eq!(arts[0].kind, "markdown");
        assert!(arts[0].content.contains("# Plan"));

        let (ctx, tier, api) = infer_model_specs("gemini-2.5-flash-lite", "Gemini");
        assert_eq!(ctx, "1M tokens");
        assert_eq!(tier, "Fast / Low-Token");
        assert_eq!(api, "Gemini GenerateContent");
    }

    #[test]
    fn wrap_preserves_border_prefix_and_styles() {
        let mut lines = Vec::new();
        render_styled_message(
            &mut lines,
            "user",
            "This is a very long user prompt that must wrap across multiple rows while keeping the cyan vertical border on every single line",
            "gemini",
            false,
            40,
            None,
            false,
        );
        // All prompt lines (excluding trailing blank) keep " ┃ " in theme::ACCENT_PRIMARY cleanly
        let body_lines = &lines[..lines.len() - 1];
        assert!(body_lines.len() >= 3);
        assert_eq!(body_lines[0].spans[1].content.as_ref(), "❯ ");
        for l in body_lines {
            assert_eq!(l.spans[0].content.as_ref(), " ┃ ");
            assert_eq!(l.spans[0].style.fg, Some(theme::ACCENT_PRIMARY));
            assert!(l.width() <= 40);
        }
    }

    #[test]
    fn pane_selection_strips_borders_and_clamps_to_chat() {
        let rows = vec![
            " ╭─ ✦ HyprPilot ".to_string(),
            " │ Hello world".to_string(),
            " │ Second line here".to_string(),
            " ╰──".to_string(),
        ];
        let selected = extract_pane_selection(&rows, (0, 0), (3, 99));
        assert_eq!(selected, "Hello world\nSecond line here");
        assert!(!selected.contains("│"));
        assert!(!selected.contains("╭"));
    }

    #[test]
    fn long_prompt_wraps_vertically_without_overflowing() {
        let raw = Line::from(vec![
            Span::styled(" ❯ ", Style::default().fg(Color::LightMagenta)),
            Span::styled(
                "Explain how Linux namespaces and cgroups isolate containers in detail please",
                Style::default().fg(Color::White),
            ),
            Span::styled("█", Style::default().fg(Color::LightCyan)),
        ]);
        let wrapped = wrap_styled_line_preserving_prefix(raw, 1, 32);
        assert!(wrapped.len() >= 3);
        for l in &wrapped {
            assert!(l.width() <= 32);
        }
    }

    fn make_test_client() -> (
        TuiClient,
        mpsc::UnboundedSender<DaemonEvent>,
        mpsc::UnboundedReceiver<DaemonCmd>,
    ) {
        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        let (tx, rx) = mpsc::unbounded_channel();
        let snap = SessionSnapshot {
            provider_id: "p1".into(),
            provider_name: "Test".into(),
            provider_kind: "openai".into(),
            provider_auth: "api".into(),
            provider_base_url: "http://localhost".into(),
            model: "test-model".into(),
            linux_quick_mode: true,
            agent_mode: false,
            web_search_enabled: true,
            auto_failover: false,
            failover_provider_order: Vec::new(),
            workspace_context: true,
            adaptive_profile: true,
            user_profile_summary: String::new(),
            user_profile_notes: String::new(),
            use_os_keyring: false,
            mcp_servers_count: 0,
            mcp_tools_count: 0,
            preview_side: "right".into(),
            pane_ratios: [20, 60, 20],
            keybinds: TuiKeybinds::default(),
            auto_preview_md: true,
            zen_mode: true,
            start_mode: "insert".into(),
            show_tips: true,
            layout_names: Vec::new(),
            active_conversation_id: None,
            messages: Vec::new(),
            streaming: false,
            streaming_reply: String::new(),
            tool_trace: Vec::new(),
            status: "Ready".into(),
            providers: Vec::new(),
            models: Vec::new(),
            history: Vec::new(),
            active_chat_ids: Vec::new(),
        };
        let client = TuiClient {
            daemon: DaemonHandle::from_sender(cmd_tx),
            rx,
            snap: snap.clone(),
            compact_tool_outputs: true,
            input: String::new(),
            input_cursor: 0,
            prompt_history: Vec::new(),
            prompt_history_idx: None,
            first_global_sync: true,
            pending_send: false,
            conn: ConnState::default(),
            branch_target: None,
            scroll_offset: 0,
            last_max_scroll: 0,
            auto_scroll: true,
            modal: Modal::None,
            modal_filter: String::new(),
            modal_filter_active: false,
            history_search_results: None,
            history_search_has_more: false,
            modal_copy_preview_scroll: 0,
            modal_max_scroll: 0,
            modal_body_height: 16,
            should_quit: false,
            tick: 0,
            local_notice: None,
            vim_mode: VimMode::Insert,
            focus: FocusPane::Chat,
            pending_g: false,
            pending_w: false,
            search_query: String::new(),
            search_matches: Vec::new(),
            search_match_idx: 0,
            command_buf: String::new(),
            preview_open: false,
            preview_artifacts: Vec::new(),
            preview_idx: 0,
            preview_scroll: 0,
            last_preview_max_scroll: 0,
            was_streaming: false,
            history_state: ListState::default(),
            inspector_model_state: ListState::default(),
            help_cfg_state: ListState::default(),
            force_panes: None,
            chat_zoomed: false,
            last_transcript_rect: Rect::default(),
            last_transcript_inner_w: 76,
            last_left_rect: None,
            last_right_rect: None,
            rendered_transcript_lines: Vec::new(),
            transcript_row_artifacts: Vec::new(),
            copy_button_hitboxes: Vec::new(),
            last_preview_bar_rect: None,
            preview_prev_x_range: None,
            preview_next_x_range: None,
            preview_copy_x_range: None,
            preview_full_x_range: None,
            preview_close_x_range: None,
            preview_full_copy_rect: None,
            stop_stream_rect: None,
            drag_anchor: None,
            drag_cursor: None,
            dragging: false,
            last_header_rect: Rect::default(),
            last_input_rect: Rect::default(),
            last_footer_rect: Rect::default(),
            last_specs_rect: None,
            last_models_rect: None,
            last_tips_rect: None,
            last_modal_rect: None,
            last_modal_list_rect: None,
            last_history_list_rect: None,
            last_new_chat_rect: None,
            header_hitboxes: Vec::new(),
            footer_hitboxes: Vec::new(),
            help_tab_hitboxes: Vec::new(),
            resizing_divider: None,
            last_full_area: Rect::default(),
            preview_split_pct: 46,
            live_pane_ratios: None,
            available_update: None,
            active_update_install: None,
            update_rx: None,
            update_check_manual: false,
            installed_update_bin: None,
            restart_after_update: None,
            pending_attachments: Vec::new(),
            attachment_jobs: Vec::new(),
            configured_providers: None,
            bug_action_rx: None,
            key_test_rx: None,
        };
        (client, tx, cmd_rx)
    }

    #[test]
    fn scrolling_up_during_stream_keeps_scroll_position() {
        let (mut client, tx, _cmd_rx) = make_test_client();
        client.snap.active_conversation_id = Some(1);
        client.snap.streaming = true;
        client.last_max_scroll = 50;
        client.scroll_offset = 50;

        client.scroll_chat_up(6);
        assert!(!client.auto_scroll);
        assert_eq!(client.scroll_offset, 44);

        tx.send(DaemonEvent::StreamDelta {
            conversation_id: 1,
            chunk: "more streaming tokens\n".into(),
        })
        .unwrap();
        client.poll_server();

        assert!(!client.auto_scroll);
        assert_eq!(client.scroll_offset, 44);
    }

    #[test]
    fn scrolling_down_to_bottom_re_enables_auto_scroll() {
        let (mut client, _tx, _cmd_rx) = make_test_client();
        client.last_max_scroll = 50;
        client.scroll_offset = 45;
        client.auto_scroll = false;

        client.scroll_chat_down(2);
        assert!(!client.auto_scroll);
        assert_eq!(client.scroll_offset, 47);

        client.scroll_chat_down(5);
        assert!(client.auto_scroll);
        assert_eq!(client.scroll_offset, 50);
    }

    #[test]
    fn client_mirrors_idle_stream_and_allows_switching_chats() {
        let (mut client, tx, mut cmd_rx) = make_test_client();

        // Idle on New chat (None) -> auto-follows incoming StreamStarted (conv 10)
        tx.send(DaemonEvent::StreamStarted {
            conversation_id: 10,
            title: "Chat 10".into(),
            model: "gpt-4o-mini".into(),
            user_prompt: "hello".into(),
            regenerate: false,
            auto_follow_idle: true,
        })
        .unwrap();
        tx.send(DaemonEvent::StreamDelta {
            conversation_id: 10,
            chunk: "streaming part".into(),
        })
        .unwrap();
        client.poll_server();

        assert_eq!(client.snap.active_conversation_id, Some(10));
        assert!(client.snap.streaming);
        assert_eq!(client.snap.streaming_reply, "streaming part");

        // Another chat (20) starts streaming -> stays on 10, marks 20 active
        tx.send(DaemonEvent::StreamStarted {
            conversation_id: 20,
            title: "Chat 20".into(),
            model: "gpt-4o-mini".into(),
            user_prompt: "bg prompt".into(),
            regenerate: false,
            auto_follow_idle: true,
        })
        .unwrap();
        client.poll_server();

        assert_eq!(client.snap.active_conversation_id, Some(10));
        assert!(client.snap.active_chat_ids.contains(&10));
        assert!(client.snap.active_chat_ids.contains(&20));

        // User switches to New chat (Ctrl+N) even while chat 10 is streaming
        client.handle_key(KeyCode::Char('n'), KeyModifiers::CONTROL);
        let sent = cmd_rx.try_recv().unwrap();
        assert!(matches!(
            sent,
            DaemonCmd::SelectConversation {
                conversation_id: None
            }
        ));
    }

    #[test]
    fn truncate_ellipsis_handles_bounds_and_unicode() {
        assert_eq!(truncate_ellipsis("hyprpilot", 20), "hyprpilot");
        assert_eq!(truncate_ellipsis("claude-3-7-sonnet", 10), "claude-3-…");
        assert_eq!(truncate_ellipsis("abcdef", 1), "…");
        assert_eq!(truncate_ellipsis("abcdef", 0), "");
        assert_eq!(truncate_ellipsis("✦ HyprPilot", 6), "✦ Hyp…");
        // Wide characters take two columns each.
        assert_eq!(truncate_ellipsis("日本語テキスト", 7), "日本語…");
    }

    #[test]
    fn edit_command_branches_from_the_chosen_prompt() {
        let (mut client, _tx, mut cmd_rx) = make_test_client();
        client.snap.active_conversation_id = Some(7);
        let msg = |role: &str, c: &str| WireMessage {
            role: role.into(),
            content: c.into(),
            model: None,
            stats: None,
        };
        client.snap.messages = vec![
            msg("user", "first"),
            msg("assistant", "a1"),
            msg("error", "[Error: boom]"),
            msg("user", "second"),
            msg("assistant", "a2"),
        ];
        client.execute_vim_command("edit");
        assert!(matches!(client.modal, Modal::EditPicker { .. }));
        client.handle_key(KeyCode::Char('1'), KeyModifiers::NONE);
        assert!(matches!(client.modal, Modal::None));
        assert_eq!(client.input, "first");
        assert_eq!(client.branch_target, Some((7, 0)));

        client.execute_vim_command("edit 2");
        assert_eq!(client.input, "second");
        // The local error row is not stored, so two saved messages precede prompt 2.
        assert_eq!(client.branch_target, Some((7, 2)));
        client.handle_insert_key(KeyCode::Enter);
        match cmd_rx.try_recv().unwrap() {
            DaemonCmd::BranchFrom {
                conversation_id,
                keep_messages,
                prompt,
                ..
            } => assert_eq!(
                (conversation_id, keep_messages, prompt.as_str()),
                (7, 2, "second")
            ),
            other => panic!("expected BranchFrom, got {other:?}"),
        }
        assert!(client.branch_target.is_none());

        client.execute_vim_command("edit 9");
        assert!(
            client
                .local_notice
                .as_deref()
                .unwrap_or("")
                .starts_with("Usage: :edit")
        );

        client.execute_vim_command("layout save focus");
        assert!(
            matches!(cmd_rx.try_recv().unwrap(), DaemonCmd::SaveLayout { name } if name == "focus")
        );
        client.execute_vim_command("layout 30 40 30");
        assert!(matches!(
            cmd_rx.try_recv().unwrap(),
            DaemonCmd::SetPaneRatios {
                ratios: [30, 40, 30]
            }
        ));
    }

    #[test]
    fn base64_matches_rfc4648_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn prewrap_counts_wrapped_rows_for_scroll_limits() {
        let long = "word ".repeat(40);
        let rows = prewrap_lines(vec![Line::from(long.clone())], 20);
        assert!(rows.len() >= 10, "{}", rows.len());
        assert_eq!(wrapped_row_count(&long, 20), rows.len());
        assert_eq!(wrapped_row_count("a\nb", 20), 2);
    }

    #[test]
    fn render_narrow_and_wide_panes_keep_hitboxes_within_bounds() {
        let (mut client, _tx, _cmd_rx) = make_test_client();
        client.snap.provider_name = "OpenRouter Very Long Provider Name".into();
        client.snap.model = "anthropic/claude-3.7-sonnet:thinking-very-long-id".into();
        client.snap.history = vec![WireConversation {
            id: 1,
            title: "Very long conversation title that must truncate cleanly in narrow sidebar"
                .into(),
            updated_at: String::new(),
            model: client.snap.model.clone(),
            pinned: false,
            is_branch: false,
        }];
        client.snap.active_conversation_id = Some(1);
        client.snap.active_chat_ids = vec![1, 2];
        client.snap.messages = vec![
            WireMessage {
                role: "user".into(),
                content: "Check layout".into(),
                model: None,
                stats: None,
            },
            WireMessage {
                role: "assistant".into(),
                content: "```rust\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\n```".into(),
                model: None,
                stats: None,
            },
        ];
        client.preview_artifacts = extract_artifacts(&client.snap.messages);

        // 1. Narrow Zen layout (80x24): header & footer hitboxes must stay inside rects
        let backend_narrow = ratatui::backend::TestBackend::new(80, 24);
        let mut term_narrow = ratatui::Terminal::new(backend_narrow).unwrap();
        term_narrow.draw(|f| client.render(f)).unwrap();

        let hdr = client.last_header_rect;
        assert!(!client.header_hitboxes.is_empty());
        for &(x0, x1, _) in &client.header_hitboxes {
            assert!(
                x0 >= hdr.x && x1 <= hdr.x + hdr.width,
                "header hitbox ({x0}..{x1}) outside {:?}",
                hdr
            );
        }
        let ftr = client.last_footer_rect;
        assert!(!client.footer_hitboxes.is_empty());
        for &(x0, x1, _) in &client.footer_hitboxes {
            assert!(
                x0 >= ftr.x && x1 <= ftr.x + ftr.width,
                "footer hitbox ({x0}..{x1}) outside {:?}",
                ftr
            );
        }
        assert!(client.copy_button_hitboxes.len() >= 2);

        // 2. Wide 3-pane layout with Preview open (160x44): preview bar sits cleanly inside right pane
        client.snap.zen_mode = false;
        client.preview_open = true;
        let backend_wide = ratatui::backend::TestBackend::new(160, 44);
        let mut term_wide = ratatui::Terminal::new(backend_wide).unwrap();
        term_wide.draw(|f| client.render(f)).unwrap();

        let rr = client
            .last_right_rect
            .expect("right inspector pane visible");
        let pbar = client.last_preview_bar_rect.expect("preview bar rect set");
        assert!(pbar.x >= rr.x && pbar.x + pbar.width <= rr.x + rr.width);
        let (cx0, cx1) = client.preview_copy_x_range.expect("copy x range set");
        assert!(cx0 >= pbar.x && cx1 <= pbar.x + pbar.width && cx0 < cx1);
    }

    #[test]
    fn all_modals_and_history_sidebar_render_with_valid_hitboxes() {
        let (mut client, _tx, _cmd_rx) = make_test_client();
        client.snap.zen_mode = false;
        client.snap.providers = vec![("p1".into(), "OpenRouter".into(), "model-a".into())];
        client.snap.models = vec!["test-model".into(), "llama-3:free".into()];
        client.snap.history = vec![
            WireConversation {
                id: 1,
                title: "First Saved Chat With Long Name".into(),
                updated_at: String::new(),
                model: "test-model".into(),
                pinned: false,
                is_branch: false,
            },
            WireConversation {
                id: 2,
                title: "Active Generating Chat".into(),
                updated_at: String::new(),
                model: "llama-3:free".into(),
                pinned: false,
                is_branch: false,
            },
        ];
        client.snap.active_conversation_id = Some(1);
        client.snap.active_chat_ids = vec![2];

        let backend = ratatui::backend::TestBackend::new(160, 44);
        let mut term = ratatui::Terminal::new(backend).unwrap();

        // Sidebar [+ New Chat] & list rects recorded on wide layout
        term.draw(|f| client.render(f)).unwrap();
        let lr = client.last_left_rect.expect("left sidebar visible");
        let ncr = client.last_new_chat_rect.expect("new chat pill rect");
        let hlr = client.last_history_list_rect.expect("history list rect");
        assert!(ncr.y > lr.y && ncr.y < hlr.y);
        assert!(hlr.y >= lr.y + 3 && hlr.x > lr.x);

        // Help modal across all 5 tabs (plus narrow 80x24 tab strip check)
        for tab_idx in 0..=4 {
            client.modal = Modal::Help {
                tab: tab_idx,
                selected: 2,
                scroll: 0,
                awaiting_key: false,
            };
            term.draw(|f| client.render(f)).unwrap();
            let mr = client.last_modal_rect.expect("help modal rect");
            assert_eq!(client.help_tab_hitboxes.len(), 5);
            for &(_, x0, x1, _) in &client.help_tab_hitboxes {
                assert!(x0 > mr.x && x1 < mr.x + mr.width);
            }
            if tab_idx == 4 {
                assert!(client.last_modal_list_rect.is_some());
            }
        }

        // Remaining modals: Provider, Model, History, ModelSpecs, PreviewFull, MarkdownViewer, MarkdownPicker, CopyPicker, CopyLines
        let modals = vec![
            Modal::Provider(ListState::default()),
            Modal::Model(ListState::default()),
            Modal::History(ListState::default()),
            Modal::ModelSpecs { scroll: 0 },
            Modal::PreviewFull {
                title: "Snippet".into(),
                content: "fn main() {}".into(),
                lines: vec![Line::from("fn main() {}")],
                scroll: 0,
            },
            Modal::MarkdownViewer {
                title: "README.md".into(),
                lines: vec![Line::from("# Heading")],
                scroll: 0,
            },
            Modal::MarkdownPicker {
                files: vec!["README.md".into()],
                list_state: ListState::default(),
                path_input: String::new(),
            },
            Modal::CopyPicker {
                sections: vec![CopySection {
                    kind: "CODE",
                    label: "main".into(),
                    content: "fn main() {}".into(),
                }],
                list_state: ListState::default(),
                raw_reply: "fn main() {}".into(),
            },
            Modal::CopyLines {
                lines: vec!["line 1".into(), "line 2".into()],
                cursor: 1,
                anchor: Some(0),
                scroll: 0,
            },
            Modal::Update {
                state: UpdateModalState::Available(hyprpilot::updater::UpdateInfo {
                    current_version: "0.14.0".into(),
                    latest_version: "0.21.0".into(),
                    tag_name: "v0.21.0".into(),
                    release_url: "https://github.com/noorulislam770/hyprpilot/releases/tag/v0.21.0"
                        .into(),
                    release_notes: "- Live Web Browsing".into(),
                    skipped_releases: vec![hyprpilot::updater::ReleaseNoteEntry {
                        tag_name: "v0.21.0".into(),
                        version: "0.21.0".into(),
                        published_at: "2026-12-12T03:00:00Z".into(),
                        body: "- Live Web Browsing".into(),
                    }],
                    cumulative_changelog:
                        "## v0.21.0\n- Live Web Browsing\n\n## v0.20.0\n- Visual Overhaul".into(),
                    tarball_url: None,
                    tarball_name: None,
                    checksums_url: None,
                }),
                scroll: 0,
            },
        ];
        for m in modals {
            client.modal = m;
            term.draw(|f| client.render(f)).unwrap();
            assert!(client.last_modal_rect.is_some());
        }
    }

    #[test]
    fn tui_config_search_cursor_and_fenced_copy_work_accurately() {
        let (mut client, tx, mut cmd_rx) = make_test_client();

        // 1. start_mode="normal" applies on first GlobalSnapshot
        tx.send(DaemonEvent::GlobalSnapshot(
            hyprpilot::daemon::GlobalState {
                active_provider_id: "p1".into(),
                provider_name: "Test".into(),
                provider_kind: "openai".into(),
                provider_auth: "api".into(),
                provider_base_url: "http://localhost".into(),
                model: "test-model".into(),
                linux_quick_mode: false,
                agent_mode: false,
                web_search_enabled: false,
                auto_failover: false,
                failover_provider_order: Vec::new(),
                smart_context: false,
                workspace_context: true,
                adaptive_profile: true,
                user_profile_summary: String::new(),
                user_profile_notes: String::new(),
                use_os_keyring: false,
                mcp_servers_count: 0,
                mcp_tools_count: 0,
                pending_agent_prompt: None,
                providers: Vec::new(),
                models: Vec::new(),
                history: Vec::new(),
                tui_config: hyprpilot::storage::config::TuiConfig {
                    start_mode: "normal".into(),
                    show_tips: false,
                    ..hyprpilot::storage::config::TuiConfig::default()
                },
                active_streams: Vec::new(),
                status: "Ready".into(),
            },
        ))
        .unwrap();
        client.poll_server();
        assert_eq!(client.vim_mode, VimMode::Normal);
        assert!(!client.snap.show_tips);

        // 2. show_tips=false omits tips box
        client.snap.zen_mode = false;
        let backend = ratatui::backend::TestBackend::new(160, 44);
        let mut term = ratatui::Terminal::new(backend).unwrap();
        term.draw(|f| client.render(f)).unwrap();
        assert!(client.last_tips_rect.is_none());

        // 3. Cursor editing, Shift+Enter newline, and Ctrl+M model switcher in Insert mode
        client.vim_mode = VimMode::Insert;
        client.handle_key(KeyCode::Char('a'), KeyModifiers::NONE);
        client.handle_key(KeyCode::Char('c'), KeyModifiers::NONE);
        client.handle_key(KeyCode::Left, KeyModifiers::NONE);
        client.handle_key(KeyCode::Char('b'), KeyModifiers::NONE);
        assert_eq!(client.input, "abc");
        client.handle_key(KeyCode::Enter, KeyModifiers::SHIFT);
        client.handle_key(KeyCode::Char('d'), KeyModifiers::NONE);
        assert_eq!(client.input, "ab\ndc");
        client.handle_key(KeyCode::Char('m'), KeyModifiers::CONTROL);
        assert!(
            matches!(client.modal, Modal::Model { .. }),
            "Ctrl+M in Insert mode should open the Model modal instead of inserting a newline"
        );
        assert_eq!(client.input, "ab\ndc");
        client.handle_key(KeyCode::Esc, KeyModifiers::NONE);
        assert!(matches!(client.modal, Modal::None));

        // 4. Short + long fenced blocks align 1:1 with [Copy] hitboxes
        client.snap.messages = vec![WireMessage {
            role: "assistant".into(),
            content: "Short:\n```sh\necho hi\n```\nLong:\n```rust\nfn one() {}\nfn two() {}\nfn three() {}\nfn four() {}\n```".into(),
            model: None,
            stats: None,
        }];
        client.snap.zen_mode = true;
        term.draw(|f| client.render(f)).unwrap();
        let copies: Vec<&str> = client
            .copy_button_hitboxes
            .iter()
            .map(|(_, _, _, txt)| txt.as_str())
            .collect();
        assert!(
            copies.contains(&"echo hi"),
            "missing short block copy: {copies:?}"
        );
        assert!(copies.iter().any(|c| c.contains("fn four()")));

        // 5. Search Enter lands on match 1/N (index 0), not match 2/N
        client.handle_key(KeyCode::Esc, KeyModifiers::NONE);
        client.handle_key(KeyCode::Char('/'), KeyModifiers::NONE);
        for c in "fn ".chars() {
            client.handle_key(KeyCode::Char(c), KeyModifiers::NONE);
        }
        assert!(client.search_matches.len() >= 2);
        client.handle_key(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(client.search_match_idx, 0);

        // 6. Custom keybinds in Normal mode dispatch dynamically
        client.snap.keybinds.toggle_preview = "v".into();
        client.handle_key(KeyCode::Char('v'), KeyModifiers::NONE);
        assert!(client.preview_open);
        while cmd_rx.try_recv().is_ok() {}
    }

    #[test]
    fn holo_modal_opens_filters_navigates_and_renders_braille_canvas() {
        let (mut client, _, _) = make_test_client();
        let backend = ratatui::backend::TestBackend::new(112, 34);
        let mut term = ratatui::Terminal::new(backend).unwrap();

        let nodes = vec![
            hyprpilot::agent::ToolTraceNode {
                step: 1,
                tool: "run_shell".into(),
                summary: "wg show".into(),
                purpose: "Inspect WireGuard tunnel".into(),
                status: "ok".into(),
                turn: 1,
                domain: "sys".into(),
                risk: "auto".into(),
                target: "localhost".into(),
                args_preview: "{\"command\":\"wg show\"}".into(),
                output_preview: "interface: wg0".into(),
                output_bytes: 14,
                duration_ms: Some(42),
                ..Default::default()
            },
            hyprpilot::agent::ToolTraceNode {
                step: 2,
                tool: "ssh_run".into(),
                summary: "SSH ops@10.0.0.5: uname -a".into(),
                purpose: "Verify remote kernel".into(),
                status: "running".into(),
                turn: 2,
                domain: "ssh".into(),
                risk: "approval".into(),
                target: "ops@10.0.0.5".into(),
                duration_ms: None,
                ..Default::default()
            },
        ];
        let trace_block = hyprpilot::agent::format_tool_trace_block(&nodes).unwrap();
        client.snap.messages = vec![WireMessage {
            role: "assistant".into(),
            content: format!("Completed inspection.{trace_block}"),
            model: Some("test-model".into()),
            stats: None,
        }];

        client.execute_vim_command("holo");
        assert!(matches!(client.modal, Modal::HoloGraph { selected: 2, .. }));
        term.draw(|f| client.render(f)).unwrap();

        let buf_text: String = term
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(buf_text.contains("TACTICAL HOLOTABLE"));
        assert!(buf_text.contains("TELEMETRY INSPECTOR"));
        assert!(buf_text.contains("Verify remote kernel"));

        // Step left back to node 1 then AI CORE, cycle filter, close
        client.handle_key(KeyCode::Left, KeyModifiers::NONE);
        assert!(matches!(client.modal, Modal::HoloGraph { selected: 1, .. }));
        client.handle_key(KeyCode::Left, KeyModifiers::NONE);
        assert!(matches!(client.modal, Modal::HoloGraph { selected: 0, .. }));
        term.draw(|f| client.render(f)).unwrap();

        client.handle_key(KeyCode::Char('f'), KeyModifiers::NONE);
        assert!(matches!(client.modal, Modal::HoloGraph { domain_filter: 1, .. }));
        client.handle_key(KeyCode::Esc, KeyModifiers::NONE);
        assert!(matches!(client.modal, Modal::None));

        // Ctrl+T works from Insert mode cleanly without typing 't'
        client.vim_mode = VimMode::Insert;
        client.handle_key(KeyCode::Char('t'), KeyModifiers::CONTROL);
        assert!(matches!(client.modal, Modal::HoloGraph { .. }));
        assert!(client.input.is_empty());
    }
}

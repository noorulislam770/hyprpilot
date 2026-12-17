//! CommonMark / GFM Markdown renderer for Ratatui `Line`s and 24-bit ANSI terminal output.

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use std::fmt::Write as _;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Renders CommonMark / GFM Markdown into colorful Ratatui `Line`s.
/// `line_prefix` (if provided) is prepended to every output line (e.g. a colored quote bar).
/// [`render_markdown_lines`] with a small per-thread memo keyed by (content, prefix, width).
///
/// The TUI redraws every ~45 ms; re-parsing every stored message each frame made long
/// transcripts sluggish. Finished messages never change, so their lines are reused until the
/// width changes. The memo is bounded and simply cleared when full.
pub fn render_markdown_lines_cached(
    input: &str,
    line_prefix: Option<Span<'static>>,
    max_width: usize,
) -> Vec<Line<'static>> {
    render_markdown_lines_cached_with_options(input, line_prefix, max_width, false)
}

pub fn render_markdown_lines_cached_with_options(
    input: &str,
    line_prefix: Option<Span<'static>>,
    max_width: usize,
    compact_tool_cards: bool,
) -> Vec<Line<'static>> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::hash::{Hash, Hasher};
    const MAX_ENTRIES: usize = 512;
    thread_local! {
        static MEMO: RefCell<HashMap<u64, Vec<Line<'static>>>> = RefCell::new(HashMap::new());
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    input.hash(&mut h);
    line_prefix.as_ref().map(|p| p.content.to_string()).hash(&mut h);
    max_width.hash(&mut h);
    compact_tool_cards.hash(&mut h);
    let key = h.finish();
    if let Some(hit) = MEMO.with(|m| m.borrow().get(&key).cloned()) {
        return hit;
    }
    let lines = render_markdown_lines_with_options(input, line_prefix, max_width, compact_tool_cards);
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= MAX_ENTRIES {
            m.clear();
        }
        m.insert(key, lines.clone());
    });
    lines
}

pub fn render_markdown_lines(
    input: &str,
    line_prefix: Option<Span<'static>>,
    max_width: usize,
) -> Vec<Line<'static>> {
    render_markdown_lines_with_options(input, line_prefix, max_width, false)
}

pub fn render_markdown_lines_with_options(
    input: &str,
    line_prefix: Option<Span<'static>>,
    max_width: usize,
    compact_tool_cards: bool,
) -> Vec<Line<'static>> {
    render_markdown_lines_with_trace_anim(input, line_prefix, max_width, compact_tool_cards, None)
}

pub fn render_markdown_lines_with_trace_anim(
    input: &str,
    line_prefix: Option<Span<'static>>,
    max_width: usize,
    compact_tool_cards: bool,
    anim_tick: Option<usize>,
) -> Vec<Line<'static>> {
    let opts_all = {
        let mut opts = Options::empty();
        opts.insert(Options::ENABLE_TABLES);
        opts.insert(Options::ENABLE_STRIKETHROUGH);
        opts.insert(Options::ENABLE_TASKLISTS);
        opts
    };

    let events: Vec<Event<'_>> = Parser::new_ext(input, opts_all).collect();
    let mut r = Renderer {
        out: Vec::new(),
        prefix: line_prefix,
        max_width: max_width.max(20),
        cur_spans: Vec::new(),
        bold: false,
        italic: false,
        strike: false,
        heading: None,
        blockquote_depth: 0,
        list_stack: Vec::new(),
        pending_list_marker: None,
        in_code_block: false,
        code_lang: String::new(),
        code_buf: String::new(),
        in_table: false,
        table_header: Vec::new(),
        table_rows: Vec::new(),
        cur_row: Vec::new(),
        cur_cell: String::new(),
        in_table_head: false,
        link_url: None,
        compact_tool_cards,
        anim_tick,
    };

    let mut i = 0;
    while i < events.len() {
        if let Some((card, next_i)) = try_consume_tool_card(&events, i) {
            r.emit_tool_card(&card, compact_tool_cards);
            i = next_i;
            continue;
        }
        r.handle_event(events[i].clone());
        i += 1;
    }
    if r.in_code_block {
        let code = std::mem::take(&mut r.code_buf);
        for line in code.lines() {
            r.emit_code_line(line);
        }
        r.in_code_block = false;
    } else if r.in_table {
        r.in_table = false;
        r.render_table();
    } else {
        r.flush_line();
    }
    // Trim trailing empty blank lines
    while r.out.last().is_some_and(|l| l.spans.is_empty() || l.width() == 0) {
        r.out.pop();
    }
    r.out
}

/// Renders Markdown to a 24-bit/ANSI colored string suitable for printing to stdout.
pub fn render_markdown_ansi(input: &str, max_width: usize) -> String {
    let lines = render_markdown_lines(input, None, max_width);
    lines_to_ansi(&lines)
}

pub fn lines_to_ansi(lines: &[Line<'_>]) -> String {
    let mut out = String::new();
    for line in lines {
        for span in &line.spans {
            let has_style = span.style.fg.is_some()
                || span.style.bg.is_some()
                || !span.style.add_modifier.is_empty();
            if has_style {
                write_ansi_prefix(&mut out, span.style);
                out.push_str(&span.content);
                out.push_str("\x1b[0m");
            } else {
                out.push_str(&span.content);
            }
        }
        out.push('\n');
    }
    out
}

fn write_ansi_prefix(out: &mut String, style: Style) {
    out.push_str("\x1b[");
    let mut first = true;
    let mut push_code = |code: &str| {
        if !first {
            out.push(';');
        }
        first = false;
        out.push_str(code);
    };

    if style.add_modifier.contains(Modifier::BOLD) {
        push_code("1");
    }
    if style.add_modifier.contains(Modifier::ITALIC) {
        push_code("3");
    }
    if style.add_modifier.contains(Modifier::UNDERLINED) {
        push_code("4");
    }
    if style.add_modifier.contains(Modifier::CROSSED_OUT) {
        push_code("9");
    }
    if let Some(fg) = style.fg {
        let code = color_to_ansi(fg, false);
        push_code(&code);
    }
    if let Some(bg) = style.bg {
        let code = color_to_ansi(bg, true);
        push_code(&code);
    }
    out.push('m');
}

fn color_to_ansi(c: Color, is_bg: bool) -> String {
    let base = if is_bg { 40 } else { 30 };
    let bright = if is_bg { 100 } else { 90 };
    match c {
        Color::Black => format!("{base}"),
        Color::Red => format!("{}", base + 1),
        Color::Green => format!("{}", base + 2),
        Color::Yellow => format!("{}", base + 3),
        Color::Blue => format!("{}", base + 4),
        Color::Magenta => format!("{}", base + 5),
        Color::Cyan => format!("{}", base + 6),
        Color::Gray => format!("{}", base + 7),
        Color::DarkGray => format!("{bright}"),
        Color::LightRed => format!("{}", bright + 1),
        Color::LightGreen => format!("{}", bright + 2),
        Color::LightYellow => format!("{}", bright + 3),
        Color::LightBlue => format!("{}", bright + 4),
        Color::LightMagenta => format!("{}", bright + 5),
        Color::LightCyan => format!("{}", bright + 6),
        Color::White => format!("{}", bright + 7),
        Color::Rgb(r, g, b) => {
            let prefix = if is_bg { 48 } else { 38 };
            format!("{prefix};2;{r};{g};{b}")
        }
        _ => format!("{}", base + 7),
    }
}

enum ToolStatusKind {
    Ok,
    Blocked,
    Rejected,
    Failed,
}

struct ParsedToolCard {
    status: ToolStatusKind,
    verb: &'static str,
    summary: String,
    lang: String,
    output: Option<String>,
    no_output: bool,
}

fn try_consume_tool_card(events: &[Event<'_>], start: usize) -> Option<(ParsedToolCard, usize)> {
    if !matches!(events.get(start), Some(Event::Start(Tag::Paragraph))) {
        return None;
    }
    let mut end_para = None;
    let mut para_text = String::new();
    for (idx, ev) in events.iter().enumerate().skip(start + 1) {
        match ev {
            Event::End(TagEnd::Paragraph) => {
                end_para = Some(idx);
                break;
            }
            Event::Text(t) | Event::Code(t) => para_text.push_str(t),
            Event::SoftBreak => para_text.push(' '),
            Event::Start(Tag::Strong | Tag::Emphasis)
            | Event::End(TagEnd::Strong | TagEnd::Emphasis) => {}
            _ => return None,
        }
    }
    let end_para = end_para?;
    let trimmed = para_text.trim();
    let (status, verb, summary) = if let Some(s) = trimmed.strip_prefix("✓ Ran · ") {
        (ToolStatusKind::Ok, "Ran", s.trim().to_string())
    } else if let Some(s) = trimmed.strip_prefix("⛔ Blocked · ") {
        (ToolStatusKind::Blocked, "Blocked", s.trim().to_string())
    } else if let Some(s) = trimmed.strip_prefix("✕ Rejected · ") {
        (ToolStatusKind::Rejected, "Rejected", s.trim().to_string())
    } else if let Some(s) = trimmed.strip_prefix("✕ Failed · ") {
        (ToolStatusKind::Failed, "Failed", s.trim().to_string())
    } else {
        return None;
    };

    let mut next_i = end_para + 1;
    let mut lang = String::new();
    let mut output = None;
    let mut no_output = false;

    match events.get(next_i) {
        Some(Event::Start(Tag::CodeBlock(kind))) => {
            lang = match kind {
                CodeBlockKind::Fenced(l) => l.trim().to_ascii_lowercase(),
                CodeBlockKind::Indented => String::new(),
            };
            let mut buf = String::new();
            let mut j = next_i + 1;
            while j < events.len() {
                match &events[j] {
                    Event::End(TagEnd::CodeBlock) => {
                        j += 1;
                        break;
                    }
                    Event::Text(t) => buf.push_str(t),
                    _ => {}
                }
                j += 1;
            }
            output = Some(buf);
            next_i = j;
        }
        Some(Event::Start(Tag::BlockQuote(_))) => {
            let mut q_text = String::new();
            let mut j = next_i + 1;
            let mut closed = false;
            while j < events.len() {
                match &events[j] {
                    Event::End(TagEnd::BlockQuote(_)) => {
                        j += 1;
                        closed = true;
                        break;
                    }
                    Event::Text(t) | Event::Code(t) => q_text.push_str(t),
                    _ => {}
                }
                j += 1;
            }
            if closed && q_text.trim() == "(no output)" {
                no_output = true;
                next_i = j;
            }
        }
        _ => {}
    }

    Some((
        ParsedToolCard {
            status,
            verb,
            summary,
            lang,
            output,
            no_output,
        },
        next_i,
    ))
}

fn diff_line_style(line: &str) -> Style {
    if line.starts_with("+++") || line.starts_with("---") || line.starts_with("diff ") || line.starts_with("index ") {
        Style::default()
            .fg(Color::Rgb(232, 186, 98))
            .add_modifier(Modifier::BOLD)
    } else if line.starts_with("@@") {
        Style::default()
            .fg(Color::Rgb(105, 190, 225))
            .add_modifier(Modifier::BOLD)
    } else if line.starts_with('+') {
        Style::default().fg(Color::Rgb(118, 208, 152))
    } else if line.starts_with('-') {
        Style::default().fg(Color::Rgb(244, 168, 142))
    } else {
        Style::default().fg(Color::Rgb(186, 198, 218))
    }
}

enum ListKind {
    Unordered,
    Ordered(u64),
}

struct Renderer {
    out: Vec<Line<'static>>,
    prefix: Option<Span<'static>>,
    max_width: usize,
    cur_spans: Vec<Span<'static>>,
    bold: bool,
    italic: bool,
    strike: bool,
    heading: Option<HeadingLevel>,
    blockquote_depth: usize,
    list_stack: Vec<ListKind>,
    pending_list_marker: Option<Vec<Span<'static>>>,
    in_code_block: bool,
    code_lang: String,
    code_buf: String,
    in_table: bool,
    table_header: Vec<String>,
    table_rows: Vec<Vec<String>>,
    cur_row: Vec<String>,
    cur_cell: String,
    in_table_head: bool,
    link_url: Option<String>,
    compact_tool_cards: bool,
    anim_tick: Option<usize>,
}

impl Renderer {
    fn handle_event(&mut self, ev: Event<'_>) {
        match ev {
            Event::Start(tag) => self.start_tag(tag),
            Event::End(tag) => self.end_tag(tag),
            Event::Text(text) => self.push_text(&text),
            Event::Code(code) => self.push_inline_code(&code),
            Event::SoftBreak => {
                if self.in_table {
                    self.cur_cell.push(' ');
                } else {
                    self.push_text(" ");
                }
            }
            Event::HardBreak => {
                if self.in_table {
                    self.cur_cell.push(' ');
                } else {
                    self.flush_line();
                }
            }
            Event::Rule => {
                self.flush_line();
                let w = self.max_width.saturating_sub(6).clamp(12, 64);
                self.emit_line(vec![Span::styled(
                    "─".repeat(w),
                    Style::default().fg(Color::Rgb(82, 96, 128)),
                )]);
                self.emit_blank();
            }
            Event::TaskListMarker(checked) => {
                let marker = if checked {
                    Span::styled(
                        "[✓] ",
                        Style::default()
                            .fg(Color::Rgb(118, 208, 152))
                            .add_modifier(Modifier::BOLD),
                    )
                } else {
                    Span::styled("[ ] ", Style::default().fg(Color::Rgb(140, 152, 174)))
                };
                if let Some(ref mut pending) = self.pending_list_marker {
                    // Replace bullet with task checkbox
                    if pending.len() >= 2 {
                        pending.pop();
                    }
                    pending.push(marker);
                } else {
                    self.ensure_line_prefix();
                    self.cur_spans.push(marker);
                }
            }
            Event::Html(html) | Event::InlineHtml(html) => {
                let t = html.trim();
                if !t.is_empty() {
                    self.push_text(t);
                }
            }
            _ => {}
        }
    }

    fn start_tag(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Heading { level, .. } => {
                self.flush_line();
                self.heading = Some(level);
            }
            Tag::Paragraph => {
                // Keep list item paragraph inline with its bullet
                if self.pending_list_marker.is_none() {
                    self.flush_line();
                }
            }
            Tag::BlockQuote(_) => {
                self.flush_line();
                self.blockquote_depth += 1;
            }
            Tag::CodeBlock(kind) => {
                self.flush_line();
                self.in_code_block = true;
                self.code_buf.clear();
                let lang = match kind {
                    CodeBlockKind::Fenced(l) => l.trim().to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code_lang = lang.to_ascii_lowercase();
                if self.code_lang != "hyprpilot-trace" {
                    let label = if lang.is_empty() { "code" } else { lang.as_str() };
                    self.emit_line(vec![Span::styled(
                        format!(" {label} "),
                        Style::default()
                            .bg(Color::Rgb(34, 46, 66))
                            .fg(Color::Rgb(130, 195, 240))
                            .add_modifier(Modifier::BOLD),
                    )]);
                }
            }
            Tag::List(start) => {
                self.flush_line();
                match start {
                    Some(n) => self.list_stack.push(ListKind::Ordered(n)),
                    None => self.list_stack.push(ListKind::Unordered),
                }
            }
            Tag::Item => {
                self.flush_line();
                let depth = self.list_stack.len().saturating_sub(1);
                let indent = "  ".repeat(depth);
                let marker = match self.list_stack.last_mut() {
                    Some(ListKind::Ordered(n)) => {
                        let s = format!("{n}. ");
                        *n += 1;
                        Span::styled(
                            s,
                            Style::default()
                                .fg(Color::Rgb(232, 186, 98))
                                .add_modifier(Modifier::BOLD),
                        )
                    }
                    _ => {
                        let sym = match depth % 3 {
                            0 => "• ",
                            1 => "◦ ",
                            _ => "▪ ",
                        };
                        Span::styled(sym, Style::default().fg(Color::Rgb(105, 190, 225)))
                    }
                };
                self.pending_list_marker = Some(vec![Span::raw(indent), marker]);
            }
            Tag::Emphasis => self.italic = true,
            Tag::Strong => self.bold = true,
            Tag::Strikethrough => self.strike = true,
            Tag::Link { dest_url, .. } => {
                self.link_url = Some(dest_url.to_string());
            }
            Tag::Table(_) => {
                self.flush_line();
                self.in_table = true;
                self.table_header.clear();
                self.table_rows.clear();
            }
            Tag::TableHead => {
                self.in_table_head = true;
                self.cur_row.clear();
            }
            Tag::TableRow => {
                self.cur_row.clear();
            }
            Tag::TableCell => {
                self.cur_cell.clear();
            }
            _ => {}
        }
    }

    fn end_tag(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Heading(_) => {
                self.flush_line();
                self.heading = None;
                self.emit_blank();
            }
            TagEnd::Paragraph => {
                self.flush_line();
                if self.list_stack.is_empty() {
                    self.emit_blank();
                }
            }
            TagEnd::BlockQuote(_) => {
                self.flush_line();
                self.blockquote_depth = self.blockquote_depth.saturating_sub(1);
                if self.blockquote_depth == 0 {
                    self.emit_blank();
                }
            }
            TagEnd::CodeBlock => {
                let code = std::mem::take(&mut self.code_buf);
                if self.code_lang == "hyprpilot-trace" {
                    if let Ok(nodes) =
                        serde_json::from_str::<Vec<crate::agent::ToolTraceNode>>(&code)
                    {
                        if !nodes.is_empty() {
                            self.emit_tool_trace(&nodes, self.compact_tool_cards);
                        } else {
                            for line in code.lines() {
                                self.emit_code_line(line);
                            }
                        }
                    } else {
                        for line in code.lines() {
                            self.emit_code_line(line);
                        }
                    }
                } else {
                    for line in code.lines() {
                        self.emit_code_line(line);
                    }
                }
                self.in_code_block = false;
                self.code_lang.clear();
                self.emit_blank();
            }
            TagEnd::List(_) => {
                self.flush_line();
                self.list_stack.pop();
                if self.list_stack.is_empty() {
                    self.emit_blank();
                }
            }
            TagEnd::Item => {
                self.flush_line();
                self.pending_list_marker = None;
            }
            TagEnd::Emphasis => self.italic = false,
            TagEnd::Strong => self.bold = false,
            TagEnd::Strikethrough => self.strike = false,
            TagEnd::Link => {
                if let Some(url) = self.link_url.take() {
                    if !url.is_empty() && !self.in_table {
                        self.cur_spans.push(Span::styled(
                            format!(" ({url})"),
                            Style::default().fg(Color::Rgb(140, 152, 174)),
                        ));
                    }
                }
            }
            TagEnd::TableCell => {
                let cell = std::mem::take(&mut self.cur_cell).trim().to_string();
                self.cur_row.push(cell);
            }
            TagEnd::TableHead => {
                self.in_table_head = false;
                self.table_header = std::mem::take(&mut self.cur_row);
            }
            TagEnd::TableRow => {
                if !self.in_table_head {
                    let row = std::mem::take(&mut self.cur_row);
                    self.table_rows.push(row);
                }
            }
            TagEnd::Table => {
                self.in_table = false;
                self.render_table();
                self.emit_blank();
            }
            _ => {}
        }
    }

    fn current_style(&self) -> Style {
        let mut style = if let Some(level) = self.heading {
            let color = match level {
                HeadingLevel::H1 => Color::Rgb(217, 119, 87),
                HeadingLevel::H2 => Color::Rgb(105, 190, 225),
                HeadingLevel::H3 => Color::Rgb(196, 148, 232),
                _ => Color::Rgb(232, 186, 98),
            };
            Style::default().fg(color).add_modifier(Modifier::BOLD)
        } else if self.link_url.is_some() {
            Style::default()
                .fg(Color::Rgb(105, 190, 225))
                .add_modifier(Modifier::UNDERLINED)
        } else if self.blockquote_depth > 0 {
            Style::default()
                .fg(Color::Rgb(175, 195, 220))
                .add_modifier(Modifier::ITALIC)
        } else {
            Style::default().fg(Color::Rgb(230, 235, 245))
        };

        if self.bold {
            style = style.add_modifier(Modifier::BOLD);
            if self.heading.is_none() && self.link_url.is_none() {
                style = style.fg(Color::Rgb(236, 240, 246));
            }
        }
        if self.italic {
            style = style.add_modifier(Modifier::ITALIC);
        }
        if self.strike {
            style = style
                .fg(Color::Rgb(140, 152, 174))
                .add_modifier(Modifier::CROSSED_OUT);
        }
        style
    }

    fn ensure_line_prefix(&mut self) {
        if self.cur_spans.is_empty() {
            if self.blockquote_depth > 0 {
                let bars = "▎ ".repeat(self.blockquote_depth);
                self.cur_spans
                    .push(Span::styled(bars, Style::default().fg(Color::Rgb(76, 116, 156))));
            }
            if let Some(marker) = self.pending_list_marker.take() {
                self.cur_spans.extend(marker);
            } else if self.heading.is_some() {
                // Keep headings clean without list indentation
            }
        }
    }

    fn push_text(&mut self, text: &str) {
        if self.in_code_block {
            self.code_buf.push_str(text);
            return;
        }
        if self.in_table {
            self.cur_cell.push_str(text);
            return;
        }
        self.ensure_line_prefix();
        let style = self.current_style();
        self.cur_spans.push(Span::styled(text.to_string(), style));
    }

    fn push_inline_code(&mut self, code: &str) {
        if self.in_table {
            self.cur_cell.push_str(code);
            return;
        }
        self.ensure_line_prefix();
        self.cur_spans.push(Span::styled(
            format!(" {code} "),
            Style::default()
                .bg(Color::Rgb(30, 38, 54))
                .fg(Color::Rgb(232, 186, 98)),
        ));
    }

    fn flush_line(&mut self) {
        if !self.cur_spans.is_empty() {
            let spans = std::mem::take(&mut self.cur_spans);
            self.emit_line(spans);
        }
    }

    fn emit_line(&mut self, mut spans: Vec<Span<'static>>) {
        if let Some(ref pfx) = self.prefix {
            let mut full = Vec::with_capacity(spans.len() + 1);
            full.push(pfx.clone());
            full.extend(spans);
            spans = full;
        }
        self.out.push(Line::from(spans));
    }

    fn emit_blank(&mut self) {
        let already_blank = self.out.last().is_some_and(|l| {
            let prefix_only = self.prefix.as_ref().map(|p| p.width()).unwrap_or(0);
            l.width() <= prefix_only
        });
        if !self.out.is_empty() && !already_blank {
            self.emit_line(Vec::new());
        }
    }

    fn emit_tool_card(&mut self, card: &ParsedToolCard, compact: bool) {
        self.flush_line();
        let dot_color = match card.status {
            ToolStatusKind::Ok => Color::Rgb(118, 208, 152),
            ToolStatusKind::Blocked => Color::Rgb(232, 186, 98),
            ToolStatusKind::Rejected | ToolStatusKind::Failed => Color::Rgb(244, 168, 142),
        };
        let mut header_spans = vec![
            Span::styled(
                "● ",
                Style::default().fg(dot_color).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                card.verb,
                Style::default()
                    .fg(Color::Rgb(236, 240, 246))
                    .add_modifier(Modifier::BOLD),
            ),
        ];
        if !card.summary.is_empty() {
            header_spans.push(Span::raw("  "));
            header_spans.push(Span::styled(
                card.summary.clone(),
                Style::default().fg(Color::Rgb(168, 180, 198)),
            ));
        }
        self.emit_line(header_spans);

        let conn_style = Style::default().fg(Color::Rgb(82, 96, 128));
        if compact {
            self.emit_line(vec![
                Span::styled("└ ", conn_style),
                Span::styled(
                    "Output compacted · use :trace to inspect",
                    Style::default()
                        .fg(Color::Rgb(124, 138, 162))
                        .add_modifier(Modifier::ITALIC),
                ),
            ]);
            self.emit_blank();
            return;
        }
        if card.no_output {
            self.emit_line(vec![
                Span::styled("└ ", conn_style),
                Span::styled(
                    "(no output)",
                    Style::default()
                        .fg(Color::Rgb(124, 138, 162))
                        .add_modifier(Modifier::ITALIC),
                ),
            ]);
        } else if let Some(ref raw_out) = card.output {
            let lines: Vec<&str> = raw_out.lines().collect();
            if lines.is_empty() {
                self.emit_line(vec![
                    Span::styled("└ ", conn_style),
                    Span::styled(
                        "(no output)",
                        Style::default()
                            .fg(Color::Rgb(124, 138, 162))
                            .add_modifier(Modifier::ITALIC),
                    ),
                ]);
            } else {
                let is_diff = matches!(card.lang.as_str(), "diff" | "patch")
                    || lines.iter().any(|l| {
                        l.starts_with("@@") || l.starts_with("+++ ") || l.starts_with("--- ")
                    });
                let total = lines.len();
                for (li, line) in lines.into_iter().enumerate() {
                    let conn = if li + 1 == total { "└ " } else { "│ " };
                    let text_style = if is_diff {
                        diff_line_style(line)
                    } else {
                        Style::default().fg(Color::Rgb(220, 227, 238))
                    };
                    self.emit_line(vec![
                        Span::styled(conn, conn_style),
                        Span::styled(line.to_string(), text_style),
                    ]);
                }
            }
        }
        self.emit_blank();
    }

    fn emit_tool_trace(&mut self, nodes: &[crate::agent::ToolTraceNode], compact: bool) {
        self.flush_line();
        let any_active = nodes
            .iter()
            .any(|n| crate::agent::is_trace_node_active(&n.status));
        let total_ms: u64 = nodes.iter().filter_map(|n| n.duration_ms).sum();
        let dur_label = if total_ms > 0 {
            if total_ms < 1_000 {
                format!(" · {total_ms}ms")
            } else {
                format!(" · {:.1}s", total_ms as f64 / 1_000.0)
            }
        } else {
            String::new()
        };

        let mut hdr = vec![
            Span::styled("✦ ", Style::default().fg(Color::Rgb(77, 217, 255))),
            Span::styled(
                format!(
                    "TACTICAL HOLOTABLE · {} STEP{}{}",
                    nodes.len(),
                    if nodes.len() == 1 { "" } else { "S" },
                    dur_label,
                ),
                Style::default()
                    .fg(Color::Rgb(143, 228, 255))
                    .add_modifier(Modifier::BOLD),
            ),
        ];
        if any_active || self.anim_tick.is_some() {
            let tick = self.anim_tick.unwrap_or(0);
            const FRAMES: [&str; 6] = [
                "▓▒░░░",
                "░▓▒░░",
                "░░▓▒░",
                "░░░▓▒",
                "░░▓▒░",
                "░▓▒░░",
            ];
            let bar = FRAMES[(tick / 2) % FRAMES.len()];
            hdr.push(Span::styled(
                format!("  {bar}"),
                Style::default().fg(Color::Rgb(77, 217, 255)),
            ));
        }
        hdr.push(Span::styled(
            if compact {
                "  [:holo / Ctrl+T · :trace]"
            } else {
                "  [:holo / Ctrl+T · expanded]"
            },
            Style::default().fg(Color::Rgb(124, 138, 162)),
        ));
        self.emit_line(hdr);

        // Horizontal schematic pipeline row(s): [AI CORE] ══▸ [01 SYS wg_show ✓] ...
        let arrow_tok = if any_active {
            let t = self.anim_tick.unwrap_or(0);
            if (t / 3).is_multiple_of(2) {
                " ═▸ "
            } else {
                " ▸═ "
            }
        } else {
            " ══▸ "
        };
        let pipe_conn = Style::default().fg(Color::Rgb(72, 120, 162));
        for (chunk_idx, chunk) in nodes.chunks(3).enumerate() {
            let mut pipe_spans = if chunk_idx == 0 {
                vec![Span::styled(
                    "  [AI CORE]",
                    Style::default()
                        .fg(Color::Rgb(105, 190, 225))
                        .add_modifier(Modifier::BOLD),
                )]
            } else {
                vec![Span::styled("           ", pipe_conn)]
            };
            for node in chunk {
                let dom = crate::agent::effective_domain(node).to_ascii_uppercase();
                let d_col = match dom.as_str() {
                    "SSH" => Color::Rgb(196, 148, 232),
                    "WEB" => Color::Rgb(56, 217, 192),
                    "FS" => Color::Rgb(232, 186, 98),
                    "DIFF" => Color::Rgb(118, 208, 152),
                    _ => Color::Rgb(77, 217, 255),
                };
                let s_glyph = match node.status.as_str() {
                    "ok" => "✓",
                    "blocked" => "⛔",
                    "rejected" | "timed_out" | "timeout" => "!",
                    "error" | "failed" | "stopped" | "cancelled" => "✕",
                    _ => "◈",
                };
                pipe_spans.push(Span::styled(arrow_tok, pipe_conn));
                pipe_spans.push(Span::styled(
                    format!("[{:02} {dom} {} {s_glyph}]", node.step, node.tool),
                    Style::default().fg(d_col),
                ));
            }
            self.emit_line(pipe_spans);
        }

        let connector = Style::default().fg(Color::Rgb(70, 108, 148));
        for (index, node) in nodes.iter().enumerate() {
            let dom = crate::agent::effective_domain(node).to_ascii_uppercase();
            let dom_color = match dom.as_str() {
                "SSH" => Color::Rgb(196, 148, 232),
                "WEB" => Color::Rgb(56, 217, 192),
                "FS" => Color::Rgb(232, 186, 98),
                "DIFF" => Color::Rgb(118, 208, 152),
                _ => Color::Rgb(77, 217, 255),
            };
            let status_color = match node.status.as_str() {
                "ok" => Color::Rgb(118, 208, 152),
                "blocked" | "rejected" | "timed_out" | "timeout" | "skipped" => {
                    Color::Rgb(232, 186, 98)
                }
                "error" | "failed" | "stopped" | "cancelled" => Color::Rgb(244, 168, 142),
                "preparing" | "running" | "awaiting_approval" | "awaiting_password" => {
                    Color::Rgb(105, 190, 225)
                }
                _ => Color::Rgb(140, 152, 174),
            };
            let status = node.status.replace('_', " ").to_ascii_uppercase();
            let mut row = vec![
                Span::styled(if index + 1 == nodes.len() { "└ " } else { "├ " }, connector),
                Span::styled(
                    format!("{:02} ", node.step),
                    Style::default().fg(Color::Rgb(130, 195, 240)),
                ),
                Span::styled(
                    format!("[{dom}] "),
                    Style::default().fg(dom_color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{} ", node.tool),
                    Style::default()
                        .fg(Color::Rgb(236, 240, 246))
                        .add_modifier(Modifier::BOLD),
                ),
            ];
            if !node.risk.is_empty() {
                let rk = match node.risk.as_str() {
                    "approval" => "APPR",
                    "blocked" => "BLKD",
                    _ => "AUTO",
                };
                row.push(Span::styled(
                    format!("[{rk}] "),
                    Style::default().fg(Color::Rgb(124, 138, 162)),
                ));
            }
            if !node.target.trim().is_empty() {
                row.push(Span::styled(
                    format!("@{} ", node.target),
                    Style::default().fg(Color::Rgb(138, 160, 188)),
                ));
            }
            row.push(Span::styled("· ", Style::default().fg(Color::Rgb(124, 138, 162))));
            row.push(Span::styled(
                node.purpose.clone(),
                Style::default().fg(Color::Rgb(220, 227, 238)),
            ));
            if let Some(ms) = node.duration_ms {
                row.push(Span::styled(
                    format!("  {ms}ms"),
                    Style::default().fg(Color::Rgb(124, 138, 162)),
                ));
            }
            row.push(Span::styled(format!("  [{status}]"), Style::default().fg(status_color)));
            self.emit_line(row);

            if !compact {
                let branch = if index + 1 == nodes.len() { "   " } else { "│  " };
                self.emit_line(vec![
                    Span::styled(branch, connector),
                    Span::styled(
                        format!("$ {}", node.summary),
                        Style::default().fg(Color::Rgb(150, 205, 235)),
                    ),
                ]);
                if !node.output_preview.trim().is_empty() {
                    for out_line in node.output_preview.lines().take(4) {
                        self.emit_line(vec![
                            Span::styled(branch, connector),
                            Span::styled(
                                format!("  {out_line}"),
                                Style::default().fg(Color::Rgb(168, 180, 198)),
                            ),
                        ]);
                    }
                }
            }
        }
        self.emit_blank();
    }

    fn emit_code_line(&mut self, line: &str) {
        let mut spans = vec![Span::styled(
            "▍ ",
            Style::default().fg(Color::Rgb(75, 115, 165)),
        )];
        let is_diff = matches!(self.code_lang.as_str(), "diff" | "patch");
        if is_diff {
            spans.push(Span::styled(line.to_string(), diff_line_style(line)));
            self.emit_line(spans);
            return;
        }
        let trimmed = line.trim_start();
        let is_shell_or_cfg = matches!(
            self.code_lang.as_str(),
            "" | "sh" | "bash" | "zsh" | "fish" | "shell" | "toml" | "yaml" | "yml" | "ini" | "conf"
        );
        if trimmed.starts_with('#') || trimmed.starts_with("//") || trimmed.starts_with("--") {
            spans.push(Span::styled(
                line.to_string(),
                Style::default()
                    .fg(Color::Rgb(140, 152, 174))
                    .add_modifier(Modifier::ITALIC),
            ));
        } else if !is_shell_or_cfg {
            let mut seen_first = false;
            for tok in line.split_inclusive(' ') {
                let t = tok.trim();
                let is_first_tok = if !t.is_empty() && !seen_first {
                    seen_first = true;
                    true
                } else {
                    false
                };
                let color = if is_first_tok
                    && matches!(
                        t,
                        "fn" | "pub"
                            | "let"
                            | "const"
                            | "struct"
                            | "enum"
                            | "impl"
                            | "def"
                            | "class"
                            | "async"
                            | "return"
                            | "import"
                            | "from"
                            | "function"
                            | "export"
                    ) {
                    Color::Rgb(105, 190, 225)
                } else if tok.contains('"') || tok.contains('\'') {
                    Color::Rgb(232, 186, 98)
                } else {
                    Color::Rgb(220, 230, 245)
                };
                spans.push(Span::styled(tok.to_string(), Style::default().fg(color)));
            }
        } else {
            let mut seen_first = false;
            for tok in line.split_inclusive(' ') {
                let t = tok.trim();
                let is_first_tok = if !t.is_empty() && !seen_first {
                    seen_first = true;
                    true
                } else {
                    false
                };
                let color = if is_first_tok && !t.starts_with('-') {
                    Color::Rgb(118, 208, 152)
                } else if tok.trim_start().starts_with('-') {
                    Color::Rgb(105, 190, 225)
                } else if tok.contains('"') || tok.contains('\'') {
                    Color::Rgb(232, 186, 98)
                } else {
                    Color::Rgb(220, 230, 245)
                };
                spans.push(Span::styled(tok.to_string(), Style::default().fg(color)));
            }
        }
        self.emit_line(spans);
    }

    fn render_table(&mut self) {
        let cols = self
            .table_header
            .len()
            .max(self.table_rows.iter().map(|r| r.len()).max().unwrap_or(0));
        if cols == 0 {
            return;
        }
        let mut widths = vec![3usize; cols];
        for (i, h) in self.table_header.iter().enumerate() {
            widths[i] = widths[i].max(h.width());
        }
        for row in &self.table_rows {
            for (i, c) in row.iter().enumerate() {
                widths[i] = widths[i].max(c.width());
            }
        }
        // Clamp columns cleanly if table is wider than viewport
        let budget = self.max_width.saturating_sub(cols * 3 + 4).max(cols * 4);
        let total: usize = widths.iter().sum();
        if total > budget {
            for w in &mut widths {
                *w = ((*w * budget) / total).max(6);
            }
        }

        let border_line = |left: &str, mid: &str, right: &str| -> Vec<Span<'static>> {
            let mut s = String::from(left);
            for (i, w) in widths.iter().enumerate() {
                let _ = write!(s, "{}", "─".repeat(w + 2));
                if i + 1 < widths.len() {
                    s.push_str(mid);
                }
            }
            s.push_str(right);
            vec![Span::styled(s, Style::default().fg(Color::Rgb(80, 110, 150)))]
        };

        self.emit_line(border_line("╭", "┬", "╮"));
        if !self.table_header.is_empty() {
            self.emit_table_row(&self.table_header.clone(), &widths, true);
            self.emit_line(border_line("├", "┼", "┤"));
        }
        let rows = self.table_rows.clone();
        for row in &rows {
            self.emit_table_row(row, &widths, false);
        }
        self.emit_line(border_line("╰", "┴", "╯"));
    }

    fn emit_table_row(&mut self, row: &[String], widths: &[usize], is_header: bool) {
        let border_style = Style::default().fg(Color::Rgb(80, 110, 150));
        let cell_style = if is_header {
            Style::default()
                .fg(Color::Rgb(105, 190, 225))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Rgb(230, 235, 245))
        };
        let mut spans = vec![Span::styled("│", border_style)];
        for (i, w) in widths.iter().enumerate() {
            let val = row.get(i).map(|s| s.as_str()).unwrap_or("");
            let padded = pad_or_truncate(val, *w);
            spans.push(Span::styled(format!(" {padded} "), cell_style));
            spans.push(Span::styled("│", border_style));
        }
        self.emit_line(spans);
    }
}

/// Pads or truncates `s` to exactly `width` terminal columns (CJK and emoji count as two).
pub fn pad_or_truncate(s: &str, width: usize) -> String {
    let w = s.width();
    if w <= width {
        return format!("{s}{}", " ".repeat(width - w));
    }
    let mut out = truncate_to_width(s, width.saturating_sub(1));
    if width > 0 {
        out.push('…');
    }
    let pad = width.saturating_sub(out.width());
    out.push_str(&" ".repeat(pad));
    out
}

/// The longest prefix of `s` that fits in `max` terminal columns.
pub fn truncate_to_width(s: &str, max: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for ch in s.chars() {
        let cw = ch.width().unwrap_or(0);
        if used + cw > max {
            break;
        }
        used += cw;
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_and_truncate_use_display_width() {
        use unicode_width::UnicodeWidthStr;
        assert_eq!(pad_or_truncate("ab", 4), "ab  ");
        assert_eq!(pad_or_truncate("日本語テキスト", 6).width(), 6);
        assert_eq!(truncate_to_width("日本語", 5), "日本");
        let a = render_markdown_lines_cached("**hi** there", None, 40);
        let b = render_markdown_lines_cached("**hi** there", None, 40);
        assert_eq!(a, b);
    }

    #[test]
    fn renders_gfm_tables_code_lists_and_quotes() {
        let md = "# Title\n\n> A helpful quote\n\n- [x] Done task\n- Item with `inline` and **bold**\n\n| Key | Action |\n| --- | --- |\n| Ctrl+O | Open MD |\n\n```rust\nfn main() {}\n```\n";
        let lines = render_markdown_lines(md, None, 100);
        let plain: String = lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(plain.contains("Title"));
        assert!(plain.contains("▎ A helpful quote"));
        assert!(plain.contains("[✓] Done task"));
        assert!(plain.contains(" rust "));
        assert!(plain.contains("▍ fn main() {}"));
        assert!(plain.contains("Ctrl+O"));
    }

    #[test]
    fn ansi_renderer_emits_escape_codes() {
        let ansi = render_markdown_ansi("# Hello\n\n**World** and `code`", 80);
        assert!(ansi.contains("\x1b["));
        assert!(ansi.contains("Hello"));
        assert!(ansi.contains("World"));
    }

    #[test]
    fn renders_unclosed_streaming_code_block() {
        let md = "Working on it:\n\n```rust\nfn x() { println!(\"hi\"); }\n";
        let lines = render_markdown_lines(md, None, 80);
        let plain: String = lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(plain.contains(" rust "), "got:\n{plain}");
        assert!(plain.contains("▍ fn x()"), "got:\n{plain}");
    }

    #[test]
    fn renders_claude_style_tool_cards_and_diff_and_bold_headings() {
        let md = "## **Bold Heading**\n\n**✓ Ran** · `ls -la`\n```text\nalpha\nbeta\n```\n\n**✕ Failed** · `diff a b`\n```diff\n-old\n+new\n```\n\n**⛔ Blocked** · `rm -rf /`\n> *(no output)*\n";
        let lines = render_markdown_lines(md, None, 100);
        let plain: String = lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(plain.contains("● Ran  ls -la"), "got:\n{plain}");
        assert!(plain.contains("│ alpha"), "got:\n{plain}");
        assert!(plain.contains("└ beta"), "got:\n{plain}");
        assert!(plain.contains("● Failed  diff a b"), "got:\n{plain}");
        assert!(plain.contains("└ +new"), "got:\n{plain}");
        assert!(plain.contains("● Blocked  rm -rf /"), "got:\n{plain}");
        assert!(plain.contains("└ (no output)"), "got:\n{plain}");
        // Tool cards must not emit fenced header label pills (" text " / " diff ")
        assert!(!plain.contains(" text "), "got:\n{plain}");
        // Bold inside H2 keeps H2 sky color
        let h2_line = &lines[0];
        assert_eq!(h2_line.spans[0].style.fg, Some(Color::Rgb(105, 190, 225)));
    }

    #[test]
    fn renders_execution_graph_and_compacts_tool_output_on_demand() {
        let nodes = vec![crate::agent::ToolTraceNode {
            step: 1,
            tool: "run_shell".into(),
            summary: "ls -la".into(),
            purpose: "Inspect the current directory".into(),
            status: "ok".into(),
            ..Default::default()
        }];
        let trace = crate::agent::format_tool_trace_block(&nodes).unwrap();
        let card = crate::agent::format_tool_card_markdown(
            &crate::agent::ToolCall {
                tool: "run_shell".into(),
                args: serde_json::json!({"command": "ls -la"}),
                purpose: Some("Inspect the current directory".into()),
            },
            "ok",
            "file-a\nfile-b",
        );
        let md = format!("{trace}{card}");
        let compact = render_markdown_lines_with_options(&md, None, 100, true);
        let compact_text: String = compact
            .iter()
            .map(|line| line.spans.iter().map(|span| span.content.as_ref()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(compact_text.contains("TACTICAL HOLOTABLE"));
        assert!(compact_text.contains("[SYS]"));
        assert!(compact_text.contains("Inspect the current directory"));
        assert!(compact_text.contains("Output compacted"));
        assert!(!compact_text.contains("file-a"));

        let expanded = render_markdown_lines_with_trace_anim(&md, None, 100, false, Some(4));
        let expanded_text: String = expanded
            .iter()
            .map(|line| line.spans.iter().map(|span| span.content.as_ref()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(expanded_text.contains("ls -la"));
        assert!(expanded_text.contains("file-a"));
    }
}

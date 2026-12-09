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
    let key = h.finish();
    if let Some(hit) = MEMO.with(|m| m.borrow().get(&key).cloned()) {
        return hit;
    }
    let lines = render_markdown_lines(input, line_prefix, max_width);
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
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(input, opts);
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
    };

    for ev in parser {
        r.handle_event(ev);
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
                let label = if lang.is_empty() { "code" } else { lang.as_str() };
                self.emit_line(vec![Span::styled(
                    format!(" {label} "),
                    Style::default()
                        .bg(Color::Rgb(34, 46, 66))
                        .fg(Color::Rgb(130, 195, 240))
                        .add_modifier(Modifier::BOLD),
                )]);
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
                for line in code.lines() {
                    self.emit_code_line(line);
                }
                self.in_code_block = false;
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
            style = style
                .fg(Color::Rgb(236, 240, 246))
                .add_modifier(Modifier::BOLD);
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
                    .push(Span::styled(bars, Style::default().fg(Color::Rgb(105, 190, 225))));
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

    fn emit_code_line(&mut self, line: &str) {
        let mut spans = vec![Span::styled(
            "▍ ",
            Style::default().fg(Color::Rgb(75, 115, 165)),
        )];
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
            for (idx, tok) in line.split_inclusive(' ').enumerate() {
                let t = tok.trim();
                let color = if idx == 0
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
            for (idx, tok) in line.split_inclusive(' ').enumerate() {
                let color = if idx == 0 && !tok.trim().starts_with('-') {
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

        self.emit_line(border_line("┌", "┬", "┐"));
        if !self.table_header.is_empty() {
            self.emit_table_row(&self.table_header.clone(), &widths, true);
            self.emit_line(border_line("├", "┼", "┤"));
        }
        let rows = self.table_rows.clone();
        for row in &rows {
            self.emit_table_row(row, &widths, false);
        }
        self.emit_line(border_line("└", "┴", "┘"));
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
}

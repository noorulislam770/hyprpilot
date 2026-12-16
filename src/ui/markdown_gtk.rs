use gtk4::glib::markup_escape_text;
use gtk4::prelude::*;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use super::copy_to_clipboard;
use crate::preview::PreviewKind;
use std::rc::Rc;

/// Fixed height of a live inline artifact preview (HTML / SVG / Markdown) inside a message.
const INLINE_PREVIEW_HEIGHT: i32 = 360;

pub type PreviewCallback = Rc<dyn Fn(PreviewKind, String, String)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolCardStatus {
    Ok,
    Blocked,
    Rejected,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdBlock {
    Heading { level: u8, pango: String },
    Paragraph { pango: String },
    ListItem { bullet: String, indent: usize, pango: String },
    Blockquote { pango: String },
    Code { lang: String, code: String },
    ToolCard {
        status: ToolCardStatus,
        verb: String,
        summary: String,
        lang: String,
        output: Option<String>,
    },
    ToolTraceGraph {
        nodes: Vec<crate::agent::ToolTraceNode>,
    },
    Table { headers: Vec<String>, rows: Vec<Vec<String>> },
    Rule,
}

enum ListState {
    Unordered,
    Ordered(u64),
}

pub fn parse_markdown_blocks(input: &str) -> Vec<MdBlock> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(input, opts);
    let mut blocks = Vec::new();
    let mut cur_pango = String::new();
    let mut heading: Option<HeadingLevel> = None;
    let mut blockquote_depth: usize = 0;
    let mut list_stack: Vec<ListState> = Vec::new();
    let mut pending_item: Option<(String, usize)> = None;
    let mut in_code_block = false;
    let mut code_lang = String::new();
    let mut code_buf = String::new();
    let mut in_table = false;
    let mut in_table_head = false;
    let mut table_headers = Vec::new();
    let mut table_rows = Vec::new();
    let mut cur_row = Vec::new();
    let mut cur_cell = String::new();
    let mut link_open = false;

    let flush_inline = |cur_pango: &mut String,
                        heading: Option<HeadingLevel>,
                        blockquote_depth: usize,
                        pending_item: &mut Option<(String, usize)>,
                        blocks: &mut Vec<MdBlock>| {
        let trimmed = cur_pango.trim();
        if trimmed.is_empty() {
            cur_pango.clear();
            return;
        }
        let text = trimmed.to_string();
        cur_pango.clear();
        if let Some(level) = heading {
            let lvl = match level {
                HeadingLevel::H1 => 1,
                HeadingLevel::H2 => 2,
                HeadingLevel::H3 => 3,
                HeadingLevel::H4 => 4,
                HeadingLevel::H5 => 5,
                HeadingLevel::H6 => 6,
            };
            blocks.push(MdBlock::Heading { level: lvl, pango: text });
        } else if let Some((bullet, indent)) = pending_item.take() {
            blocks.push(MdBlock::ListItem {
                bullet,
                indent,
                pango: text,
            });
        } else if blockquote_depth > 0 {
            blocks.push(MdBlock::Blockquote { pango: text });
        } else {
            blocks.push(MdBlock::Paragraph { pango: text });
        }
    };

    for ev in parser {
        match ev {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => {
                    flush_inline(
                        &mut cur_pango,
                        heading,
                        blockquote_depth,
                        &mut pending_item,
                        &mut blocks,
                    );
                    heading = Some(level);
                }
                Tag::Paragraph => {
                    if pending_item.is_none() {
                        flush_inline(
                            &mut cur_pango,
                            heading,
                            blockquote_depth,
                            &mut pending_item,
                            &mut blocks,
                        );
                    }
                }
                Tag::BlockQuote(_) => {
                    flush_inline(
                        &mut cur_pango,
                        heading,
                        blockquote_depth,
                        &mut pending_item,
                        &mut blocks,
                    );
                    blockquote_depth += 1;
                }
                Tag::CodeBlock(kind) => {
                    flush_inline(
                        &mut cur_pango,
                        heading,
                        blockquote_depth,
                        &mut pending_item,
                        &mut blocks,
                    );
                    in_code_block = true;
                    code_buf.clear();
                    code_lang = match kind {
                        CodeBlockKind::Fenced(l) => l.trim().to_string(),
                        CodeBlockKind::Indented => String::new(),
                    };
                }
                Tag::List(start) => {
                    flush_inline(
                        &mut cur_pango,
                        heading,
                        blockquote_depth,
                        &mut pending_item,
                        &mut blocks,
                    );
                    match start {
                        Some(n) => list_stack.push(ListState::Ordered(n)),
                        None => list_stack.push(ListState::Unordered),
                    }
                }
                Tag::Item => {
                    flush_inline(
                        &mut cur_pango,
                        heading,
                        blockquote_depth,
                        &mut pending_item,
                        &mut blocks,
                    );
                    let indent = list_stack.len().saturating_sub(1);
                    let bullet = match list_stack.last_mut() {
                        Some(ListState::Ordered(n)) => {
                            let s = format!("{n}.");
                            *n += 1;
                            s
                        }
                        _ => "•".to_string(),
                    };
                    pending_item = Some((bullet, indent));
                }
                Tag::Strong if !in_table => cur_pango.push_str("<b>"),
                Tag::Emphasis if !in_table => cur_pango.push_str("<i>"),
                Tag::Strikethrough if !in_table => cur_pango.push_str("<s>"),
                Tag::Link { dest_url, .. } if !in_table => {
                    let url = markup_escape_text(&dest_url);
                    if url.starts_with("http://") || url.starts_with("https://") {
                        cur_pango.push_str(&format!("<a href=\"{url}\">"));
                        link_open = true;
                    } else {
                        cur_pango.push_str("<u>");
                        link_open = true;
                    }
                }
                Tag::Table(_) => {
                    flush_inline(
                        &mut cur_pango,
                        heading,
                        blockquote_depth,
                        &mut pending_item,
                        &mut blocks,
                    );
                    in_table = true;
                    table_headers.clear();
                    table_rows.clear();
                }
                Tag::TableHead => {
                    in_table_head = true;
                    cur_row.clear();
                }
                Tag::TableRow => cur_row.clear(),
                Tag::TableCell => cur_cell.clear(),
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Heading(_) => {
                    flush_inline(
                        &mut cur_pango,
                        heading,
                        blockquote_depth,
                        &mut pending_item,
                        &mut blocks,
                    );
                    heading = None;
                }
                TagEnd::Paragraph => {
                    flush_inline(
                        &mut cur_pango,
                        heading,
                        blockquote_depth,
                        &mut pending_item,
                        &mut blocks,
                    );
                }
                TagEnd::BlockQuote(_) => {
                    flush_inline(
                        &mut cur_pango,
                        heading,
                        blockquote_depth,
                        &mut pending_item,
                        &mut blocks,
                    );
                    blockquote_depth = blockquote_depth.saturating_sub(1);
                }
                TagEnd::CodeBlock => {
                    let lang = std::mem::take(&mut code_lang);
                    let code = std::mem::take(&mut code_buf).trim_end().to_string();
                    if lang.eq_ignore_ascii_case("hyprpilot-trace") {
                        if let Ok(nodes) =
                            serde_json::from_str::<Vec<crate::agent::ToolTraceNode>>(&code)
                        {
                            if !nodes.is_empty() {
                                blocks.push(MdBlock::ToolTraceGraph { nodes });
                            } else {
                                blocks.push(MdBlock::Code { lang, code });
                            }
                        } else {
                            blocks.push(MdBlock::Code { lang, code });
                        }
                    } else {
                        blocks.push(MdBlock::Code { lang, code });
                    }
                    in_code_block = false;
                }
                TagEnd::List(_) => {
                    flush_inline(
                        &mut cur_pango,
                        heading,
                        blockquote_depth,
                        &mut pending_item,
                        &mut blocks,
                    );
                    list_stack.pop();
                }
                TagEnd::Item => {
                    flush_inline(
                        &mut cur_pango,
                        heading,
                        blockquote_depth,
                        &mut pending_item,
                        &mut blocks,
                    );
                    pending_item = None;
                }
                TagEnd::Strong if !in_table => cur_pango.push_str("</b>"),
                TagEnd::Emphasis if !in_table => cur_pango.push_str("</i>"),
                TagEnd::Strikethrough if !in_table => cur_pango.push_str("</s>"),
                TagEnd::Link if !in_table => {
                    if link_open {
                        // Close whichever tag was opened (<a> or <u>)
                        if cur_pango.rfind("<a ").is_some_and(|a_pos| {
                            cur_pango.rfind("<u>").is_none_or(|u_pos| a_pos > u_pos)
                        }) {
                            cur_pango.push_str("</a>");
                        } else {
                            cur_pango.push_str("</u>");
                        }
                        link_open = false;
                    }
                }
                TagEnd::TableCell => {
                    cur_row.push(std::mem::take(&mut cur_cell).trim().to_string());
                }
                TagEnd::TableHead => {
                    in_table_head = false;
                    table_headers = std::mem::take(&mut cur_row);
                }
                TagEnd::TableRow => {
                    if !in_table_head {
                        table_rows.push(std::mem::take(&mut cur_row));
                    }
                }
                TagEnd::Table => {
                    in_table = false;
                    blocks.push(MdBlock::Table {
                        headers: std::mem::take(&mut table_headers),
                        rows: std::mem::take(&mut table_rows),
                    });
                }
                _ => {}
            },
            Event::Text(text) => {
                if in_code_block {
                    code_buf.push_str(&text);
                } else if in_table {
                    cur_cell.push_str(&text);
                } else {
                    cur_pango.push_str(&markup_escape_text(&text));
                }
            }
            Event::Code(code) => {
                if in_table {
                    cur_cell.push_str(&code);
                } else {
                    let esc = markup_escape_text(&code);
                    let dark = !gtk4::is_initialized() || libadwaita::StyleManager::default().is_dark();
                    let (bg, fg) = if dark {
                        ("#1E2636", "#E8BA62")
                    } else {
                        ("#EDF2F8", "#9E4725")
                    };
                    cur_pango.push_str(&format!(
                        "<tt><span background=\"{bg}\" foreground=\"{fg}\" size=\"93%\"> {esc} </span></tt>"
                    ));
                }
            }
            Event::Html(html) | Event::InlineHtml(html) => {
                if in_table {
                    cur_cell.push_str(&html);
                } else {
                    cur_pango.push_str(&markup_escape_text(&html));
                }
            }
            Event::SoftBreak => {
                if in_table {
                    cur_cell.push(' ');
                } else {
                    cur_pango.push(' ');
                }
            }
            Event::HardBreak => {
                if in_table {
                    cur_cell.push(' ');
                } else {
                    cur_pango.push('\n');
                }
            }
            Event::Rule => {
                flush_inline(
                    &mut cur_pango,
                    heading,
                    blockquote_depth,
                    &mut pending_item,
                    &mut blocks,
                );
                blocks.push(MdBlock::Rule);
            }
            Event::TaskListMarker(checked) => {
                if let Some((ref mut bullet, _)) = pending_item {
                    *bullet = if checked { "☑" } else { "☐" }.to_string();
                }
            }
            _ => {}
        }
    }

    flush_inline(
        &mut cur_pango,
        heading,
        blockquote_depth,
        &mut pending_item,
        &mut blocks,
    );
    if in_code_block && !code_buf.trim().is_empty() {
        blocks.push(MdBlock::Code {
            lang: code_lang,
            code: code_buf.trim_end().to_string(),
        });
    }
    coalesce_tool_cards(blocks)
}

/// Collapses `format_tool_card_markdown` paragraph + fenced-output pairs into dedicated
/// [`MdBlock::ToolCard`] widgets without altering the persisted SQLite Markdown format.
fn coalesce_tool_cards(blocks: Vec<MdBlock>) -> Vec<MdBlock> {
    let mut out = Vec::with_capacity(blocks.len());
    let mut iter = blocks.into_iter().peekable();
    while let Some(block) = iter.next() {
        if let MdBlock::Paragraph { ref pango } = block {
            if let Some((status, verb, summary)) = parse_tool_card_header_pango(pango) {
                match iter.peek() {
                    Some(MdBlock::Code { .. }) => {
                        if let Some(MdBlock::Code { lang, code }) = iter.next() {
                            out.push(MdBlock::ToolCard {
                                status,
                                verb,
                                summary,
                                lang: if lang.is_empty() { "text".into() } else { lang },
                                output: Some(code),
                            });
                            continue;
                        }
                    }
                    Some(MdBlock::Blockquote { pango: qp })
                        if qp.contains("(no output)") =>
                    {
                        let _ = iter.next();
                        out.push(MdBlock::ToolCard {
                            status,
                            verb,
                            summary,
                            lang: "text".into(),
                            output: None,
                        });
                        continue;
                    }
                    _ => {
                        out.push(MdBlock::ToolCard {
                            status,
                            verb,
                            summary,
                            lang: "text".into(),
                            output: None,
                        });
                        continue;
                    }
                }
            }
        }
        out.push(block);
    }
    out
}

fn parse_tool_card_header_pango(pango: &str) -> Option<(ToolCardStatus, String, String)> {
    const PREFIXES: &[(&str, ToolCardStatus, &str)] = &[
        ("<b>✓ Ran</b> · ", ToolCardStatus::Ok, "Ran"),
        ("<b>⛔ Blocked</b> · ", ToolCardStatus::Blocked, "Blocked"),
        ("<b>✕ Rejected</b> · ", ToolCardStatus::Rejected, "Rejected"),
        ("<b>✕ Failed</b> · ", ToolCardStatus::Failed, "Failed"),
    ];
    for &(prefix, status, verb) in PREFIXES {
        if let Some(rest) = pango.strip_prefix(prefix) {
            // Summary sits inside `<tt><span ...> summary </span></tt>`
            let start = rest.find('>').and_then(|i| rest[i + 1..].find('>').map(|j| i + 1 + j + 1))?;
            let tail = &rest[start..];
            let end = tail.find("</span>")?;
            let raw_escaped = tail[..end].trim();
            let summary = unescape_pango(raw_escaped);
            return Some((status, verb.to_string(), summary));
        }
    }
    None
}

fn unescape_pango(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

pub fn render_markdown_widgets(container: &gtk4::Box, content: &str) {
    render_markdown_widgets_with_preview(container, content, None, false);
}

/// Renders Markdown into GTK widgets.
///
/// With `on_expand`, fenced `html`, `svg` and `markdown` blocks become inline **artifact cards**
/// with Preview / Code tabs and an Expand button that opens the full preview viewer.
/// `live_artifacts` makes those cards open on the Preview tab immediately (used for the newest
/// reply); older replies start on the Code tab so long histories do not spawn a web view per
/// artifact until the user asks for one.
pub fn render_markdown_widgets_with_preview(
    container: &gtk4::Box,
    content: &str,
    on_expand: Option<PreviewCallback>,
    live_artifacts: bool,
) {
    for block in parse_markdown_blocks(content) {
        match block {
            MdBlock::Heading { level, pango } => {
                let lbl = gtk4::Label::new(None);
                lbl.set_markup(&pango);
                lbl.set_wrap(true);
                lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
                lbl.set_selectable(true);
                lbl.set_xalign(0.0);
                lbl.add_css_class(match level {
                    1 => "md-h1",
                    2 => "md-h2",
                    _ => "md-h3",
                });
                container.append(&lbl);
            }
            MdBlock::Paragraph { pango } => {
                let lbl = gtk4::Label::new(None);
                lbl.set_markup(&pango);
                lbl.set_wrap(true);
                lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
                lbl.set_selectable(true);
                lbl.set_xalign(0.0);
                lbl.add_css_class("md-paragraph");
                container.append(&lbl);
            }
            MdBlock::ListItem {
                bullet,
                indent,
                pango,
            } => {
                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
                row.add_css_class("md-list-row");
                row.set_margin_start((indent as i32) * 20);
                let b_lbl = gtk4::Label::new(Some(&bullet));
                b_lbl.set_valign(gtk4::Align::Start);
                b_lbl.add_css_class("md-bullet");
                let text_lbl = gtk4::Label::new(None);
                text_lbl.set_markup(&pango);
                text_lbl.set_wrap(true);
                text_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
                text_lbl.set_selectable(true);
                text_lbl.set_xalign(0.0);
                text_lbl.set_hexpand(true);
                text_lbl.add_css_class("md-paragraph");
                row.append(&b_lbl);
                row.append(&text_lbl);
                container.append(&row);
            }
            MdBlock::Blockquote { pango } => {
                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
                row.add_css_class("md-blockquote");
                let lbl = gtk4::Label::new(None);
                lbl.set_markup(&pango);
                lbl.set_wrap(true);
                lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
                lbl.set_selectable(true);
                lbl.set_xalign(0.0);
                lbl.set_hexpand(true);
                lbl.add_css_class("md-paragraph");
                row.append(&lbl);
                container.append(&row);
            }
            MdBlock::Code { lang, code } => {
                match (preview_kind_for_lang(&lang), on_expand.clone()) {
                    (Some(kind), Some(cb)) => container.append(&build_artifact_card(
                        kind,
                        &lang,
                        &code,
                        cb,
                        live_artifacts,
                    )),
                    _ => container.append(&build_code_card(&lang, &code)),
                }
            }
            MdBlock::ToolCard {
                status,
                verb,
                summary,
                lang,
                output,
            } => {
                container.append(&build_tool_card(
                    status,
                    &verb,
                    &summary,
                    &lang,
                    output.as_deref(),
                ));
            }
            MdBlock::ToolTraceGraph { nodes } => {
                container.append(&build_tool_trace_graph(&nodes));
            }
            MdBlock::Table { headers, rows } => {
                container.append(&build_table_card(&headers, &rows));
            }
            MdBlock::Rule => {
                let sep = gtk4::Separator::new(gtk4::Orientation::Horizontal);
                sep.set_margin_top(6);
                sep.set_margin_bottom(6);
                container.append(&sep);
            }
        }
    }
}

fn preview_kind_for_lang(lang: &str) -> Option<PreviewKind> {
    match lang.trim().to_ascii_lowercase().as_str() {
        "html" | "htm" => Some(PreviewKind::Html),
        "svg" => Some(PreviewKind::Svg),
        "md" | "markdown" => Some(PreviewKind::Markdown),
        _ => None,
    }
}

/// Small flat icon button with a tooltip, used in message and code-card toolbars.
pub fn icon_action_button(icon: &str, tooltip: &str) -> gtk4::Button {
    let btn = gtk4::Button::from_icon_name(icon);
    btn.add_css_class("flat");
    btn.add_css_class("hypr-icon-action");
    btn.set_tooltip_text(Some(tooltip));
    btn.update_property(&[gtk4::accessible::Property::Label(tooltip)]);
    btn.set_valign(gtk4::Align::Center);
    btn
}

/// Copy button that shows a check mark for a moment after copying `text`.
pub fn copy_button(text: &str, tooltip: &str, with_label: bool) -> gtk4::Button {
    let btn = icon_action_button("hp-copy-symbolic", tooltip);
    let content = gtk4::Box::new(gtk4::Orientation::Horizontal, 5);
    let img = gtk4::Image::from_icon_name("hp-copy-symbolic");
    content.append(&img);
    let lbl = gtk4::Label::new(Some("Copy"));
    if with_label {
        content.append(&lbl);
    }
    btn.set_child(Some(&content));
    let owned = text.to_string();
    btn.connect_clicked(move |b| {
        copy_to_clipboard(&owned);
        img.set_icon_name(Some("hp-check-symbolic"));
        lbl.set_text("Copied");
        b.add_css_class("hypr-copied");
        let (img_r, lbl_r, btn_w) = (img.clone(), lbl.clone(), b.downgrade());
        gtk4::glib::timeout_add_local_once(std::time::Duration::from_millis(1400), move || {
            img_r.set_icon_name(Some("hp-copy-symbolic"));
            lbl_r.set_text("Copy");
            if let Some(btn_r) = btn_w.upgrade() {
                btn_r.remove_css_class("hypr-copied");
            }
        });
    });
    btn
}

fn code_scroller(code: &str) -> gtk4::ScrolledWindow {
    let scroller = gtk4::ScrolledWindow::new();
    scroller.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Never);
    scroller.set_propagate_natural_width(false);
    scroller.set_hexpand(true);
    scroller.add_css_class("code-card-body");
    let code_lbl = gtk4::Label::new(Some(code));
    code_lbl.add_css_class("code-card-text");
    code_lbl.set_selectable(true);
    code_lbl.set_xalign(0.0);
    code_lbl.set_valign(gtk4::Align::Start);
    scroller.set_child(Some(&code_lbl));
    scroller
}

fn build_code_card(lang: &str, code: &str) -> gtk4::Box {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    card.add_css_class("code-card");
    card.set_overflow(gtk4::Overflow::Hidden);

    let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    header.add_css_class("code-card-header");
    let lang_lbl = gtk4::Label::new(Some(if lang.is_empty() { "text" } else { lang }));
    lang_lbl.add_css_class("code-card-lang");
    lang_lbl.set_hexpand(true);
    lang_lbl.set_halign(gtk4::Align::Start);
    header.append(&lang_lbl);
    header.append(&copy_button(code, "Copy code", true));

    card.append(&header);
    card.append(&code_scroller(code));
    card
}

/// Builds a compact, Claude-style collapsible tool execution card for System Agent turns.
fn build_tool_card(
    status: ToolCardStatus,
    verb: &str,
    summary: &str,
    lang: &str,
    output: Option<&str>,
) -> gtk4::Box {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    card.add_css_class("hypr-tool-card");
    card.set_overflow(gtk4::Overflow::Hidden);

    let (status_class, icon_name) = match status {
        ToolCardStatus::Ok => ("hypr-tool-ok", "hp-check-symbolic"),
        ToolCardStatus::Blocked => ("hypr-tool-blocked", "hp-warning-symbolic"),
        ToolCardStatus::Rejected => ("hypr-tool-rejected", "hp-close-symbolic"),
        ToolCardStatus::Failed => ("hypr-tool-failed", "hp-close-symbolic"),
    };
    card.add_css_class(status_class);

    let hdr_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let icon = gtk4::Image::from_icon_name(icon_name);
    icon.add_css_class("hypr-tool-status-icon");
    icon.set_valign(gtk4::Align::Center);

    let verb_lbl = gtk4::Label::new(Some(verb));
    verb_lbl.add_css_class("hypr-tool-verb");
    verb_lbl.set_valign(gtk4::Align::Center);

    let summary_lbl = gtk4::Label::new(Some(summary));
    summary_lbl.add_css_class("hypr-tool-summary");
    summary_lbl.set_xalign(0.0);
    summary_lbl.set_hexpand(true);
    summary_lbl.set_width_chars(1);
    summary_lbl.set_max_width_chars(72);
    summary_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    summary_lbl.set_tooltip_text(Some(summary));
    summary_lbl.set_valign(gtk4::Align::Center);

    hdr_row.append(&icon);
    hdr_row.append(&verb_lbl);
    hdr_row.append(&summary_lbl);

    let Some(out_text) = output else {
        let meta = gtk4::Label::new(Some("no output"));
        meta.add_css_class("hypr-tool-meta");
        meta.set_valign(gtk4::Align::Center);
        hdr_row.append(&meta);
        hdr_row.add_css_class("hypr-tool-header-static");
        card.append(&hdr_row);
        return card;
    };

    let line_count = out_text.lines().count().max(1);
    let is_diff = lang.eq_ignore_ascii_case("diff") && out_text.contains("@@");
    let meta_text = if is_diff {
        format!("diff · {line_count} line{}", if line_count == 1 { "" } else { "s" })
    } else {
        format!("{line_count} line{}", if line_count == 1 { "" } else { "s" })
    };
    let meta = gtk4::Label::new(Some(&meta_text));
    meta.add_css_class("hypr-tool-meta");
    meta.set_valign(gtk4::Align::Center);

    // Expand by default for failures, blocked commands, diffs, or short outputs;
    // keep long multi-line read scans compact unless opened.
    let start_open = !matches!(status, ToolCardStatus::Ok) || is_diff || line_count <= 4;

    let chevron = gtk4::Image::from_icon_name(if start_open {
        "hp-chevron-down-symbolic"
    } else {
        "hp-chevron-right-symbolic"
    });
    chevron.add_css_class("hypr-tool-chevron");
    chevron.set_valign(gtk4::Align::Center);

    hdr_row.append(&meta);
    hdr_row.append(&chevron);

    let toggle = gtk4::ToggleButton::new();
    toggle.add_css_class("flat");
    toggle.add_css_class("hypr-tool-header");
    toggle.set_active(start_open);
    toggle.set_tooltip_text(Some("Click to expand or collapse command output"));
    toggle.set_child(Some(&hdr_row));

    let revealer = gtk4::Revealer::new();
    revealer.set_transition_type(gtk4::RevealerTransitionType::SlideDown);
    revealer.set_transition_duration(140);
    revealer.set_reveal_child(start_open);

    let body = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    body.add_css_class("hypr-tool-body");

    let body_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    body_bar.add_css_class("hypr-tool-body-bar");
    let display_cmd = if summary.trim_start().starts_with('$') {
        summary.to_string()
    } else {
        format!("$ {summary}")
    };
    let full_cmd = gtk4::Label::new(Some(&display_cmd));
    full_cmd.add_css_class("hypr-tool-cmd-full");
    full_cmd.set_xalign(0.0);
    full_cmd.set_hexpand(true);
    full_cmd.set_width_chars(1);
    full_cmd.set_wrap(true);
    full_cmd.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    full_cmd.set_selectable(true);
    body_bar.append(&full_cmd);
    body_bar.append(&copy_button(out_text, "Copy tool output", true));

    let scroller = gtk4::ScrolledWindow::new();
    scroller.set_policy(
        if is_diff {
            gtk4::PolicyType::Automatic
        } else {
            gtk4::PolicyType::Never
        },
        gtk4::PolicyType::Automatic,
    );
    scroller.set_propagate_natural_width(false);
    scroller.set_propagate_natural_height(true);
    scroller.set_hexpand(true);
    scroller.set_max_content_height(260);

    let out_lbl = gtk4::Label::new(None);
    out_lbl.add_css_class("hypr-tool-output");
    out_lbl.set_xalign(0.0);
    out_lbl.set_valign(gtk4::Align::Start);
    out_lbl.set_margin_top(8);
    out_lbl.set_margin_bottom(10);
    out_lbl.set_margin_start(12);
    out_lbl.set_margin_end(12);
    out_lbl.set_wrap(!is_diff);
    if !is_diff {
        out_lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    }
    out_lbl.set_selectable(true);
    if is_diff {
        out_lbl.set_markup(&render_diff_pango(out_text));
    } else {
        out_lbl.set_text(out_text);
    }
    scroller.set_child(Some(&out_lbl));

    body.append(&body_bar);
    body.append(&scroller);
    revealer.set_child(Some(&body));

    {
        let rev = revealer.clone();
        let chev = chevron.clone();
        toggle.connect_toggled(move |b| {
            let open = b.is_active();
            rev.set_reveal_child(open);
            chev.set_icon_name(Some(if open {
                "hp-chevron-down-symbolic"
            } else {
                "hp-chevron-right-symbolic"
            }));
        });
    }

    card.append(&toggle);
    card.append(&revealer);
    card
}

fn build_tool_trace_graph(nodes: &[crate::agent::ToolTraceNode]) -> gtk4::Box {
    let graph = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    graph.add_css_class("hypr-trace-graph");
    graph.set_overflow(gtk4::Overflow::Hidden);

    let latest = nodes.last();
    let active = latest.is_some_and(|node| {
        matches!(
            node.status.as_str(),
            "preparing" | "running" | "awaiting_approval" | "awaiting_password"
        )
    });
    let heading = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    heading.add_css_class("hypr-trace-heading");
    let glyph = gtk4::Label::new(Some("✦"));
    glyph.add_css_class("hypr-trace-glyph");
    let title = gtk4::Label::new(Some(&format!(
        "EXECUTION GRAPH  ·  {} STEP{}",
        nodes.len(),
        if nodes.len() == 1 { "" } else { "S" }
    )));
    title.add_css_class("hypr-trace-title");
    title.set_hexpand(true);
    title.set_xalign(0.0);
    let state_text = if active { "LIVE" } else { "COMPLETE" };
    let state = gtk4::Label::new(Some(state_text));
    state.add_css_class("hypr-trace-state");
    if active {
        state.add_css_class("hypr-trace-live");
    }

    let toggle = gtk4::ToggleButton::with_label("Inspect");
    toggle.add_css_class("flat");
    toggle.add_css_class("hypr-trace-toggle");
    toggle.set_tooltip_text(Some("Expand the execution path and decision cues"));
    heading.append(&glyph);
    heading.append(&title);
    heading.append(&state);
    heading.append(&toggle);

    let subtitle_text = latest
        .map(|node| format!("{} · {}", node.tool, node.purpose))
        .unwrap_or_default();
    let subtitle = gtk4::Label::new(Some(&subtitle_text));
    subtitle.add_css_class("hypr-trace-subtitle");
    subtitle.set_xalign(0.0);
    subtitle.set_wrap(true);
    subtitle.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    subtitle.set_margin_start(30);
    subtitle.set_margin_end(12);
    subtitle.set_margin_bottom(8);

    let body = gtk4::Box::new(gtk4::Orientation::Vertical, 7);
    body.add_css_class("hypr-trace-body");
    for (index, node) in nodes.iter().enumerate() {
        let step = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
        step.add_css_class("hypr-trace-step");
        let marker = gtk4::Label::new(Some(&format!("{:02}", node.step)));
        marker.add_css_class("hypr-trace-marker");
        marker.set_valign(gtk4::Align::Start);
        let content = gtk4::Box::new(gtk4::Orientation::Vertical, 3);
        content.set_hexpand(true);
        let top = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        let tool = gtk4::Label::new(Some(&node.tool));
        tool.add_css_class("hypr-trace-tool");
        tool.set_xalign(0.0);
        let status = gtk4::Label::new(Some(&node.status.replace('_', " ").to_ascii_uppercase()));
        status.add_css_class("hypr-trace-status");
        status.add_css_class(match node.status.as_str() {
            "ok" => "hypr-trace-ok",
            "blocked" | "rejected" | "timed_out" | "timeout" => "hypr-trace-warn",
            "error" | "failed" | "stopped" | "cancelled" => "hypr-trace-failed",
            _ => "hypr-trace-active",
        });
        top.append(&tool);
        top.append(&status);
        let summary = gtk4::Label::new(Some(&node.summary));
        summary.add_css_class("hypr-trace-summary");
        summary.set_xalign(0.0);
        summary.set_wrap(true);
        summary.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
        let purpose = gtk4::Label::new(Some(&format!("PURPOSE  {}", node.purpose)));
        purpose.add_css_class("hypr-trace-purpose");
        purpose.set_xalign(0.0);
        purpose.set_wrap(true);
        purpose.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
        content.append(&top);
        content.append(&summary);
        content.append(&purpose);
        step.append(&marker);
        step.append(&content);
        body.append(&step);
        if index + 1 < nodes.len() {
            let connector = gtk4::Label::new(Some("│"));
            connector.add_css_class("hypr-trace-connector");
            connector.set_halign(gtk4::Align::Start);
            connector.set_margin_start(8);
            body.append(&connector);
        }
    }

    let revealer = gtk4::Revealer::new();
    revealer.set_transition_type(gtk4::RevealerTransitionType::SlideDown);
    revealer.set_transition_duration(160);
    revealer.set_reveal_child(false);
    revealer.set_child(Some(&body));
    let revealer_ref = revealer.clone();
    toggle.connect_toggled(move |button| {
        revealer_ref.set_reveal_child(button.is_active());
        button.set_label(if button.is_active() { "Collapse" } else { "Inspect" });
    });

    graph.append(&heading);
    graph.append(&subtitle);
    graph.append(&revealer);
    graph
}

fn render_diff_pango(diff: &str) -> String {
    let dark = !gtk4::is_initialized() || libadwaita::StyleManager::default().is_dark();
    let (add_fg, add_bg, del_fg, del_bg, hunk_fg) = if dark {
        ("#76D098", "#162A22", "#F5B8B0", "#2E1A1C", "#69BEE1")
    } else {
        ("#165D41", "#E6F4EC", "#8E281E", "#FBEAE8", "#1B5D8C")
    };
    let mut out = String::with_capacity(diff.len() * 2);
    for (i, line) in diff.lines().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let esc = markup_escape_text(line);
        if line.starts_with("@@") {
            out.push_str(&format!("<span foreground=\"{hunk_fg}\"><b>{esc}</b></span>"));
        } else if line.starts_with('+') && !line.starts_with("+++") {
            out.push_str(&format!(
                "<span background=\"{add_bg}\" foreground=\"{add_fg}\">{esc}</span>"
            ));
        } else if line.starts_with('-') && !line.starts_with("---") {
            out.push_str(&format!(
                "<span background=\"{del_bg}\" foreground=\"{del_fg}\">{esc}</span>"
            ));
        } else if line.starts_with("+++") || line.starts_with("---") {
            out.push_str(&format!("<b>{esc}</b>"));
        } else {
            out.push_str(&esc);
        }
    }
    out
}

fn artifact_title(kind: PreviewKind) -> (&'static str, &'static str) {
    match kind {
        PreviewKind::Html => ("Web page", "HTML"),
        PreviewKind::Svg => ("Vector image", "SVG"),
        PreviewKind::Markdown => ("Document", "Markdown"),
        PreviewKind::Pdf => ("PDF document", "PDF"),
        PreviewKind::Image => ("Image", "Image"),
        PreviewKind::CodeOrText => ("Text", "Text"),
    }
}

fn extract_artifact_title(kind: PreviewKind, code: &str) -> String {
    let fallback = artifact_title(kind).0;
    let extracted: Option<String> = match kind {
        PreviewKind::Html | PreviewKind::Svg => {
            let lower = code.to_ascii_lowercase();
            lower.find("<title>").and_then(|start| {
                let body_start = start + 7;
                lower[body_start..].find("</title>").map(|rel_end| {
                    code[body_start..body_start + rel_end]
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
            })
        }
        PreviewKind::Markdown => code
            .lines()
            .map(str::trim)
            .find(|l| l.starts_with('#'))
            .map(|l| l.trim_start_matches('#').trim().to_string()),
        _ => None,
    };
    match extracted {
        Some(t) if !t.is_empty() => {
            let mut chars = t.chars();
            let short: String = chars.by_ref().take(42).collect();
            if chars.next().is_some() {
                format!("{short}…")
            } else {
                short
            }
        }
        _ => fallback.to_string(),
    }
}

/// Claude-style inline artifact: a live preview of HTML / SVG / Markdown inside the message,
/// with Preview / Code tabs, Copy, and Expand (opens the full in-window preview viewer).
fn build_artifact_card(
    kind: PreviewKind,
    lang: &str,
    code: &str,
    on_expand: PreviewCallback,
    live: bool,
) -> gtk4::Box {
    let card = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    card.add_css_class("artifact-card");
    card.set_overflow(gtk4::Overflow::Hidden);

    let (_, badge) = artifact_title(kind);
    let title = extract_artifact_title(kind, code);
    let header = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    header.add_css_class("artifact-header");

    let kind_icon = gtk4::Image::from_icon_name(if kind == PreviewKind::Markdown {
        "hp-file-symbolic"
    } else {
        "hp-code-symbolic"
    });
    kind_icon.add_css_class("artifact-kind-icon");
    kind_icon.set_valign(gtk4::Align::Center);
    let title_col = gtk4::Box::new(gtk4::Orientation::Vertical, 2);
    title_col.set_hexpand(true);
    let title_lbl = gtk4::Label::new(Some(&title));
    title_lbl.add_css_class("artifact-title");
    title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    title_lbl.set_xalign(0.0);
    let lines = code.lines().count().max(1);
    let meta_lbl = gtk4::Label::new(Some(&format!(
        "{badge} · {lines} line{}",
        if lines == 1 { "" } else { "s" }
    )));
    meta_lbl.add_css_class("artifact-meta");
    meta_lbl.set_xalign(0.0);
    title_col.append(&title_lbl);
    title_col.append(&meta_lbl);

    // Segmented Preview / Code switch
    let seg = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    seg.add_css_class("artifact-segmented");
    seg.set_valign(gtk4::Align::Center);
    let preview_tab = gtk4::ToggleButton::with_label("Preview");
    preview_tab.set_tooltip_text(Some("Show rendered preview"));
    let code_tab = gtk4::ToggleButton::with_label("Code");
    code_tab.set_tooltip_text(Some("Show raw source code"));
    code_tab.set_group(Some(&preview_tab));
    seg.append(&preview_tab);
    seg.append(&code_tab);

    let expand_btn = icon_action_button("hp-expand-symbolic", "Open in full viewer");
    {
        let on_expand_btn = on_expand.clone();
        let code_owned = code.to_string();
        let file_title = format!("artifact.{}", if lang.is_empty() { "txt" } else { lang });
        expand_btn.connect_clicked(move |_| on_expand_btn(kind, file_title.clone(), code_owned.clone()));
    }

    header.append(&kind_icon);
    header.append(&title_col);
    header.append(&seg);
    header.append(&copy_button(code, "Copy source", false));
    header.append(&expand_btn);

    let stack = gtk4::Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::Crossfade);
    stack.set_transition_duration(120);
    stack.set_vhomogeneous(false);
    stack.set_interpolate_size(true);
    stack.add_named(&code_scroller(code), Some("code"));

    // The preview page is built lazily so older replies don't each spawn a web view.
    let built = Rc::new(std::cell::Cell::new(false));
    let show_preview: Rc<dyn Fn()> = {
        let stack = stack.clone();
        let built = built.clone();
        let code = code.to_string();
        let on_expand = on_expand.clone();
        Rc::new(move || {
            if !built.get() {
                built.set(true);
                stack.add_named(&build_inline_preview(kind, &code, &on_expand), Some("preview"));
            }
            stack.set_visible_child_name("preview");
        })
    };
    {
        let show = show_preview.clone();
        preview_tab.connect_toggled(move |b| {
            if b.is_active() {
                show();
            }
        });
    }
    {
        let stack = stack.clone();
        code_tab.connect_toggled(move |b| {
            if b.is_active() {
                stack.set_visible_child_name("code");
            }
        });
    }
    if live {
        preview_tab.set_active(true);
    } else {
        code_tab.set_active(true);
        stack.set_visible_child_name("code");
    }

    card.append(&header);
    card.append(&stack);
    card
}

/// Builds the live preview body of an artifact card.
fn build_inline_preview(kind: PreviewKind, code: &str, on_expand: &PreviewCallback) -> gtk4::Widget {
    match kind {
        PreviewKind::Svg => {
            let bytes = gtk4::glib::Bytes::from(code.as_bytes());
            match gtk4::gdk::Texture::from_bytes(&bytes) {
                Ok(texture) => {
                    // Never upscale: an SVG rasterized at its intrinsic size and stretched
                    // looks blurry. Show it at natural size (shrinking only if too wide).
                    let pic = gtk4::Picture::for_paintable(&texture);
                    pic.set_content_fit(gtk4::ContentFit::ScaleDown);
                    pic.set_can_shrink(true);
                    pic.set_halign(gtk4::Align::Center);
                    pic.set_valign(gtk4::Align::Center);
                    let canvas = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
                    canvas.add_css_class("artifact-preview-image");
                    canvas.set_size_request(-1, texture.height().clamp(120, INLINE_PREVIEW_HEIGHT) + 32);
                    canvas.append(&pic);
                    pic.set_vexpand(true);
                    canvas.upcast()
                }
                Err(_) => inline_web_preview(&crate::preview::wrap_svg_as_html(code), on_expand),
            }
        }
        PreviewKind::Markdown => {
            // Rendered inline at full height; the thread itself scrolls. Expand opens the
            // full viewer for long documents.
            let body = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
            body.add_css_class("artifact-preview-doc");
            render_markdown_widgets(&body, code);
            body.upcast()
        }
        _ => inline_web_preview(code, on_expand),
    }
}

/// A WebView for untrusted (usually model-generated) pages. JavaScript stays on so interactive
/// artifacts work, but the page is contained:
/// - an ephemeral network session (no cookies/storage/cache shared with Web Portals);
/// - no automatic popups and no cross-file reads from `file://` pages;
/// - clicked links open in the user's browser instead of navigating the preview away.
#[cfg(feature = "web-portal")]
pub fn sandboxed_preview_webview() -> webkit6::WebView {
    use webkit6::prelude::*;
    let session = webkit6::NetworkSession::new_ephemeral();
    let settings = webkit6::Settings::new();
    settings.set_enable_javascript(true);
    settings.set_enable_webgl(true);
    settings.set_javascript_can_open_windows_automatically(false);
    settings.set_allow_file_access_from_file_urls(false);
    settings.set_allow_universal_access_from_file_urls(false);
    let wv = webkit6::WebView::builder()
        .network_session(&session)
        .settings(&settings)
        .build();
    wv.connect_decide_policy(|view, decision, kind| {
        if kind != webkit6::PolicyDecisionType::NavigationAction
            && kind != webkit6::PolicyDecisionType::NewWindowAction
        {
            return false;
        }
        let Some(nav) = decision.downcast_ref::<webkit6::NavigationPolicyDecision>() else {
            return false;
        };
        let Some(action) = nav.navigation_action() else {
            return false;
        };
        let new_window = kind == webkit6::PolicyDecisionType::NewWindowAction;
        if !new_window && action.navigation_type() != webkit6::NavigationType::LinkClicked {
            return false;
        }
        let target = action
            .request()
            .and_then(|r| r.uri())
            .map(|u| u.to_string())
            .unwrap_or_default();
        let strip = |u: &str| u.split('#').next().unwrap_or_default().to_string();
        let current = view.uri().map(|u| u.to_string()).unwrap_or_default();
        if !new_window && strip(&target) == strip(&current) {
            return false; // in-page anchor
        }
        if target.starts_with("http://") || target.starts_with("https://") {
            crate::ui::open_uri_external(&target);
        }
        decision.ignore();
        true
    });
    wv
}

#[cfg(feature = "web-portal")]
fn inline_web_preview(html: &str, _on_expand: &PreviewCallback) -> gtk4::Widget {
    use webkit6::prelude::*;
    let wv = sandboxed_preview_webview();
    wv.set_size_request(-1, INLINE_PREVIEW_HEIGHT);
    wv.set_hexpand(true);
    wv.add_css_class("artifact-preview-canvas");
    wv.load_html(html, None);
    wv.upcast()
}

#[cfg(not(feature = "web-portal"))]
fn inline_web_preview(html: &str, on_expand: &PreviewCallback) -> gtk4::Widget {
    let box_root = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    box_root.set_halign(gtk4::Align::Center);
    box_root.set_valign(gtk4::Align::Center);
    box_root.set_margin_top(24);
    box_root.set_margin_bottom(24);
    box_root.set_margin_start(16);
    box_root.set_margin_end(16);

    #[cfg(target_os = "windows")]
    let desc_text = "Render this HTML artifact live inside the WebView2 Preview panel or open it in your default browser.";
    #[cfg(not(target_os = "windows"))]
    let desc_text = "Open this HTML document in your default browser for full live rendering.";

    let lbl = gtk4::Label::new(Some(desc_text));
    lbl.add_css_class("artifact-meta");
    lbl.set_wrap(true);
    lbl.set_justify(gtk4::Justification::Center);

    let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    actions.set_halign(gtk4::Align::Center);

    #[cfg(target_os = "windows")]
    {
        let live_btn = gtk4::Button::with_label("Open Live Preview");
        live_btn.add_css_class("suggested-action");
        let cb = on_expand.clone();
        let html_owned = html.to_string();
        live_btn.connect_clicked(move |_| {
            cb(PreviewKind::Html, "artifact.html".to_string(), html_owned.clone());
        });
        actions.append(&live_btn);
    }
    #[cfg(not(target_os = "windows"))]
    let _ = on_expand;

    let browser_btn = gtk4::Button::with_label("Open in Browser");
    browser_btn.add_css_class("hypr-action-pill");
    let html_browser = html.to_string();
    browser_btn.connect_clicked(move |_| {
        crate::ui::open_html_in_browser(&html_browser, "artifact");
    });
    actions.append(&browser_btn);

    box_root.append(&lbl);
    box_root.append(&actions);
    box_root.upcast()
}

fn build_table_card(headers: &[String], rows: &[Vec<String>]) -> gtk4::Frame {
    let frame = gtk4::Frame::new(None);
    frame.add_css_class("md-table-card");
    frame.set_overflow(gtk4::Overflow::Hidden);

    let scroller = gtk4::ScrolledWindow::new();
    scroller.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Never);

    let grid = gtk4::Grid::new();
    grid.set_column_spacing(0);
    grid.set_row_spacing(0);
    grid.add_css_class("md-table-grid");

    for (c, h) in headers.iter().enumerate() {
        let lbl = gtk4::Label::new(Some(h));
        lbl.add_css_class("md-table-header");
        lbl.add_css_class("md-table-th");
        lbl.set_xalign(0.0);
        lbl.set_hexpand(true);
        grid.attach(&lbl, c as i32, 0, 1, 1);
    }

    for (r, row) in rows.iter().enumerate() {
        let is_last = r + 1 == rows.len();
        for (c, cell) in row.iter().enumerate() {
            let lbl = gtk4::Label::new(Some(cell));
            lbl.add_css_class("md-table-td");
            if r % 2 == 1 {
                lbl.add_css_class("md-table-row-alt");
            }
            if is_last {
                lbl.add_css_class("md-table-td-last");
            }
            lbl.set_xalign(0.0);
            lbl.set_hexpand(true);
            lbl.set_selectable(true);
            grid.attach(&lbl, c as i32, (r + 1) as i32, 1, 1);
        }
    }

    scroller.set_child(Some(&grid));
    frame.set_child(Some(&scroller));
    frame
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_headings_lists_code_quotes_tables_and_escapes_xml() {
        let md = "# Title <1>\n\nHello **world** & `a < b`!\n\n- [x] Task one\n- Item two\n\n> Quoted line\n\n| Col1 | Col2 |\n| --- | --- |\n| A | B |\n\n```bash\necho \"hi\"\n```\n";
        let blocks = parse_markdown_blocks(md);
        assert!(matches!(blocks[0], MdBlock::Heading { level: 1, .. }));
        assert!(matches!(blocks[1], MdBlock::Paragraph { ref pango } if pango.contains("<b>world</b>") && pango.contains("&amp;") && pango.contains("a &lt; b")));
        assert!(matches!(blocks[2], MdBlock::ListItem { ref bullet, .. } if bullet == "☑"));
        assert!(matches!(blocks[3], MdBlock::ListItem { ref bullet, .. } if bullet == "•"));
        assert!(matches!(blocks[4], MdBlock::Blockquote { .. }));
        assert!(matches!(blocks[5], MdBlock::Table { .. }));
        assert!(matches!(blocks[6], MdBlock::Code { ref lang, .. } if lang == "bash"));
    }

    #[test]
    fn coalesces_claude_style_tool_cards() {
        let md = "**✓ Ran** · `wg show`\n```text\ninterface: wg0\n```\n\n**⛔ Blocked** · `rm -rf /`\n```text\nBlocked\n```\n\n**✓ Ran** · `xdg-open a.jpg`\n> *(no output)*\n";
        let blocks = parse_markdown_blocks(md);
        assert_eq!(blocks.len(), 3);
        assert!(matches!(
            blocks[0],
            MdBlock::ToolCard {
                status: ToolCardStatus::Ok,
                ref verb,
                ref summary,
                output: Some(ref out),
                ..
            } if verb == "Ran" && summary == "wg show" && out.contains("wg0")
        ));
        assert!(matches!(
            blocks[1],
            MdBlock::ToolCard {
                status: ToolCardStatus::Blocked,
                ref summary,
                ..
            } if summary == "rm -rf /"
        ));
        assert!(matches!(
            blocks[2],
            MdBlock::ToolCard {
                status: ToolCardStatus::Ok,
                output: None,
                ..
            }
        ));
    }

    #[test]
    fn tool_card_unescapes_shell_ampersands_and_redirects() {
        let md = "**✓ Ran** · `cd ~/Downloads && ls -la 2>&1`\n```text\ntotal 4\n```\n";
        let blocks = parse_markdown_blocks(md);
        assert_eq!(blocks.len(), 1);
        assert!(matches!(
            blocks[0],
            MdBlock::ToolCard {
                status: ToolCardStatus::Ok,
                ref summary,
                ..
            } if summary == "cd ~/Downloads && ls -la 2>&1"
        ));
    }

    #[test]
    fn parses_execution_trace_blocks_as_graphs() {
        let nodes = vec![crate::agent::ToolTraceNode {
            step: 1,
            tool: "web_search".into(),
            summary: "HyprPilot release".into(),
            purpose: "Find the latest release".into(),
            status: "running".into(),
        }];
        let json = serde_json::to_string(&nodes).unwrap();
        let blocks = parse_markdown_blocks(&format!("```hyprpilot-trace\n{json}\n```\n"));
        assert!(matches!(
            &blocks[0],
            MdBlock::ToolTraceGraph { nodes: parsed } if parsed == &nodes
        ));
    }
}

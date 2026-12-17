//! Conversation Export (Markdown, styled HTML, JSON) and Import (JSON) for HyprPilot.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use crate::attachments::format_prompt_for_display;
use crate::storage::db::{ChatMessage, HistoryDb};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedMessage {
    pub role: String,
    pub content: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedConversation {
    pub title: String,
    #[serde(default)]
    pub provider_id: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub exported_at: String,
    pub messages: Vec<ExportedMessage>,
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Sanitizes a conversation title into a safe default filename (e.g. `arch-tips.md`).
pub fn suggested_export_filename(title: &str, ext: &str) -> String {
    let clean_ext = ext.trim().trim_start_matches('.');
    let ext = if clean_ext.is_empty() { "md" } else { clean_ext };
    let slug: String = title
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let collapsed: Vec<&str> = slug.split('-').filter(|s| !s.is_empty()).collect();
    let stem = if collapsed.is_empty() {
        "hyprpilot-chat".to_string()
    } else {
        collapsed.join("-").chars().take(60).collect()
    };
    format!("{stem}.{ext}")
}

fn render_markdown_to_safe_html(md: &str) -> String {
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(md, opts).map(|ev| match ev {
        Event::Html(raw) => Event::Text(raw),
        Event::InlineHtml(raw) => Event::Text(raw),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => {
            let lower = dest_url.trim().to_ascii_lowercase();
            let safe_url = if lower.starts_with("http://")
                || lower.starts_with("https://")
                || lower.starts_with("mailto:")
                || lower.starts_with('#')
            {
                dest_url
            } else {
                "#".into()
            };
            Event::Start(Tag::Link {
                link_type,
                dest_url: safe_url,
                title,
                id,
            })
        }
        other => other,
    });
    let mut out = String::new();
    let _ = TagEnd::Paragraph;
    pulldown_cmark::html::push_html(&mut out, parser);
    out
}

/// Formats a conversation as clean GitHub-flavored Markdown.
pub fn render_markdown(title: &str, messages: &[ChatMessage]) -> String {
    let mut out = format!("# {}\n\n", title.trim());
    for m in messages {
        let heading = match m.role.as_str() {
            "user" => "## You",
            "assistant" => "## Assistant",
            other => other,
        };
        out.push_str(heading);
        if m.role == "assistant" {
            if let Some(model) = m.model.as_deref().filter(|s| !s.is_empty()) {
                out.push_str(&format!(" (`{model}`)"));
            }
        }
        out.push_str("\n\n");
        let text = if m.role == "user" {
            format_prompt_for_display(&m.content)
        } else {
            crate::agent::strip_tool_trace_blocks(&m.content)
        };
        out.push_str(text.trim());
        out.push_str("\n\n---\n\n");
    }
    out
}

/// Formats a conversation as a self-contained Obsidian Slate styled HTML document.
pub fn render_html(title: &str, messages: &[ChatMessage]) -> String {
    let mut body = String::new();
    for m in messages {
        let is_user = m.role == "user";
        let cls = if is_user { "turn user" } else { "turn assistant" };
        let role_lbl = if is_user {
            "You".to_string()
        } else if let Some(model) = m.model.as_deref().filter(|s| !s.is_empty()) {
            format!("Assistant · {}", html_escape(model))
        } else {
            "Assistant".to_string()
        };
        let display = if is_user {
            format_prompt_for_display(&m.content)
        } else {
            crate::agent::strip_tool_trace_blocks(&m.content)
        };
        let rendered = if is_user {
            format!("<pre class=\"msg\">{}</pre>", html_escape(display.trim()))
        } else {
            format!("<div class=\"md\">{}</div>", render_markdown_to_safe_html(display.trim()))
        };
        body.push_str(&format!(
            "<article class=\"{cls}\"><div class=\"role\">{role_lbl}</div>{rendered}</article>\n",
        ));
    }
    format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\">\
         <title>{}</title><style>\
         body{{margin:0;background:#0D1017;color:#ECEFF4;font-family:-apple-system,BlinkMacSystemFont,Segoe UI,Inter,sans-serif;line-height:1.6}}\
         .wrap{{max-width:820px;margin:0 auto;padding:36px 24px 64px}}\
         h1{{font-size:26px;border-bottom:1px solid #263044;padding-bottom:12px;margin-bottom:24px}}\
         .turn{{margin:18px 0;padding:14px 18px;border-radius:14px;border:1px solid #263044;background:#141924}}\
         .turn.user{{background:#1D2536;border-color:#34435E}}\
         .role{{font-size:12px;font-weight:700;color:#69BEE1;text-transform:uppercase;letter-spacing:.04em;margin-bottom:8px}}\
         .turn.user .role{{color:#D97757}}\
         pre.msg{{margin:0;white-space:pre-wrap;word-wrap:break-word;font-family:inherit;font-size:14.5px}}\
         .md p{{margin:8px 0}} .md h1,.md h2,.md h3{{margin:14px 0 6px;border:none;padding:0;font-size:18px}}\
         .md pre{{background:#090C12;border:1px solid #263044;border-radius:8px;padding:10px 12px;overflow-x:auto}}\
         .md code{{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:13px;background:#1D2536;padding:1px 5px;border-radius:4px}}\
         .md pre code{{background:transparent;padding:0}}\
         .md blockquote{{margin:8px 0;padding:4px 12px;border-left:3px solid #69BEE1;color:#B8C4D9}}\
         .md table{{border-collapse:collapse;width:100%;margin:10px 0}} .md th,.md td{{border:1px solid #263044;padding:6px 10px;text-align:left}}\
         .md a{{color:#69BEE1}}\
         </style></head><body><div class=\"wrap\"><h1>{}</h1>{}</div></body></html>",
        html_escape(title),
        html_escape(title),
        body
    )
}

/// Exports conversation `cid` to `path` (`.md`, `.html`, or `.json` based on extension).
pub fn export_conversation_to_path(db: &HistoryDb, cid: i64, path: &Path) -> Result<usize> {
    let convs = db.list_conversations("")?;
    let summary = convs
        .into_iter()
        .find(|c| c.id == cid)
        .context("conversation not found in history database")?;
    let messages = db.get_messages(cid)?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("md")
        .to_ascii_lowercase();

    let payload = match ext.as_str() {
        "json" => {
            let exported = ExportedConversation {
                title: summary.title,
                provider_id: summary.provider_id,
                model: summary.model,
                exported_at: chrono::Utc::now().to_rfc3339(),
                messages: messages
                    .iter()
                    .map(|m| ExportedMessage {
                        role: m.role.clone(),
                        content: m.content.clone(),
                        model: m.model.clone().unwrap_or_default(),
                        created_at: m.created_at.clone(),
                    })
                    .collect(),
            };
            serde_json::to_string_pretty(&exported)?
        }
        "html" | "htm" => render_html(&summary.title, &messages),
        _ => render_markdown(&summary.title, &messages),
    };

    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, payload)
        .with_context(|| format!("failed to write exported chat to {}", path.display()))?;
    Ok(messages.len())
}

/// Imports a conversation from a HyprPilot JSON file (or a plain JSON array of `{role, content}` messages).
pub fn import_conversation_from_json(db: &HistoryDb, path: &Path) -> Result<(i64, String, usize)> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("failed to read '{}'", path.display()))?;

    let (title, provider_id, model, messages) =
        if let Ok(conv) = serde_json::from_str::<ExportedConversation>(&raw) {
            (conv.title, conv.provider_id, conv.model, conv.messages)
        } else if let Ok(arr) = serde_json::from_str::<Vec<ExportedMessage>>(&raw) {
            let fallback_title = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Imported chat")
                .to_string();
            (fallback_title, "imported".to_string(), String::new(), arr)
        } else {
            bail!("unsupported JSON format — expected a HyprPilot export or array of {{role, content}} messages");
        };

    if messages.is_empty() {
        bail!("JSON file contains zero messages to import");
    }

    let clean_title = if title.trim().is_empty() {
        "Imported chat".to_string()
    } else {
        title.trim().to_string()
    };
    let prov = if provider_id.trim().is_empty() {
        "imported"
    } else {
        provider_id.trim()
    };
    let cid = db.create_conversation(&clean_title, prov, &model)?;
    let mut count = 0usize;
    for m in &messages {
        let role = match m.role.trim().to_ascii_lowercase().as_str() {
            "user" => "user",
            "assistant" | "model" => "assistant",
            _ => continue,
        };
        let msg_model = if m.model.trim().is_empty() {
            None
        } else {
            Some(m.model.trim())
        };
        db.add_message_with_meta(cid, role, &m.content, msg_model, None)?;
        count += 1;
    }
    Ok((cid, clean_title, count))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_markdown_html_and_roundtrips_json_import() {
        let dir = std::env::temp_dir().join(format!("hyprpilot-export-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let db = HistoryDb::open(&dir.join("hist.db")).unwrap();
        let cid = db.create_conversation("Arch Tips", "openai", "gpt-4o").unwrap();
        db.add_message(cid, "user", "How do I check disk usage?").unwrap();
        db.add_message_with_meta(
            cid,
            "assistant",
            "## Check Disk\n\n- Run `df -h`\n<script>alert(1)</script>",
            Some("gpt-4o-mini"),
            None,
        )
        .unwrap();

        let md_path = dir.join("chat.md");
        let html_path = dir.join("chat.html");
        let json_path = dir.join("chat.json");

        assert_eq!(export_conversation_to_path(&db, cid, &md_path).unwrap(), 2);
        assert_eq!(export_conversation_to_path(&db, cid, &html_path).unwrap(), 2);
        assert_eq!(export_conversation_to_path(&db, cid, &json_path).unwrap(), 2);

        assert!(fs::read_to_string(&md_path).unwrap().contains("# Arch Tips"));
        let html = fs::read_to_string(&html_path).unwrap();
        assert!(html.contains("<article class=\"turn user\">"));
        assert!(html.contains("<h2>Check Disk</h2>"));
        assert!(html.contains("<code>df -h</code>"));
        assert!(!html.contains("<script>alert(1)</script>"));
        assert_eq!(suggested_export_filename("Arch Tips & Setup!", "html"), "arch-tips-setup.html");

        let (new_cid, imported_title, count) =
            import_conversation_from_json(&db, &json_path).unwrap();
        assert_ne!(new_cid, cid);
        assert_eq!(imported_title, "Arch Tips");
        assert_eq!(count, 2);
        let imported_msgs = db.get_messages(new_cid).unwrap();
        assert_eq!(imported_msgs.len(), 2);
        assert_eq!(imported_msgs[1].model.as_deref(), Some("gpt-4o-mini"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_strips_internal_tool_trace_blocks() {
        let trace = crate::agent::format_tool_trace_block(&[crate::agent::ToolTraceNode {
            step: 1,
            tool: "run_shell".into(),
            summary: "df -h".into(),
            purpose: "Check disk usage".into(),
            status: "ok".into(),
            ..Default::default()
        }])
        .unwrap();
        let msg = ChatMessage {
            id: 1,
            conversation_id: 1,
            role: "assistant".into(),
            content: format!("Disk looks healthy.{trace}"),
            model: Some("test-model".into()),
            stats_json: None,
            created_at: String::new(),
        };
        let md = render_markdown("Disk Check", &[msg.clone()]);
        assert!(md.contains("Disk looks healthy."));
        assert!(!md.contains("hyprpilot-trace"));

        let html = render_html("Disk Check", &[msg]);
        assert!(html.contains("Disk looks healthy."));
        assert!(!html.contains("hyprpilot-trace"));
    }
}

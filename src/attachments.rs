//! File & image attachment loading, base64 encoding, and multimodal prompt serialization.
//!
//! Text/code/PDF attachments are formatted as clean fenced blocks, while images
//! (`png`, `jpg`, `jpeg`, `webp`, `gif`) are encoded with a lightweight marker
//! (`<!-- hyprpilot-img:<mime>:<name>:<base64> -->`) that [`crate::ai`] translates
//! into native multimodal vision payloads for OpenAI, Anthropic, and Gemini.

use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;

const MAX_IMAGE_BYTES: u64 = 12 * 1024 * 1024;
const MAX_TEXT_BYTES: u64 = 512 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachmentKind {
    Image { mime_type: String, base64: String },
    Text { content: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    pub filename: String,
    pub kind: AttachmentKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedImagePart {
    pub mime_type: String,
    pub filename: String,
    pub base64: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedPromptParts {
    pub text: String,
    pub images: Vec<ParsedImagePart>,
}

/// Standard RFC 4648 base64 encoder.
pub fn encode_base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn image_mime_for_ext(ext: &str) -> Option<&'static str> {
    match ext.to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

/// Loads a local file or image as an [`Attachment`], enforcing safe size limits.
pub fn load_attachment(path: &Path) -> Result<Attachment> {
    let meta = fs::metadata(path)
        .with_context(|| format!("cannot read attachment '{}'", path.display()))?;
    if !meta.is_file() {
        bail!("'{}' is not a regular file", path.display());
    }
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("attachment")
        .replace([':', '\n', '\r'], "_");
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    if let Some(mime) = image_mime_for_ext(ext) {
        if meta.len() > MAX_IMAGE_BYTES {
            bail!(
                "image '{}' is too large ({:.1} MB; max 12 MB)",
                filename,
                meta.len() as f64 / (1024.0 * 1024.0)
            );
        }
        let bytes = fs::read(path)?;
        return Ok(Attachment {
            filename,
            kind: AttachmentKind::Image {
                mime_type: mime.to_string(),
                base64: encode_base64(&bytes),
            },
        });
    }

    if ext.eq_ignore_ascii_case("pdf") {
        let extracted = crate::preview::extract_pdf_text_range(path, 1, 10)
            .with_context(|| format!("failed to extract text from PDF '{filename}'"))?;
        let trimmed: String = extracted.chars().take(120_000).collect();
        if trimmed.trim().is_empty() {
            bail!(
                "PDF '{}' contains no extractable text in pages 1-10 (it may be scanned or image-only)",
                filename
            );
        }
        return Ok(Attachment {
            filename,
            kind: AttachmentKind::Text { content: trimmed },
        });
    }

    if meta.len() > MAX_TEXT_BYTES {
        bail!(
            "file '{}' is too large ({:.0} KB; max 512 KB for text attachments)",
            filename,
            meta.len() as f64 / 1024.0
        );
    }
    let bytes = fs::read(path)?;
    let text = String::from_utf8(bytes).with_context(|| {
        format!("'{}' is not a supported image, PDF, or UTF-8 text file", filename)
    })?;
    Ok(Attachment {
        filename,
        kind: AttachmentKind::Text { content: text },
    })
}

/// Composes a user prompt string with all attached files and images embedded cleanly.
pub fn compose_prompt_with_attachments(prompt: &str, attachments: &[Attachment]) -> String {
    if attachments.is_empty() {
        return prompt.to_string();
    }
    let mut out = String::new();
    for att in attachments {
        match &att.kind {
            AttachmentKind::Text { content } => {
                out.push_str(&format!(
                    "[Attached file: {}]\n```\n{}\n```\n\n",
                    att.filename,
                    content.trim_end()
                ));
            }
            AttachmentKind::Image { mime_type, base64 } => {
                out.push_str(&format!(
                    "<!-- hyprpilot-img:{mime_type}:{}:{base64} -->\n",
                    att.filename
                ));
            }
        }
    }
    out.push_str(prompt.trim());
    out
}

/// Splits a stored prompt string into plain text and any embedded [`ParsedImagePart`]s.
pub fn extract_prompt_parts(content: &str) -> ParsedPromptParts {
    const PREFIX: &str = "<!-- hyprpilot-img:";
    const SUFFIX: &str = " -->";

    let mut text = String::with_capacity(content.len());
    let mut images = Vec::new();
    let mut rest = content;

    while let Some(start) = rest.find(PREFIX) {
        text.push_str(&rest[..start]);
        let after_prefix = &rest[start + PREFIX.len()..];
        if let Some(end) = after_prefix.find(SUFFIX) {
            let payload = &after_prefix[..end];
            let mut parts = payload.splitn(3, ':');
            if let (Some(mime), Some(filename), Some(b64)) =
                (parts.next(), parts.next(), parts.next())
            {
                if !mime.is_empty() && !b64.is_empty() {
                    images.push(ParsedImagePart {
                        mime_type: mime.to_string(),
                        filename: filename.to_string(),
                        base64: b64.to_string(),
                    });
                }
            }
            rest = &after_prefix[end + SUFFIX.len()..];
            if let Some(stripped) = rest.strip_prefix('\n') {
                rest = stripped;
            }
        } else {
            text.push_str(&rest[start..]);
            rest = "";
            break;
        }
    }
    text.push_str(rest);

    ParsedPromptParts {
        text: text.trim().to_string(),
        images,
    }
}

/// Replaces raw base64 image markers with concise display labels (`[Image: photo.png]`) for UI bubbles.
pub fn format_prompt_for_display(content: &str) -> String {
    let parsed = extract_prompt_parts(content);
    if parsed.images.is_empty() {
        return content.to_string();
    }
    let mut out = String::new();
    for img in &parsed.images {
        out.push_str(&format!("[Image: {}]\n", img.filename));
    }
    out.push_str(&parsed.text);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_image_and_text_attachments_cleanly() {
        let atts = vec![
            Attachment {
                filename: "diagram.png".into(),
                kind: AttachmentKind::Image {
                    mime_type: "image/png".into(),
                    base64: encode_base64(b"\x89PNG\r\n"),
                },
            },
            Attachment {
                filename: "hello.rs".into(),
                kind: AttachmentKind::Text {
                    content: "fn main() {}".into(),
                },
            },
        ];
        let composed = compose_prompt_with_attachments("Explain these", &atts);
        let parts = extract_prompt_parts(&composed);
        assert_eq!(parts.images.len(), 1);
        assert_eq!(parts.images[0].mime_type, "image/png");
        assert_eq!(parts.images[0].filename, "diagram.png");
        assert!(parts.text.contains("fn main() {}"));
        assert!(parts.text.contains("Explain these"));

        let display = format_prompt_for_display(&composed);
        assert!(display.contains("[Image: diagram.png]"));
        assert!(!display.contains("hyprpilot-img:"));
    }
}

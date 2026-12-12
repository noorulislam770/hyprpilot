//! Multi-format file preview classification, Poppler PDF helpers, and HTML/SVG transforms.

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewKind {
    Html,
    Svg,
    Markdown,
    Pdf,
    Image,
    CodeOrText,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PdfInfo {
    pub pages: u32,
    pub title: Option<String>,
}

pub fn detect_preview_kind(path: &Path) -> PreviewKind {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" | "xhtml" => PreviewKind::Html,
        "svg" => PreviewKind::Svg,
        "md" | "markdown" | "mdx" => PreviewKind::Markdown,
        "pdf" => PreviewKind::Pdf,
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico" | "avif" => PreviewKind::Image,
        _ => PreviewKind::CodeOrText,
    }
}

pub fn expand_user_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if trimmed == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    }
    if let Some(rest) = trimmed
        .strip_prefix("~/")
        .or_else(|| trimmed.strip_prefix("~\\"))
    {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(trimmed)
}

pub fn inspect_pdf(path: &Path) -> Result<PdfInfo> {
    let out = Command::new("pdfinfo")
        .arg(path)
        .output()
        .with_context(|| {
            format!(
                "failed to run pdfinfo ({})",
                crate::platform::desktop::poppler_install_hint()
            )
        })?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        anyhow::bail!("pdfinfo failed: {}", err.trim());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(parse_pdfinfo_output(&text))
}

pub fn parse_pdfinfo_output(text: &str) -> PdfInfo {
    let mut pages = 1u32;
    let mut title = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Pages:") {
            if let Ok(n) = rest.trim().parse::<u32>() {
                pages = n.max(1);
            }
        } else if let Some(rest) = line.strip_prefix("Title:") {
            let t = rest.trim();
            if !t.is_empty() {
                title = Some(t.to_string());
            }
        }
    }
    PdfInfo { pages, title }
}

pub fn render_pdf_page_png(
    pdf_path: &Path,
    page: u32,
    dpi: u32,
    out_dir: &Path,
) -> Result<PathBuf> {
    fs::create_dir_all(out_dir)?;
    // Key cached PNG by canonical path + mtime so concurrent/sequential PDFs never collide
    let mut key_hash: u64 = 0xcbf29ce484222325;
    let canon = fs::canonicalize(pdf_path).unwrap_or_else(|_| pdf_path.to_path_buf());
    for &b in canon.to_string_lossy().as_bytes() {
        key_hash ^= b as u64;
        key_hash = key_hash.wrapping_mul(0x100000001b3);
    }
    if let Ok(meta) = fs::metadata(pdf_path) {
        if let Ok(mtime) = meta.modified() {
            if let Ok(d) = mtime.duration_since(std::time::UNIX_EPOCH) {
                for &b in &d.as_nanos().to_le_bytes() {
                    key_hash ^= b as u64;
                    key_hash = key_hash.wrapping_mul(0x100000001b3);
                }
            }
        }
    }
    let prefix = out_dir.join(format!("{key_hash:016x}_p{page}_d{dpi}"));
    let png_path = prefix.with_extension("png");
    if png_path.exists() {
        return Ok(png_path);
    }
    // Keep cache directory bounded by removing oldest excess files
    if let Ok(entries) = fs::read_dir(out_dir) {
        let mut cached: Vec<_> = entries
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                let mt = e.metadata().ok()?.modified().ok()?;
                Some((mt, p))
            })
            .collect();
        if cached.len() > 24 {
            cached.sort_by_key(|(mt, _)| *mt);
            for (_, old) in cached.iter().take(cached.len() - 24) {
                let _ = fs::remove_file(old);
            }
        }
    }
    let page_str = page.to_string();
    let dpi_str = dpi.to_string();
    let out = Command::new("pdftoppm")
        .args([
            "-png",
            "-r",
            &dpi_str,
            "-f",
            &page_str,
            "-l",
            &page_str,
            "-singlefile",
        ])
        .arg(pdf_path)
        .arg(&prefix)
        .output()
        .with_context(|| {
            format!(
                "failed to run pdftoppm ({})",
                crate::platform::desktop::poppler_install_hint()
            )
        })?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        anyhow::bail!("pdftoppm failed: {}", err.trim());
    }
    if !png_path.exists() {
        anyhow::bail!("pdftoppm did not produce {}", png_path.display());
    }
    Ok(png_path)
}

pub fn extract_pdf_text(pdf_path: &Path, page: Option<u32>) -> Result<String> {
    extract_pdf_text_inner(pdf_path, page.map(|p| (p, p)))
}

/// Extracts plain text from an inclusive 1-based page range `[first_page..=last_page]` of a PDF.
pub fn extract_pdf_text_range(
    pdf_path: &Path,
    first_page: u32,
    last_page: u32,
) -> Result<String> {
    extract_pdf_text_inner(pdf_path, Some((first_page.max(1), last_page.max(first_page.max(1)))))
}

fn extract_pdf_text_inner(pdf_path: &Path, range: Option<(u32, u32)>) -> Result<String> {
    let mut cmd = Command::new("pdftotext");
    if let Some((first, last)) = range {
        let fs = first.to_string();
        let ls = last.to_string();
        cmd.args(["-f", &fs, "-l", &ls]);
    }
    cmd.arg("-layout").arg(pdf_path).arg("-");
    let out = cmd
        .output()
        .with_context(|| {
            format!(
                "failed to run pdftotext ({})",
                crate::platform::desktop::poppler_install_hint()
            )
        })?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        anyhow::bail!("pdftotext failed: {}", err.trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Wraps raw SVG markup inside a clean centered HTML document for crisp WebKit rendering.
pub fn wrap_svg_as_html(svg: &str) -> String {
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\">\
         <style>html,body{{margin:0;padding:24px;background:#1d1c1a;display:flex;\
         align-items:center;justify-content:center;min-height:100vh;box-sizing:border-box;}}\
         svg{{max-width:100%;height:auto;}}</style></head>\
         <body>{svg}</body></html>"
    )
}

/// Lightweight HTML-to-text/Markdown helper for terminal preview fallback.
pub fn html_to_readable_markdown(html: &str) -> String {
    let mut cleaned = String::with_capacity(html.len());
    let lower = html.to_ascii_lowercase();
    let mut pos = 0usize;

    while pos < html.len() {
        let rest = &html[pos..];
        let rest_lower = &lower[pos..];
        if let Some(rel_lt) = rest.find('<') {
            cleaned.push_str(&rest[..rel_lt]);
            pos += rel_lt;
            let after_lt_lower = &rest_lower[rel_lt..];
            // Skip HTML comments cleanly even if they contain '<' or '>'
            if after_lt_lower.starts_with("<!--") {
                if let Some(end_c) = rest[rel_lt..].find("-->") {
                    pos += end_c + 3;
                    continue;
                }
                break;
            }
            // Jump directly to closing </script> or </style> so JS comparisons ('<') cannot corrupt parsing
            if after_lt_lower.starts_with("<script") {
                if let Some(end_s) = after_lt_lower.find("</script>") {
                    pos += end_s + "</script>".len();
                    continue;
                }
                break;
            }
            if after_lt_lower.starts_with("<style") {
                if let Some(end_s) = after_lt_lower.find("</style>") {
                    pos += end_s + "</style>".len();
                    continue;
                }
                break;
            }
            if after_lt_lower.starts_with("<noscript") {
                if let Some(end_s) = after_lt_lower.find("</noscript>") {
                    pos += end_s + "</noscript>".len();
                    continue;
                }
                break;
            }
            if after_lt_lower.starts_with("<svg") {
                if let Some(end_s) = after_lt_lower.find("</svg>") {
                    pos += end_s + "</svg>".len();
                    continue;
                }
                break;
            }
            if let Some(rel_gt) = rest[rel_lt..].find('>') {
                let raw_tag = &after_lt_lower[1..rel_gt];
                let name = raw_tag.split_whitespace().next().unwrap_or("");
                match name {
                    "h1" => cleaned.push_str("\n# "),
                    "h2" => cleaned.push_str("\n## "),
                    "h3" | "h4" => cleaned.push_str("\n### "),
                    "/h1" | "/h2" | "/h3" | "/h4" | "/p" | "/div" | "br" | "br/" => {
                        cleaned.push('\n');
                    }
                    "li" => cleaned.push_str("\n- "),
                    "pre" => cleaned.push_str("\n```\n"),
                    "/pre" => cleaned.push_str("\n```\n"),
                    "code" => cleaned.push('`'),
                    "/code" => cleaned.push('`'),
                    _ => {}
                }
                pos += rel_gt + 1;
            } else {
                break;
            }
        } else {
            cleaned.push_str(rest);
            break;
        }
    }

    cleaned
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_all_supported_preview_extensions() {
        assert_eq!(detect_preview_kind(Path::new("index.html")), PreviewKind::Html);
        assert_eq!(detect_preview_kind(Path::new("diagram.SVG")), PreviewKind::Svg);
        assert_eq!(detect_preview_kind(Path::new("README.md")), PreviewKind::Markdown);
        assert_eq!(detect_preview_kind(Path::new("paper.pdf")), PreviewKind::Pdf);
        assert_eq!(detect_preview_kind(Path::new("shot.png")), PreviewKind::Image);
        assert_eq!(detect_preview_kind(Path::new("main.rs")), PreviewKind::CodeOrText);
    }

    #[test]
    fn parses_pdfinfo_metadata() {
        let sample = "Title: Arch Linux Guide\nAuthor: Noor\nPages: 14\nPage size: 612 x 792 pts\n";
        let info = parse_pdfinfo_output(sample);
        assert_eq!(info.pages, 14);
        assert_eq!(info.title.as_deref(), Some("Arch Linux Guide"));
    }

    #[test]
    fn strips_scripts_and_converts_html_headings_for_terminal() {
        let html = "<html><head><style>body{color:red}</style></head><body><h1>Title</h1><p>Hello &amp; <code>world</code></p><ul><li>One</li></ul></body></html>";
        let md = html_to_readable_markdown(html);
        assert!(md.contains("# Title"));
        assert!(md.contains("Hello & `world`"));
        assert!(md.contains("- One"));
        assert!(!md.contains("color:red"));
    }
}

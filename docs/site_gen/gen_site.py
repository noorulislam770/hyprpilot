#!/usr/bin/env python3
"""Build the offline-capable HyprPilot documentation portal."""

from __future__ import annotations

import argparse
import html
import json
import re
import shutil
import tempfile
from dataclasses import dataclass
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit


ROOT = Path(__file__).resolve().parents[2]
MANUAL = ROOT / "docs" / "manual"
ASSETS = ROOT / "docs" / "assets"
SITE_ASSETS = Path(__file__).resolve().parent / "assets"
SOURCE_ROOTS = (ROOT / "src", ROOT / "tests", ROOT / "server" / "src")
EXTRA_SOURCES = (ROOT / "build.rs",)
DOC_ORDER = (
    "00_overview",
    "01_architecture",
    "02_daemon_and_ipc",
    "03_gui_engine",
    "04_tui_engine",
    "05_ai_and_preview",
    "06_storage_and_hyprland",
    "07_operations_and_contributing",
    "09_cloud_and_design_docs",
    "10_release_history_extended",
    "08_code_index",
)
KEYWORDS = {
    "async", "await", "break", "const", "continue", "crate", "else", "enum",
    "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
    "trait", "type", "use", "where", "while", "true", "false",
}
TOKEN_RE = re.compile(
    r'(?P<comment>//.*$)|(?P<string>r#*".*?"#*|b?"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\')'
    r'|(?P<attribute>#!?\[[^\]]*\])|(?P<keyword>\b[A-Za-z_]\w*\b)'
    r'|(?P<number>\b\d[\d_]*(?:\.\d[\d_]*)?\b)',
)
SYMBOL_RE = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?"
    r"(?:fn|struct|enum|trait|type|const|static)\s+([A-Za-z_]\w*)",
)
INLINE_RE = re.compile(
    r"`([^`]+)`|\*\*([^*]+)\*\*|\*([^*]+)\*|!\[([^\]]*)\]\(([^)]+)\)"
    r"|\[([^\]]+)\]\(([^)]+)\)",
)
ANCHOR_LINE_RE = re.compile(r'^<a\s+id="([A-Za-z0-9_-]+)"></a>\s*$')


@dataclass(frozen=True)
class Document:
    source: Path
    page: str
    title: str
    text: str
    section: str


def esc(value: str) -> str:
    return html.escape(value, quote=True)


def slugify(value: str) -> str:
    value = value.strip().lower()
    value = re.sub(r"[^\w -]", "", value)
    return re.sub(r"[\s_-]+", "-", value).strip("-")


def page_depth(page: str) -> str:
    return "../" * page.count("/")


def read_document(source: Path, page: str, section: str) -> Document:
    text = source.read_text(encoding="utf-8")
    title_match = re.search(r"^#\s+(.+?)\s*$", text, re.MULTILINE)
    title = title_match.group(1).strip() if title_match else source.stem.replace("_", " ")
    return Document(source, page, title, text, section)


def manual_documents() -> list[Document]:
    readme = read_document(ROOT / "README.md", "guides/getting_started.html", "Getting started")
    docs: list[Document] = [
        Document(readme.source, readme.page, "Getting started & user guide", readme.text, readme.section)
    ]
    for stem in DOC_ORDER:
        source = MANUAL / f"{stem}.md"
        if not source.is_file():
            raise FileNotFoundError(f"Manual chapter is missing: {source}")
        section = "Code reference" if stem == "08_code_index" else "Manual"
        docs.append(read_document(source, f"guides/{stem[3:]}.html", section))
    for source in sorted((MANUAL / "code_ref").glob("*.md")):
        docs.append(read_document(source, f"code/{source.stem}.html", "Code reference"))
    return docs


def source_files() -> list[Path]:
    files: set[Path] = set()
    for source_root in SOURCE_ROOTS:
        if source_root.exists():
            files.update(source_root.rglob("*.rs"))
    files.update(path for path in EXTRA_SOURCES if path.is_file())
    return sorted(files, key=lambda path: path.relative_to(ROOT).as_posix())


def project_version() -> str:
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version\s*=\s*"([^"]+)"', cargo, re.MULTILINE)
    if not match:
        raise ValueError("Could not read the HyprPilot version from Cargo.toml")
    return match.group(1)


def relative_to_site(target: str, page: str) -> str:
    depth = page_depth(page)
    return f"{depth}{target}" if depth else target


def map_source_html(path: Path) -> str | None:
    try:
        raw = path.relative_to(ROOT).as_posix()
    except ValueError:
        return None
    if not raw.endswith(".rs.html"):
        return None
    raw = raw[:-5]
    parts = Path(raw).parts
    if "hyprpilot_tui" in parts:
        raw = "src/bin/hyprpilot-tui.rs"
    elif "hyprpilot_toggle" in parts:
        raw = "src/bin/hyprpilot-toggle.rs"
    elif "hyprpilotd" in parts:
        raw = "src/bin/hyprpilotd.rs"
    elif "hyprpilot_bin" in parts:
        raw = "src/main.rs"
    elif "hyprpilot_tests" in parts:
        raw = "tests/behavior_integration.rs"
    elif "hyprpilot_build" in parts:
        raw = "build.rs"
    elif "hyprpilot" in parts:
        raw = "src/" + raw.split("src/hyprpilot/", 1)[1]
    return raw if (ROOT / raw).is_file() else None


def map_source_ref(ref: str) -> str | None:
    parts = Path(unquote(urlsplit(ref).path)).parts
    try:
        src_index = parts.index("src")
    except ValueError:
        return None
    return map_source_html(ROOT.joinpath(*parts[src_index:]))


def map_relative_link(doc: Document, page: str, href: str, symbols: dict[str, tuple[str, int]]) -> str | None:
    parts = urlsplit(href)
    ref = unquote(parts.path)
    fragment = f"#{parts.fragment}" if parts.fragment else ""
    if not ref:
        return fragment or "#"
    if ref.startswith(("http://", "https://", "mailto:", "tel:")):
        return href
    if parts.scheme or parts.netloc:
        return None
    if ref == "url":
        return None
    if ref.endswith(".rs.html"):
        mapped = map_source_ref(ref)
        if mapped:
            return relative_to_site(f"source/{mapped}.html", page) + fragment
    if doc.source.parent == MANUAL / "code_ref" and re.fullmatch(r"\.\./[\w-]+/index\.html", ref):
        name = Path(ref).parent.name
        return relative_to_site(f"code/{name}.html", page) + fragment
    if doc.source.parent == MANUAL and re.fullmatch(r"\.\./code_ref/[\w-]+/index\.html", ref):
        name = Path(ref).parent.name
        return relative_to_site(f"code/{name}.html", page) + fragment
    if ref.startswith("crate::"):
        item = ref.removeprefix("crate::")
        if item.startswith("manual::"):
            item = item.removeprefix("manual::")
            module, _, suffix = item.partition("::")
            if module == "code_ref" and suffix:
                target = f"code/{suffix.split('::', 1)[0]}.html"
            else:
                stem = next((name for name in DOC_ORDER if name[3:] == module), None)
                target = f"guides/{stem[3:]}.html" if stem else ""
            return relative_to_site(target, page) + fragment if target else None
        symbol = item.rsplit("::", 1)[-1]
        found = symbols.get(symbol)
        if found:
            src_page, line = found
            return relative_to_site(src_page, page) + f"#L{line}"
        return None

    try:
        resolved = (doc.source.parent / ref).resolve()
        rel = resolved.relative_to(ROOT).as_posix()
    except ValueError:
        return href if ref.startswith("/") else None

    if rel.startswith("src/") and rel.endswith(".rs.html"):
        mapped = map_source_html(resolved)
        return relative_to_site(mapped, page) + fragment if mapped else None
    if rel.startswith("docs/manual/code_ref/") and rel.endswith("/index.html"):
        name = Path(rel).parent.name
        return relative_to_site(f"code/{name}.html", page) + fragment
    if rel.startswith("docs/manual/") and rel.endswith(".html"):
        stem = Path(rel).stem
        if stem == "code_index":
            target = "guides/08_code_index.html"
        elif stem in {Path(doc.source).stem for doc in manual_documents()}:
            target = f"guides/{stem[3:]}.html" if stem[:3].isdigit() else f"code/{stem}.html"
        else:
            target = f"guides/{stem}.html"
        return relative_to_site(target, page) + fragment
    if rel.startswith("docs/assets/"):
        return relative_to_site("assets/" + Path(rel).name, page) + fragment
    if rel.startswith("docs/design/"):
        return relative_to_site("design/" + Path(rel).name, page) + fragment
    if rel.startswith("docs/") and (ROOT / rel).is_file():
        return relative_to_site("downloads/" + Path(rel).name, page) + fragment
    if rel == "CHANGELOG.md":
        return relative_to_site("downloads/CHANGELOG.md", page) + fragment
    if rel == ".ai/CONVENTIONS.md":
        return "https://github.com/noorulislam770/hyprpilot/blob/main/.ai/CONVENTIONS.md"
    if rel.endswith(".rs.html"):
        mapped = map_source_html(resolved)
        return relative_to_site(mapped, page) + fragment if mapped else None
    return href


def inline(text: str, doc: Document, page: str, symbols: dict[str, tuple[str, int]]) -> str:
    output: list[str] = []
    pos = 0
    for match in INLINE_RE.finditer(text):
        output.append(esc(text[pos:match.start()]))
        code, strong, emphasis, image_alt, image_ref, label, link_ref = match.groups()
        if code is not None:
            output.append(f"<code>{esc(code)}</code>")
        elif strong is not None:
            output.append(f"<strong>{esc(strong)}</strong>")
        elif emphasis is not None:
            output.append(f"<em>{esc(emphasis)}</em>")
        elif image_ref is not None:
            url = map_relative_link(doc, page, image_ref, symbols)
            if url is None:
                output.append(esc(match.group(0)))
            else:
                output.append(
                    f'<figure class="doc-figure"><img loading="lazy" src="{esc(url)}" '
                    f'alt="{esc(image_alt)}"><figcaption>{esc(image_alt)}</figcaption></figure>'
                )
        else:
            url = map_relative_link(doc, page, link_ref, symbols)
            if url is None:
                output.append(f"<code>{esc(label)}</code>")
            else:
                output.append(f'<a href="{esc(url)}">{esc(label)}</a>')
        pos = match.end()
    output.append(esc(text[pos:]))
    return "".join(output)


def table_cells(line: str) -> list[str]:
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def render_markdown(doc: Document, page: str, symbols: dict[str, tuple[str, int]]) -> tuple[str, list[tuple[str, str]]]:
    lines = doc.text.splitlines()
    rendered: list[str] = []
    headings: list[tuple[str, str]] = []
    paragraph: list[str] = []
    list_kind: str | None = None

    def flush_paragraph() -> None:
        if paragraph:
            rendered.append("<p>" + inline(" ".join(paragraph), doc, page, symbols) + "</p>")
            paragraph.clear()

    def close_list() -> None:
        nonlocal list_kind
        if list_kind:
            rendered.append(f"</{list_kind}>")
            list_kind = None

    idx = 0
    while idx < len(lines):
        line = lines[idx]
        if line.startswith("```"):
            flush_paragraph()
            close_list()
            language = line[3:].strip().split(",", 1)[0] or "text"
            code_lines: list[str] = []
            idx += 1
            while idx < len(lines) and not lines[idx].startswith("```"):
                code_lines.append(lines[idx])
                idx += 1
            rendered.append(
                f'<div class="code-block"><div class="code-toolbar"><span>{esc(language)}</span>'
                f'<button type="button" class="copy-code">Copy</button></div>'
                f'<pre><code class="language-{esc(language)}">{esc(chr(10).join(code_lines))}</code></pre></div>'
            )
        elif match := ANCHOR_LINE_RE.match(line.strip()):
            flush_paragraph()
            close_list()
            rendered.append(f'<span id="{esc(match.group(1))}" class="anchor-target"></span>')
        elif heading := re.match(r"^(#{1,6})\s+(.+?)\s*#*\s*$", line):
            flush_paragraph()
            close_list()
            level = len(heading.group(1))
            title = re.sub(r"\s+\([^)]+\)\s*$", "", heading.group(2)).strip()
            anchor = slugify(title)
            headings.append((anchor, title))
            rendered.append(
                f'<h{level} id="{esc(anchor)}"><a class="heading-anchor" href="#{esc(anchor)}" '
                f'aria-label="Link to {esc(title)}">#</a> {inline(heading.group(2), doc, page, symbols)}</h{level}>'
            )
        elif idx + 1 < len(lines) and "|" in line and re.match(r"^\s*\|?[\s:|-]+\|?\s*$", lines[idx + 1]):
            flush_paragraph()
            close_list()
            headers = table_cells(line)
            idx += 2
            rows: list[list[str]] = []
            while idx < len(lines) and "|" in lines[idx] and lines[idx].strip():
                rows.append(table_cells(lines[idx]))
                idx += 1
            idx -= 1
            rendered.append('<div class="table-wrap"><table><thead><tr>')
            rendered.extend(f"<th>{inline(cell, doc, page, symbols)}</th>" for cell in headers)
            rendered.append("</tr></thead><tbody>")
            for row in rows:
                rendered.append("<tr>")
                for cell in row:
                    rendered.append(f"<td>{inline(cell, doc, page, symbols)}</td>")
                rendered.append("</tr>")
            rendered.append("</tbody></table></div>")
        elif re.match(r"^\s*[-*+]\s+", line) or re.match(r"^\s*\d+\.\s+", line):
            flush_paragraph()
            kind = "ol" if re.match(r"^\s*\d+\.\s+", line) else "ul"
            if list_kind != kind:
                close_list()
                rendered.append(f"<{kind}>")
                list_kind = kind
            item = re.sub(r"^\s*(?:[-*+]|\d+\.)\s+", "", line)
            rendered.append(f"<li>{inline(item, doc, page, symbols)}</li>")
        elif line.startswith(">"):
            flush_paragraph()
            close_list()
            rendered.append(f'<blockquote><p>{inline(line[1:].strip(), doc, page, symbols)}</p></blockquote>')
        elif re.match(r"^\s*(?:---+|___+|\*\*\*+)\s*$", line):
            flush_paragraph()
            close_list()
            rendered.append("<hr>")
        elif not line.strip():
            flush_paragraph()
            close_list()
        else:
            paragraph.append(line.strip())
        idx += 1

    flush_paragraph()
    close_list()
    return "\n".join(rendered), headings


def highlight_line(line: str) -> str:
    output: list[str] = []
    cursor = 0
    for match in TOKEN_RE.finditer(line):
        output.append(esc(line[cursor:match.start()]))
        kind = match.lastgroup
        value = match.group()
        if kind == "keyword" and value in KEYWORDS:
            output.append(f'<span class="tok-keyword">{esc(value)}</span>')
        elif kind == "keyword" and value[:1].isupper():
            output.append(f'<span class="tok-type">{esc(value)}</span>')
        elif kind:
            output.append(f'<span class="tok-{kind}">{esc(value)}</span>')
        else:
            output.append(esc(value))
        cursor = match.end()
    output.append(esc(line[cursor:]))
    return "".join(output)


def symbol_index(files: list[Path]) -> tuple[dict[str, tuple[str, int]], list[dict[str, str]]]:
    lookup: dict[str, tuple[str, int]] = {}
    entries: list[dict[str, str]] = []
    for file in files:
        page = "source/" + file.relative_to(ROOT).as_posix() + ".html"
        for line_no, line in enumerate(file.read_text(encoding="utf-8").splitlines(), 1):
            match = SYMBOL_RE.match(line)
            if not match:
                continue
            name = match.group(1)
            lookup.setdefault(name, (page, line_no))
            kind = re.search(r"\b(fn|struct|enum|trait|type|const|static)\b", line)
            entries.append({
                "name": name,
                "kind": kind.group(1) if kind else "item",
                "file": file.relative_to(ROOT).as_posix(),
                "line": str(line_no),
                "url": f"{page}#L{line_no}",
            })
    return lookup, entries


def navigation(docs: list[Document], page: str) -> str:
    depth = page_depth(page)
    groups = {
        "Start here": [doc for doc in docs if doc.source.name in ("README.md", "00_overview.md", "01_architecture.md")],
        "Desktop & runtime": [doc for doc in docs if doc.source.name in (
            "02_daemon_and_ipc.md", "03_gui_engine.md", "04_tui_engine.md",
            "05_ai_and_preview.md", "06_storage_and_hyprland.md",
        )],
        "Operate & contribute": [doc for doc in docs if doc.source.name in (
            "07_operations_and_contributing.md", "09_cloud_and_design_docs.md",
            "10_release_history_extended.md",
        )],
        "Code reference": [doc for doc in docs if doc.section == "Code reference"],
    }
    out: list[str] = []
    for group, items in groups.items():
        if not items:
            continue
        out.append(f'<div class="nav-group"><div class="nav-heading">{esc(group)}</div><ul>')
        for doc in items:
            active = " active" if doc.page == page else ""
            out.append(
                f'<li><a class="nav-link{active}" href="{depth}{esc(doc.page)}">{esc(doc.title)}</a></li>'
            )
        out.append("</ul></div>")
    out.extend([
        '<div class="nav-group"><div class="nav-heading">Explore</div><ul>',
        f'<li><a class="nav-link{" active" if page == "diagrams.html" else ""}" href="{depth}diagrams.html">Interactive diagrams</a></li>',
        f'<li><a class="nav-link{" active" if page == "all.html" else ""}" href="{depth}all.html">All symbols</a></li>',
        f'<li><a class="nav-link{" active" if page == "source/index.html" else ""}" href="{depth}source/index.html">Source files</a></li>',
        "</ul></div>",
    ])
    return "".join(out)


def page_shell(
    page: str,
    title: str,
    content: str,
    docs: list[Document],
    headings: list[tuple[str, str]] | None = None,
    category: str = "HyprPilot Docs",
) -> str:
    depth = page_depth(page)
    toc = ""
    if headings:
        toc = '<aside class="toc" aria-label="On this page"><div class="toc-title">On this page</div><ul>'
        toc += "".join(
            f'<li><a href="#{esc(anchor)}">{esc(label)}</a></li>' for anchor, label in headings
        )
        toc += "</ul></aside>"
    return f"""<!doctype html>
<html lang="en" data-theme="dark">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="color-scheme" content="dark light">
  <meta name="description" content="{esc(title)} — HyprPilot documentation">
  <title>{esc(title)} · HyprPilot Docs</title>
  <link rel="icon" href="{depth}assets/favicon.svg" type="image/svg+xml">
  <link rel="stylesheet" href="{depth}assets/style.css">
  <script>window.HP_DOCS_BASE={json.dumps(depth)};(function(){{try{{var t=localStorage.getItem('hyprpilot-docs-theme');if(t)document.documentElement.dataset.theme=t;}}catch(e){{}}}})();</script>
</head>
<body data-base="{esc(depth)}" data-page="{esc(page)}">
  <header class="topbar">
    <button class="nav-toggle icon-button" type="button" aria-label="Toggle navigation" aria-expanded="false">
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 6h18M3 12h18M3 18h18"/></svg>
    </button>
    <a class="brand" href="{depth}index.html"><span class="brand-mark">H</span><span>HyprPilot <small>DOCS</small></span></a>
    <div class="search-wrap">
      <svg class="search-icon" viewBox="0 0 24 24" aria-hidden="true"><circle cx="10.8" cy="10.8" r="6.8"/><path d="m16 16 5 5"/></svg>
      <input id="site-search" type="search" placeholder="Search guides, symbols, and source…" autocomplete="off" spellcheck="false" aria-label="Search documentation">
      <kbd class="search-shortcut">/</kbd><div id="search-results" role="listbox" hidden></div>
    </div>
    <div class="top-actions">
      <a class="top-link" href="{depth}../" aria-label="Back to HyprPilot home">Product site</a>
      <button class="theme-toggle icon-button" type="button" aria-label="Toggle light theme" title="Toggle light theme">
        <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.93 4.93l1.42 1.42m11.3 11.3 1.42 1.42M2 12h2m16 0h2M4.93 19.07l1.42-1.42m11.3-11.3 1.42-1.42"/></svg>
      </button>
    </div>
  </header>
  <div class="mobile-scrim"></div>
  <div class="layout">
    <nav class="sidebar" aria-label="Documentation navigation">{navigation(docs, page)}
      <div class="sidebar-footer"><span class="status-dot"></span> Open source · MIT</div>
    </nav>
    <main class="content">
      <div class="crumb"><span>{esc(category)}</span><span>/</span><strong>{esc(title)}</strong></div>
      <article class="doc-content">{content}</article>
      <footer class="page-footer"><a href="https://github.com/noorulislam770/hyprpilot">Edit on GitHub ↗</a><span>HyprPilot · MIT License</span></footer>
    </main>
    {toc}
  </div>
  <script src="{depth}assets/app.js" defer></script>
  {"<script src=\"" + depth + "assets/diagrams.js\" defer></script>" if page == "diagrams.html" else ""}
</body>
</html>
"""


def text_content(markdown: str) -> str:
    text = re.sub(r"```.*?```", " ", markdown, flags=re.DOTALL)
    text = re.sub(r"!\[([^\]]*)\]\([^)]+\)", r"\1", text)
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text)
    return re.sub(r"[#>*`|_\[\]()]", " ", text).replace("\n", " ")


def make_index_page(docs: list[Document]) -> tuple[str, list[tuple[str, str]]]:
    cards = []
    for doc in docs:
        if doc.source.name == "08_code_index.md":
            continue
        desc = text_content(doc.text).strip()
        desc = re.sub(r"\s+", " ", desc)[:180]
        cards.append(
            f'<a class="guide-card" href="{esc(doc.page)}"><span class="card-kicker">{esc(doc.section)}</span>'
            f'<strong>{esc(doc.title)}</strong><span>{esc(desc)}</span><span class="card-arrow">Read chapter →</span></a>'
        )
    content = f"""<section class="hero">
      <div class="hero-copy"><div class="eyebrow"><span class="eyebrow-dot"></span> Product & engineering handbook</div>
        <h1>Understand the system.<br><span>Build with confidence.</span></h1>
        <p>Architecture, setup, operations, interactive diagrams, and a searchable Rust code reference for HyprPilot.</p>
        <div class="hero-actions"><a class="button button-primary" href="guides/overview.html">Start with the overview <span>→</span></a>
        <a class="button button-quiet" href="diagrams.html">Explore diagrams</a></div>
        <div class="hero-meta"><span><i></i> Current release v{esc(project_version())}</span><span>Rust · GTK4 · Ratatui · Axum</span></div>
      </div>
      <div class="hero-art" aria-hidden="true"><div class="orbit orbit-one"></div><div class="orbit orbit-two"></div>
        <div class="flow-node node-client"><b>GUI / TUI</b><small>Desktop clients</small></div>
        <div class="flow-node node-daemon"><b>hyprpilotd</b><small>Shared runtime</small></div>
        <div class="flow-node node-provider"><b>AI provider</b><small>Streaming response</small></div>
        <div class="flow-link link-one"></div><div class="flow-link link-two"></div><div class="hero-glow"></div>
        <div class="art-caption"><span class="pulse-dot"></span> One daemon, many clients</div>
      </div>
    </section>
    <section class="section-block"><div class="section-heading"><div><div class="eyebrow">Explore the docs</div><h2>Everything in one place</h2></div>
      <a class="subtle-link" href="all.html">Browse all symbols →</a></div>
      <div class="guide-grid">{''.join(cards)}</div>
    </section>
    <section class="feature-strip"><div><span class="feature-icon">⌘</span><strong>Navigate the codebase</strong><p>Search Rust symbols and jump to exact source lines.</p></div>
      <div><span class="feature-icon">◈</span><strong>See the architecture</strong><p>Follow daemon, storage, streaming, and security flows.</p></div>
      <div><span class="feature-icon">↗</span><strong>Contribute confidently</strong><p>Build, test, document, and release with project runbooks.</p></div>
    </section>"""
    return content, []


def render_source_page(file: Path, page: str, docs: list[Document]) -> str:
    rel = file.relative_to(ROOT).as_posix()
    lines = file.read_text(encoding="utf-8").splitlines()
    rows = []
    for number, line in enumerate(lines, 1):
        rows.append(
            f'<span class="line" id="L{number}"><a id="{number}" class="line-number" href="#L{number}" '
            f'aria-label="Line {number}">{number}</a><code>{highlight_line(line)}</code></span>'
        )
    content = (
        f'<div class="source-head"><div><span class="kind-pill">Rust source</span><h1>{esc(rel)}</h1>'
        f'<p>{len(lines):,} lines · Click a line number to link directly to it.</p></div>'
        f'<button type="button" class="copy-code" data-copy-source>Copy source</button></div>'
        f'<div class="source-code"><pre><code>{"".join(rows)}</code></pre></div>'
    )
    title = f"{rel} source"
    return page_shell(page, title, content, docs, category="Source")


def render_symbols_page(entries: list[dict[str, str]], docs: list[Document]) -> str:
    rows = []
    for entry in entries:
        kind = entry["kind"].strip().replace("pub", "") or "item"
        url = relative_to_site(entry["url"], "all.html")
        rows.append(
            f'<tr><td><span class="symbol-kind">{esc(kind)}</span></td><td><a href="{esc(url)}">'
            f'<code>{esc(entry["name"])}</code></a></td><td><code>{esc(entry["file"])}:{esc(entry["line"])}</code></td></tr>'
        )
    content = (
        '<div class="page-intro"><div class="eyebrow">Code reference</div><h1>All symbols</h1>'
        '<p>Functions, types, traits, constants, and statics found in the Rust source tree.</p></div>'
        '<div class="table-wrap symbol-table"><table><thead><tr><th>Kind</th><th>Symbol</th><th>Source</th></tr></thead>'
        f'<tbody>{"".join(rows)}</tbody></table></div>'
    )
    return page_shell("all.html", "All symbols", content, docs, category="Code reference")


def render_source_index(files: list[Path], docs: list[Document]) -> str:
    groups: dict[str, list[Path]] = {}
    for file in files:
        rel = file.relative_to(ROOT).as_posix()
        group = rel.split("/", 1)[0]
        groups.setdefault(group, []).append(file)
    sections = []
    for group, grouped in groups.items():
        sections.append(f'<section class="source-group"><h2>{esc(group)}</h2><ul>')
        for file in grouped:
            rel = file.relative_to(ROOT).as_posix()
            target = f"source/{rel}.html"
            sections.append(
                f'<li><a href="{esc(relative_to_site(target, "source/index.html"))}"><code>{esc(rel)}</code></a>'
                f'<span>{len(file.read_text(encoding="utf-8").splitlines()):,} lines</span></li>'
            )
        sections.append("</ul></section>")
    content = (
        '<div class="page-intro"><div class="eyebrow">Code reference</div><h1>Source files</h1>'
        '<p>Browse Rust source with syntax highlighting, stable line anchors, and direct links from the code reference.</p></div>'
        f'<div class="source-groups">{"".join(sections)}</div>'
    )
    return page_shell("source/index.html", "Source files", content, docs, category="Code reference")


def render_diagrams(docs: list[Document]) -> str:
    content = """<div class="page-intro"><div class="eyebrow">Interactive visualizations</div><h1>How HyprPilot works</h1>
      <p>Step through the main request and agent-approval flows. Use the controls, the step list, or the arrow keys while the diagram is focused.</p></div>
      <section class="diagram-card">
        <div class="diagram-toolbar">
          <label for="diagram-scenario">Scenario</label><select id="diagram-scenario" aria-label="Diagram scenario">
            <option value="conversation">Conversation lifecycle</option><option value="agent">Agent approval gate</option>
          </select>
          <span class="toolbar-divider"></span>
          <button type="button" data-action="prev" aria-label="Previous step">← Back</button>
          <button type="button" data-action="play" aria-label="Play or pause">▶ Play</button>
          <button type="button" data-action="next" aria-label="Next step">Next →</button>
          <button type="button" data-action="restart" aria-label="Restart scenario">↺</button>
          <span class="toolbar-divider"></span><label for="diagram-speed">Speed</label>
          <select id="diagram-speed" aria-label="Animation speed"><option value="0.7">0.7×</option><option value="1" selected>1×</option><option value="1.5">1.5×</option></select>
        </div>
        <div class="diagram-progress"><span></span></div>
        <div class="diagram-stage" id="diagram-stage" tabindex="0" role="group" aria-label="Interactive system diagram">
          <svg id="system-flow" viewBox="0 0 920 240" role="img" aria-label="HyprPilot system flow"></svg>
        </div>
        <div class="diagram-caption" aria-live="polite"><div class="step-count"></div><div><strong class="step-title"></strong><p class="step-text"></p></div></div>
        <ol class="diagram-steps" id="diagram-steps" hidden></ol>
        <div class="diagram-footer"><span>Tip: focus the diagram, then press <kbd>←</kbd> / <kbd>→</kbd> or <kbd>Space</kbd>.</span><button type="button" data-action="steps">Show steps</button></div>
      </section>
      <div class="section-heading diagram-gallery-heading"><div><div class="eyebrow">Architecture atlas</div><h2>Project diagrams</h2></div><span class="muted">Select a diagram to enlarge</span></div>
      <div class="diagram-gallery">
        <a href="assets/system-landscape.svg" class="diagram-thumb"><img loading="lazy" src="assets/system-landscape.svg" alt="HyprPilot system context"><span>System context</span></a>
        <a href="assets/hld-component-map.svg" class="diagram-thumb"><img loading="lazy" src="assets/hld-component-map.svg" alt="High-level component map"><span>Component map</span></a>
        <a href="assets/daemon-sequence.svg" class="diagram-thumb"><img loading="lazy" src="assets/daemon-sequence.svg" alt="Daemon and client sequence"><span>Daemon sequence</span></a>
        <a href="assets/lld-daemon-ipc-flow.svg" class="diagram-thumb"><img loading="lazy" src="assets/lld-daemon-ipc-flow.svg" alt="Low-level daemon IPC flow"><span>IPC & streaming</span></a>
        <a href="assets/ai-pipeline.svg" class="diagram-thumb"><img loading="lazy" src="assets/ai-pipeline.svg" alt="AI provider streaming pipeline"><span>AI pipeline</span></a>
        <a href="assets/storage-erd.svg" class="diagram-thumb"><img loading="lazy" src="assets/storage-erd.svg" alt="Storage entity relationship diagram"><span>Storage model</span></a>
        <a href="assets/security-trust-boundaries.svg" class="diagram-thumb"><img loading="lazy" src="assets/security-trust-boundaries.svg" alt="Security trust boundaries"><span>Trust boundaries</span></a>
        <a href="assets/cloud-telemetry-sync.svg" class="diagram-thumb"><img loading="lazy" src="assets/cloud-telemetry-sync.svg" alt="Cloud telemetry and sync architecture"><span>Cloud & sync</span></a>
        <a href="assets/c4-system-context.svg" class="diagram-thumb"><img loading="lazy" src="assets/c4-system-context.svg" alt="C4 system context diagram"><span>C4 context</span></a>
        <a href="assets/release-evolution-timeline.svg" class="diagram-thumb"><img loading="lazy" src="assets/release-evolution-timeline.svg" alt="HyprPilot release evolution timeline"><span>Release timeline</span></a>
        <a href="assets/release-metrics-chart.svg" class="diagram-thumb"><img loading="lazy" src="assets/release-metrics-chart.svg" alt="Release metrics chart"><span>Release metrics</span></a>
      </div>
      <dialog class="diagram-modal" aria-label="Expanded architecture diagram"><button type="button" class="modal-close" aria-label="Close diagram">×</button><img alt=""></dialog>
      <p class="diagram-source-note">These diagrams are sourced from the project’s shared SVG assets in <code>docs/assets/</code>; the Word design suite and this portal use the same files.</p>"""
    return page_shell("diagrams.html", "Interactive diagrams", content, docs, category="Visualizations")


class LinkParser(HTMLParser):
    def __init__(self) -> None:
        super().__init__()
        self.refs: list[str] = []
        self.ids: set[str] = set()

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        for key, value in attrs:
            if key in ("href", "src") and value:
                self.refs.append(value)
            elif key == "id" and value:
                self.ids.add(value)


def validate_site(output: Path) -> list[str]:
    errors: list[str] = []
    ids_by_file: dict[Path, set[str]] = {}
    for html_file in output.rglob("*.html"):
        parser = LinkParser()
        parser.feed(html_file.read_text(encoding="utf-8"))
        for ref in parser.refs:
            parts = urlsplit(ref)
            if not parts.path or parts.scheme or parts.netloc:
                continue
            target = (html_file.parent / unquote(parts.path)).resolve()
            if not target.is_file() and not target.is_dir():
                errors.append(f"{html_file.relative_to(output)} -> {ref}")
            elif parts.fragment and target.suffix == ".html" and target.is_file():
                target = target.resolve()
                if target not in ids_by_file:
                    target_parser = LinkParser()
                    target_parser.feed(target.read_text(encoding="utf-8"))
                    ids_by_file[target] = target_parser.ids
                if unquote(parts.fragment) not in ids_by_file[target]:
                    errors.append(f"{html_file.relative_to(output)} -> missing anchor {ref}")
    return errors


def build(output: Path) -> None:
    docs = manual_documents()
    files = source_files()
    symbols, entries = symbol_index(files)
    output.mkdir(parents=True, exist_ok=True)
    search: list[dict[str, str]] = []

    for doc in docs:
        body, headings = render_markdown(doc, doc.page, symbols)
        page_html = page_shell(doc.page, doc.title, body, docs, headings, category=doc.section)
        out_file = output / doc.page
        out_file.parent.mkdir(parents=True, exist_ok=True)
        out_file.write_text(page_html, encoding="utf-8")
        search.append({
            "title": doc.title,
            "url": doc.page,
            "type": doc.section,
            "text": text_content(doc.text)[:24000],
        })

    index_content, index_headings = make_index_page(docs)
    (output / "index.html").write_text(
        page_shell("index.html", "Documentation", index_content, docs, index_headings),
        encoding="utf-8",
    )
    (output / "diagrams.html").write_text(render_diagrams(docs), encoding="utf-8")
    (output / "all.html").write_text(render_symbols_page(entries, docs), encoding="utf-8")
    (output / "source" / "index.html").parent.mkdir(parents=True, exist_ok=True)
    (output / "source" / "index.html").write_text(render_source_index(files, docs), encoding="utf-8")

    for file in files:
        page = "source/" + file.relative_to(ROOT).as_posix() + ".html"
        out_file = output / page
        out_file.parent.mkdir(parents=True, exist_ok=True)
        out_file.write_text(render_source_page(file, page, docs), encoding="utf-8")
        rel = file.relative_to(ROOT).as_posix()
        search.append({
            "title": rel,
            "url": page,
            "type": "Source file",
            "text": file.read_text(encoding="utf-8")[:24000],
        })
    for entry in entries:
        search.append({
            "title": entry["name"],
            "url": entry["url"],
            "type": entry["kind"].strip() or "Rust symbol",
            "text": f'{entry["file"]}:{entry["line"]}',
        })

    for asset in ASSETS.iterdir():
        if asset.is_file():
            dest = output / "assets" / asset.name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(asset, dest)
    for asset in SITE_ASSETS.iterdir():
        if asset.is_file():
            dest = output / "assets" / asset.name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(asset, dest)
    design = ROOT / "docs" / "design"
    for source in design.glob("*.docx"):
        dest = output / "design" / source.name
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, dest)
    getting_started = ROOT / "docs" / "GETTING_STARTED.txt"
    if getting_started.is_file():
        dest = output / "downloads" / getting_started.name
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(getting_started, dest)
    changelog = output / "downloads" / "CHANGELOG.md"
    changelog.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / "CHANGELOG.md", changelog)

    (output / "search-index.json").write_text(
        json.dumps(search, ensure_ascii=False, separators=(",", ":")), encoding="utf-8"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "docs" / "site", help="site output directory")
    parser.add_argument("--check", action="store_true", help="build in a temporary directory and validate links")
    args = parser.parse_args()

    if args.check:
        with tempfile.TemporaryDirectory(prefix="hyprpilot-docs-") as temp_dir:
            output = Path(temp_dir)
            build(output)
            errors = validate_site(output)
            if errors:
                print("Broken generated site links:")
                print("\n".join(f"  {error}" for error in errors[:80]))
                return 1
            print(f"Documentation site check passed ({len(list(output.rglob('*.html')))} HTML pages).")
            return 0

    build(args.output.resolve())
    errors = validate_site(args.output.resolve())
    if errors:
        print("Broken generated site links:")
        print("\n".join(f"  {error}" for error in errors[:80]))
        return 1
    print(f"Documentation site generated at {args.output.resolve()}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

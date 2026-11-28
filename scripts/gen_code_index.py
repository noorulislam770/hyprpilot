#!/usr/bin/env python3
"""Generate complete codebase reference & bidirectional call-graph docs for HyprPilot.

Parses every .rs file in src/, tests/, and build.rs to produce:
  - docs/manual/08_code_index.md (master file inventory, stats, and module call matrix)
  - docs/manual/code_ref/*.md (every struct/enum/const/type/impl method/function with
    line numbers, clickable Rustdoc source links, doc help, outgoing Calls, and incoming Called-By)
"""

from __future__ import annotations

import os
import re
from collections import defaultdict
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT_INDEX = ROOT / "docs" / "manual" / "08_code_index.md"
OUT_REF_DIR = ROOT / "docs" / "manual" / "code_ref"

GROUPS = [
    (
        "daemon",
        "Shared Daemon & IPC Hub",
        "docs/manual/code_ref/daemon.md",
        ["src/daemon.rs", "src/bin/hyprpilotd.rs", "build.rs"],
    ),
    (
        "gui",
        "GTK4 / Libadwaita GUI & Web Portals",
        "docs/manual/code_ref/gui.md",
        [
            "src/main.rs",
            "src/ui/mod.rs",
            "src/ui/window.rs",
            "src/ui/native_chat.rs",
            "src/ui/markdown_gtk.rs",
            "src/ui/preview.rs",
            "src/ui/web_portal.rs",
            "src/ui/settings.rs",
        ],
    ),
    (
        "tui",
        "Ratatui TUI & CLI Tools",
        "docs/manual/code_ref/tui.md",
        ["src/bin/hyprpilot-tui.rs"],
    ),
    (
        "ai_and_preview",
        "AI Streaming, Telemetry, Markdown & Preview Engines",
        "docs/manual/code_ref/ai_and_preview.md",
        [
            "src/ai/mod.rs",
            "src/ai/openai_compat.rs",
            "src/ai/anthropic.rs",
            "src/ai/gemini.rs",
            "src/ai/models.rs",
            "src/preview.rs",
            "src/markdown.rs",
        ],
    ),
    (
        "storage_and_hyprland",
        "Storage, Config, Hyprland Integration & Tests",
        "docs/manual/code_ref/storage_and_hyprland.md",
        [
            "src/lib.rs",
            "src/storage/mod.rs",
            "src/storage/config.rs",
            "src/storage/db.rs",
            "src/hyprland/mod.rs",
            "src/bin/hyprpilot-toggle.rs",
            "tests/behavior_integration.rs",
        ],
    ),
]

NOISE_IDENTIFIERS = {
    "if", "else", "for", "while", "loop", "match", "return", "let", "mut", "const", "fn",
    "struct", "enum", "impl", "trait", "type", "pub", "use", "mod", "crate", "super", "self",
    "Self", "where", "async", "await", "move", "ref", "in", "as", "true", "false",
    "Some", "None", "Ok", "Err", "Vec", "String", "Box", "Rc", "Arc", "RefCell", "Mutex",
    "Option", "Result", "HashMap", "BTreeMap", "Path", "PathBuf", "Line", "Span", "Style",
    "Color", "Modifier", "Rect", "Block", "Paragraph", "List", "ListItem", "ListState",
    "Constraint", "Layout", "Direction", "Borders", "BorderType", "Clear", "Wrap",
    "format", "println", "eprintln", "write", "writeln", "vec", "json", "anyhow", "bail",
    "clone", "to_string", "into", "from", "as_str", "as_ref", "as_deref", "as_bytes",
    "unwrap", "unwrap_or", "unwrap_or_default", "unwrap_or_else", "expect", "ok", "err",
    "is_some", "is_none", "is_ok", "is_err", "is_empty", "len", "iter", "into_iter",
    "map", "filter", "filter_map", "find", "position", "any", "all", "collect", "push",
    "push_str", "pop", "clear", "retain", "extend", "insert", "remove", "get", "get_mut",
    "contains", "starts_with", "ends_with", "strip_prefix", "strip_suffix", "trim",
    "trim_start", "trim_end", "split", "split_whitespace", "lines", "chars", "bytes",
    "join", "replace", "to_ascii_lowercase", "to_lowercase", "to_uppercase",
    "eq_ignore_ascii_case", "borrow", "borrow_mut", "lock", "send", "recv", "try_recv",
    "blocking_recv", "spawn", "spawn_local", "sleep", "now", "elapsed", "as_millis",
    "as_secs", "saturating_sub", "saturating_add", "clamp", "min", "max", "abs",
    "append", "set_visible", "set_text", "set_sensitive", "set_active", "is_active",
    "add_css_class", "set_tooltip_text", "set_margin_top", "set_margin_bottom",
    "set_margin_start", "set_margin_end", "set_hexpand", "set_vexpand", "set_halign",
    "set_valign", "set_xalign", "set_wrap", "set_selectable", "set_child",
    "connect_clicked", "connect_toggled", "connect_selected_notify", "connect_key_pressed",
    "add_controller", "first_child", "last_child", "parent", "grab_focus",
    "render_widget", "render_stateful_widget", "styled", "raw",
    "from_str", "to_string_pretty", "to_vec", "from_slice", "to_value",
    "open", "execute", "execute_batch", "prepare", "query_map", "query_row", "params",
    "context", "with_context", "default", "parse", "try_into", "take", "copied", "cloned",
}


@dataclass
class TypeDef:
    kind: str  # "struct" | "enum" | "trait" | "type" | "const"
    name: str
    vis: str
    file: str
    line: int
    end_line: int
    doc: str
    fields_or_variants: list[str] = field(default_factory=list)


@dataclass
class FnDef:
    name: str
    owner: str | None  # e.g. "DaemonCore", "NativeChatPane", "TuiClient", or None
    vis: str
    signature: str
    file: str
    line: int
    end_line: int
    doc: str
    is_test: bool
    group_id: str
    calls: list[str] = field(default_factory=list)
    called_by: list[str] = field(default_factory=list)
    _body_clean: str = ""

    @property
    def qual_name(self) -> str:
        return f"{self.owner}::{self.name}" if self.owner else self.name

    @property
    def anchor(self) -> str:
        raw = f"{self.file}-{self.qual_name}-{self.line}"
        return "fn-" + re.sub(r"[^a-zA-Z0-9_-]+", "-", raw).strip("-").lower()


def src_html_rel(file_path: str, depth_from_manual_sub: int = 4) -> str:
    prefix = "../" * depth_from_manual_sub
    if file_path == "src/bin/hyprpilot-tui.rs":
        return f"{prefix}src/hyprpilot_tui/hyprpilot-tui.rs.html"
    if file_path == "src/bin/hyprpilot-toggle.rs":
        return f"{prefix}src/hyprpilot_toggle/hyprpilot-toggle.rs.html"
    if file_path == "src/bin/hyprpilotd.rs":
        return f"{prefix}src/hyprpilotd/hyprpilotd.rs.html"
    if file_path == "src/main.rs":
        return f"{prefix}src/hyprpilot_bin/main.rs.html"
    if file_path == "tests/behavior_integration.rs":
        return f"{prefix}src/hyprpilot_tests/behavior_integration.rs.html"
    if file_path == "build.rs":
        return f"{prefix}src/hyprpilot_build/build.rs.html"
    rel = file_path.removeprefix("src/")
    return f"{prefix}src/hyprpilot/{rel}.html"


def strip_comments_and_strings(src: str) -> str:
    """Return source of identical line count/newline structure with comments & string contents blanked."""
    out: list[str] = []
    i = 0
    n = len(src)
    while i < n:
        ch = src[i]
        nxt = src[i + 1] if i + 1 < n else ""
        # Line comment
        if ch == "/" and nxt == "/":
            while i < n and src[i] != "\n":
                out.append(" ")
                i += 1
            continue
        # Block comment (nested)
        if ch == "/" and nxt == "*":
            depth = 1
            out.append("  ")
            i += 2
            while i < n and depth > 0:
                if src[i] == "/" and i + 1 < n and src[i + 1] == "*":
                    depth += 1
                    out.append("  ")
                    i += 2
                elif src[i] == "*" and i + 1 < n and src[i + 1] == "/":
                    depth -= 1
                    out.append("  ")
                    i += 2
                elif src[i] == "\n":
                    out.append("\n")
                    i += 1
                else:
                    out.append(" ")
                    i += 1
            continue
        # Raw string r#"..."# or br#"..."#
        if (ch == "r" or (ch == "b" and nxt == "r")) and i + 1 < n:
            j = i + (2 if ch == "b" else 1)
            hashes = 0
            while j < n and src[j] == "#":
                hashes += 1
                j += 1
            if j < n and src[j] == '"':
                out.append(" " * (j - i) + '"')
                i = j + 1
                end_seq = '"' + ("#" * hashes)
                while i < n:
                    if src.startswith(end_seq, i):
                        out.append('"' + (" " * hashes))
                        i += len(end_seq)
                        break
                    out.append("\n" if src[i] == "\n" else " ")
                    i += 1
                continue
        # Normal / byte string
        if ch == '"' or (ch == "b" and nxt == '"'):
            if ch == "b":
                out.append(' ')
                i += 1
            out.append('"')
            i += 1
            while i < n:
                if src[i] == "\\" and i + 1 < n:
                    out.append(" " if src[i] != "\n" else "\n")
                    out.append(" " if src[i + 1] != "\n" else "\n")
                    i += 2
                    continue
                if src[i] == '"':
                    out.append('"')
                    i += 1
                    break
                out.append("\n" if src[i] == "\n" else " ")
                i += 1
            continue
        # Char literal (avoid lifetimes like 'a or 'static)
        if ch == "'" and i + 1 < n:
            if src[i + 1] == "\\":
                # Escaped char literal like '\n' or '\''
                k = i + 2
                while k < n and src[k] not in ("'", "\n") and k - i < 8:
                    k += 1
                if k < n and src[k] == "'":
                    out.append(" " * (k - i + 1))
                    i = k + 1
                    continue
            elif i + 2 < n and src[i + 2] == "'" and src[i + 1] != "'":
                out.append("   ")
                i += 3
                continue
        out.append(ch)
        i += 1
    return "".join(out)


def find_matching_brace(clean_lines: list[str], start_line_idx: int) -> int:
    """Given a 0-based line containing '{', return the 0-based line where that block closes."""
    depth = 0
    started = False
    for idx in range(start_line_idx, len(clean_lines)):
        for ch in clean_lines[idx]:
            if ch == "{":
                depth += 1
                started = True
            elif ch == "}":
                depth -= 1
                if started and depth == 0:
                    return idx
    return len(clean_lines) - 1


def extract_doc_above(raw_lines: list[str], item_idx: int) -> str:
    docs: list[str] = []
    idx = item_idx - 1
    while idx >= 0:
        s = raw_lines[idx].strip()
        if s.startswith("///"):
            docs.append(s[3:].strip())
            idx -= 1
        elif s.startswith("#[") or s == "":
            if s == "" and docs:
                break
            idx -= 1
        else:
            break
    docs.reverse()
    return " ".join(d for d in docs if d)


def extract_fields_or_variants(raw_lines: list[str], clean_lines: list[str], start_idx: int, end_idx: int, kind: str) -> list[str]:
    items: list[str] = []
    if kind == "struct":
        for idx in range(start_idx + 1, end_idx):
            s = raw_lines[idx].strip()
            if not s or s.startswith("//") or s.startswith("#["):
                continue
            m = re.match(r"^(?:pub(?:\([^)]*\))?\s+)?([a-zA-Z_][a-zA-Z0-9_]*)\s*:\s*(.+?),?$", s)
            if m:
                items.append(f"`{m.group(1)}: {m.group(2).rstrip(',')}`")
    elif kind == "enum":
        depth = 0
        for idx in range(start_idx, end_idx + 1):
            cl = clean_lines[idx]
            rw = raw_lines[idx].strip()
            if idx > start_idx and depth == 1 and rw and not rw.startswith("//") and not rw.startswith("#[") and not rw.startswith("}"):
                m = re.match(r"^([A-Za-z_][A-Za-z0-9_]*)", rw)
                if m:
                    items.append(f"`{m.group(1)}`")
            depth += cl.count("{") - cl.count("}")
    return items[:24]


def collect_signature(raw_lines: list[str], clean_lines: list[str], start_idx: int) -> tuple[str, int]:
    """Collect fn signature up to opening '{' (or ';') and return (sig, brace_line_idx)."""
    parts: list[str] = []
    for idx in range(start_idx, min(len(raw_lines), start_idx + 20)):
        line = raw_lines[idx].strip()
        cline = clean_lines[idx]
        if "{" in cline:
            pos = cline.index("{")
            part = line[:pos].strip() if pos < len(line) else line.rstrip("{").strip()
            parts.append(part)
            sig = " ".join(p for p in parts if p).rstrip("{").strip()
            return re.sub(r"\s+", " ", sig), idx
        if ";" in cline and idx == start_idx:
            return line.rstrip(";").strip(), idx
        parts.append(line)
    return raw_lines[start_idx].strip(), start_idx


def sanitize_doc(text: str) -> str:
    """Strip bare intra-doc `[`sym`]` brackets so copied docstrings work in manual::code_ref."""
    return re.sub(r"\[(`[^`]+`)\](?!\()", r"\1", text)


def parse_file(file_path: str, group_id: str) -> tuple[list[TypeDef], list[FnDef], str]:
    raw_text = (ROOT / file_path).read_text(encoding="utf-8")
    clean_text = strip_comments_and_strings(raw_text)
    raw_lines = raw_text.splitlines()
    clean_lines = clean_text.splitlines()

    # Extract module doc //!
    mod_docs: list[str] = []
    for ln in raw_lines[:20]:
        s = ln.strip()
        if s.startswith("//!"):
            mod_docs.append(s[3:].strip())
        elif s == "":
            if mod_docs:
                mod_docs.append("")
        else:
            break
    mod_doc = sanitize_doc(" ".join(d for d in mod_docs if d).strip())

    types: list[TypeDef] = []
    fns: list[FnDef] = []

    i = 0
    n = len(clean_lines)
    in_cfg_test = False
    cfg_test_end = -1
    current_impl_owner: str | None = None
    current_impl_end = -1

    while i < n:
        if in_cfg_test and i > cfg_test_end:
            in_cfg_test = False
        if current_impl_owner is not None and i > current_impl_end:
            current_impl_owner = None

        cline = clean_lines[i].strip()
        rline = raw_lines[i].strip()

        if rline == "#[cfg(test)]":
            # Look ahead for mod tests {
            for k in range(i + 1, min(n, i + 4)):
                if re.match(r"^(?:pub\s+)?mod\s+[a-zA-Z0-9_]+\s*\{", clean_lines[k].strip()):
                    in_cfg_test = True
                    cfg_test_end = find_matching_brace(clean_lines, k)
                    break
            i += 1
            continue

        # Top-level / module-level struct, enum, trait, const, type
        indent = len(clean_lines[i]) - len(clean_lines[i].lstrip())
        if indent <= 4 and current_impl_owner is None:
            m_ty = re.match(
                r"^(pub(?:\([^)]*\))?\s+)?(struct|enum|trait)\s+([A-Za-z_][A-Za-z0-9_]*)",
                cline,
            )
            if m_ty:
                vis = (m_ty.group(1) or "private").strip()
                kind = m_ty.group(2)
                name = m_ty.group(3)
                end_i = find_matching_brace(clean_lines, i) if "{" in cline or (i + 1 < n and "{" in clean_lines[i + 1]) else i
                # Tuple or unit struct ending with ';'
                if ";" in cline and "{" not in cline:
                    end_i = i
                doc = sanitize_doc(extract_doc_above(raw_lines, i))
                fov = extract_fields_or_variants(raw_lines, clean_lines, i, end_i, kind) if end_i > i else []
                types.append(TypeDef(kind, name, vis, file_path, i + 1, end_i + 1, doc, fov))
                i = end_i + 1
                continue

            m_const = re.match(
                r"^(pub(?:\([^)]*\))?\s+)?(const|type)\s+([A-Za-z_][A-Za-z0-9_]*)",
                cline,
            )
            if m_const and not in_cfg_test:
                vis = (m_const.group(1) or "private").strip()
                kind = m_const.group(2)
                name = m_const.group(3)
                doc = sanitize_doc(extract_doc_above(raw_lines, i))
                types.append(TypeDef(kind, name, vis, file_path, i + 1, i + 1, doc))
                i += 1
                continue

            m_impl = re.match(
                r"^impl(?:<[^>]*>)?\s+(?:[A-Za-z0-9_:<>]+\s+for\s+)?([A-Za-z_][A-Za-z0-9_]*)",
                cline,
            )
            if m_impl:
                # Locate opening brace
                brace_i = i
                while brace_i < n and "{" not in clean_lines[brace_i]:
                    brace_i += 1
                if brace_i < n:
                    current_impl_owner = m_impl.group(1)
                    current_impl_end = find_matching_brace(clean_lines, brace_i)
                    i = brace_i + 1
                    continue

        # Function or impl method
        m_fn = re.match(
            r"^(pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+([a-zA-Z_][a-zA-Z0-9_]*)",
            cline,
        )
        if m_fn and (current_impl_owner is not None or indent == 0 or in_cfg_test):
            vis = (m_fn.group(1) or "private").strip()
            name = m_fn.group(2)
            sig, brace_i = collect_signature(raw_lines, clean_lines, i)
            end_i = find_matching_brace(clean_lines, brace_i) if "{" in clean_lines[brace_i] else brace_i
            doc = sanitize_doc(extract_doc_above(raw_lines, i))
            is_test = in_cfg_test or (
                i > 0 and any("#[test]" in raw_lines[k] or "tokio::test" in raw_lines[k] for k in range(max(0, i - 3), i))
            )
            body_clean = "\n".join(clean_lines[brace_i : end_i + 1])
            fns.append(
                FnDef(
                    name=name,
                    owner=current_impl_owner,
                    vis=vis,
                    signature=sig,
                    file=file_path,
                    line=i + 1,
                    end_line=end_i + 1,
                    doc=doc,
                    is_test=is_test,
                    group_id=group_id,
                    _body_clean=body_clean,
                )
            )
            i = end_i + 1
            continue

        i += 1

    return types, fns, mod_doc


def synthesize_help(fn: FnDef) -> str:
    if fn.doc:
        return fn.doc
    if fn.is_test:
        words = fn.name.replace("_", " ")
        return f"Automated test verifying: {words}."
    words = fn.name.replace("_", " ")
    owner_part = f" on `{fn.owner}`" if fn.owner else ""
    verb_map = {
        "new": "Constructs a new instance",
        "connect": "Establishes connection and initializes client state",
        "build": "Constructs and wires",
        "render": "Renders",
        "handle": "Dispatches and processes",
        "poll": "Drains queued events and updates state",
        "send": "Serializes and transmits",
        "open": "Opens modal/resource for",
        "toggle": "Toggles state for",
        "sync": "Synchronizes state for",
        "refresh": "Rebuilds/refreshes",
        "load": "Loads persisted data for",
        "save": "Persists configuration/state for",
        "parse": "Parses input into structured types for",
        "extract": "Extracts structured items from",
        "clamp": "Clamps bounds for",
        "fetch": "Asynchronously fetches",
        "scroll": "Updates scroll offset for",
        "append": "Appends rendered widget/element for",
        "delete": "Deletes persisted record for",
        "spawn": "Spawns background async/OS task for",
    }
    first = fn.name.split("_", 1)[0]
    lead = verb_map.get(first)
    if lead:
        base = f"{lead} `{words}`{owner_part}"
    else:
        base = f"Executes `{words}`{owner_part}"
    if fn.calls:
        top = ", ".join(f"`{c}`" for c in fn.calls[:4])
        return f"{base}; calls {top}."
    return f"{base}."


def build_call_graph(all_fns: list[FnDef]) -> None:
    prod_fns = [f for f in all_fns if not f.is_test]
    by_qual: dict[str, FnDef] = {}
    by_short: dict[str, list[FnDef]] = defaultdict(list)
    for f in prod_fns:
        if f.name == "main":
            continue
        by_qual[f.qual_name] = f
        by_short[f.name].append(f)

    # Receiver variable name hints -> struct owner
    recv_hints = {
        "self": None,  # resolved dynamically to fn.owner
        "core": "DaemonCore",
        "guard": "DaemonCore",
        "st": "DaemonCore",
        "db": "HistoryDb",
        "cfg": "AppConfig",
        "config": "AppConfig",
        "tui_cfg": "TuiConfig",
        "tui_config": "TuiConfig",
        "pane": "NativeChatPane",
        "pane2": "NativeChatPane",
        "pane_ev": "NativeChatPane",
        "pane_load": "NativeChatPane",
        "pane_del": "NativeChatPane",
        "pane_regen": "NativeChatPane",
        "np": "NativeChatPane",
        "np2": "NativeChatPane",
        "native_pane": "NativeChatPane",
        "pp": "PreviewPane",
        "pp2": "PreviewPane",
        "preview_pane": "PreviewPane",
        "portal": "WebPortalPane",
        "portal2": "WebPortalPane",
        "portal_pane": "WebPortalPane",
        "client": "TuiClient",
        "d": "DaemonHandle",
        "daemon": "DaemonHandle",
        "tx": "DaemonHandle",
    }

    call_re = re.compile(r"([A-Za-z_][A-Za-z0-9_:.]*)\s*\(")
    method_re = re.compile(r"([A-Za-z_][A-Za-z0-9_]*)\s*\.\s*([a-zA-Z_][a-zA-Z0-9_]*)\s*\(")

    for fn in all_fns:
        seen_callees: list[str] = []
        seen_set: set[str] = set()
        body = fn._body_clean

        # 1) Method calls: recv.method(...)
        for m in method_re.finditer(body):
            recv, meth = m.group(1), m.group(2)
            if meth in NOISE_IDENTIFIERS or meth == fn.name:
                continue
            target_qual: str | None = None
            if recv == "self" and fn.owner and f"{fn.owner}::{meth}" in by_qual:
                target_qual = f"{fn.owner}::{meth}"
            elif recv in recv_hints and recv_hints[recv]:
                cand = f"{recv_hints[recv]}::{meth}"
                if cand in by_qual:
                    target_qual = cand
            if target_qual is None:
                cands = [c for c in by_short.get(meth, []) if c.owner is not None]
                if len(cands) == 1:
                    target_qual = cands[0].qual_name
                else:
                    same_file = [c for c in cands if c.file == fn.file]
                    if len(same_file) == 1:
                        target_qual = same_file[0].qual_name
            if target_qual and target_qual != fn.qual_name and target_qual not in seen_set:
                seen_set.add(target_qual)
                seen_callees.append(target_qual)

        # 2) Free or qualified calls: foo(...) / Type::foo(...) / mod::foo(...)
        for m in call_re.finditer(body):
            expr = m.group(1)
            # Skip method calls preceded by '.'
            start = m.start()
            if start > 0 and body[start - 1] == ".":
                continue
            parts = expr.split("::")
            short = parts[-1]
            if short in NOISE_IDENTIFIERS:
                continue
            target_qual = None
            if len(parts) >= 2:
                pair = f"{parts[-2]}::{short}"
                if pair in by_qual:
                    target_qual = pair
                else:
                    cands = [c for c in by_short.get(short, []) if c.owner is None]
                    if len(cands) == 1:
                        target_qual = cands[0].qual_name
            else:
                cands = [c for c in by_short.get(short, []) if c.owner is None]
                if len(cands) == 1:
                    target_qual = cands[0].qual_name
                elif len(cands) > 1:
                    same_file = [c for c in cands if c.file == fn.file]
                    if len(same_file) == 1:
                        target_qual = same_file[0].qual_name
            if target_qual and target_qual != fn.qual_name and target_qual not in seen_set:
                seen_set.add(target_qual)
                seen_callees.append(target_qual)

        fn.calls = seen_callees

    # Reverse index (called_by)
    for caller in all_fns:
        for callee_q in caller.calls:
            if callee_q in by_qual:
                callee = by_qual[callee_q]
                caller_label = caller.qual_name if not caller.is_test else f"[test] {caller.qual_name}"
                if caller_label not in callee.called_by:
                    callee.called_by.append(caller_label)


def main() -> None:
    OUT_REF_DIR.mkdir(parents=True, exist_ok=True)

    file_records: dict[str, tuple[list[TypeDef], list[FnDef], str, int]] = {}
    all_fns: list[FnDef] = []

    for gid, _title, _out_rel, files in GROUPS:
        for fp in files:
            p = ROOT / fp
            if not p.exists():
                continue
            types, fns, mod_doc = parse_file(fp, gid)
            loc = len(p.read_text(encoding="utf-8").splitlines())
            file_records[fp] = (types, fns, mod_doc, loc)
            all_fns.extend(fns)

    build_call_graph(all_fns)

    fn_by_qual: dict[str, FnDef] = {f.qual_name: f for f in all_fns if not f.is_test and f.name != "main"}
    mains_by_file: dict[str, FnDef] = {f.file: f for f in all_fns if not f.is_test and f.name == "main"}

    # Store unique key for called_by when caller is `main`
    for f in all_fns:
        if f.name == "main":
            for callee_q in f.calls:
                if callee_q in fn_by_qual:
                    callee = fn_by_qual[callee_q]
                    tag = f"{f.file}::main"
                    callee.called_by = [tag if x == "main" else x for x in callee.called_by]

    def format_fn_link(target_qual: str, current_group: str) -> str:
        if target_qual.endswith("::main"):
            fp = target_qual[:-6]
            target = mains_by_file.get(fp)
            if target:
                label = f"`{fp}::main`"
                if target.group_id == current_group:
                    return f"[{label}](#{target.anchor})"
                return f"[{label}](../{target.group_id}/index.html#{target.anchor})"
        clean_q = target_qual.removeprefix("[test] ")
        is_test_ref = target_qual.startswith("[test] ")
        target = fn_by_qual.get(clean_q)
        if not target and is_test_ref:
            for f in all_fns:
                if f.is_test and f.qual_name == clean_q:
                    target = f
                    break
        if not target:
            return f"`{target_qual}`"
        label = f"`{target_qual}`"
        if target.group_id == current_group:
            return f"[{label}](#{target.anchor})"
        return f"[{label}](../{target.group_id}/index.html#{target.anchor})"

    # Write per-subsystem detailed reference pages
    for gid, title, out_rel, files in GROUPS:
        lines: list[str] = [
            f"# Code Reference: {title}",
            "",
            "Complete inventory of structs, enums, constants, traits, `impl` methods, free functions, outgoing calls (`Calls`), and incoming callers (`Called by`). Click any `[src]` link to jump straight to the syntax-highlighted line in Rustdoc.",
            "",
            "## Files in This Subsystem",
            "",
            "| File | Lines | Types / Consts | Functions & Methods | Tests |",
            "| --- | ---: | ---: | ---: | ---: |",
        ]
        for fp in files:
            if fp not in file_records:
                continue
            types, fns, _mdoc, loc = file_records[fp]
            prod_n = sum(1 for f in fns if not f.is_test)
            test_n = sum(1 for f in fns if f.is_test)
            src_url = src_html_rel(fp, depth_from_manual_sub=4)
            f_anchor = "file-" + re.sub(r"[^a-zA-Z0-9_-]+", "-", fp).lower()
            lines.append(
                f"| [`{fp}`](#{f_anchor}) ([src]({src_url})) | {loc} | {len(types)} | {prod_n} | {test_n} |"
            )
        lines.append("")

        for fp in files:
            if fp not in file_records:
                continue
            types, fns, mod_doc, loc = file_records[fp]
            src_url = src_html_rel(fp, depth_from_manual_sub=4)
            f_anchor = "file-" + re.sub(r"[^a-zA-Z0-9_-]+", "-", fp).lower()
            lines.append(f"<a id=\"{f_anchor}\"></a>")
            lines.append("")
            lines.append(f"## File: `{fp}` ({loc} lines) — [View Full Source]({src_url})")
            lines.append("")
            if mod_doc:
                lines.append(f"> {mod_doc}")
                lines.append("")

            if types:
                lines.append("### Data Structures, Enums & Constants")
                lines.append("")
                for td in types:
                    lines.append(
                        f"- **`{td.kind} {td.name}`** (`{td.vis}`, [L{td.line}–L{td.end_line}]({src_url}#{td.line}))"
                    )
                    if td.doc:
                        lines.append(f"  - *Purpose*: {td.doc}")
                    if td.fields_or_variants:
                        label = "Fields" if td.kind == "struct" else "Variants"
                        lines.append(f"  - *{label}*: {', '.join(td.fields_or_variants)}")
                lines.append("")

            prod_fns = [f for f in fns if not f.is_test]
            if prod_fns:
                lines.append("### Functions & Methods (with Call Graph)")
                lines.append("")
                for fn in prod_fns:
                    help_txt = synthesize_help(fn)
                    calls_md = (
                        ", ".join(format_fn_link(c, gid) for c in fn.calls)
                        if fn.calls
                        else "*none (leaf)*"
                    )
                    callers_md = (
                        ", ".join(format_fn_link(c, gid) for c in fn.called_by)
                        if fn.called_by
                        else "*entry point / closure / external*"
                    )
                    lines.append(f"<a id=\"{fn.anchor}\"></a>")
                    lines.append("")
                    lines.append(
                        f"#### `{fn.qual_name}` — `{fn.vis}` ([L{fn.line}–L{fn.end_line}]({src_url}#{fn.line}))"
                    )
                    lines.append("")
                    lines.append(f"```rust,ignore\n{fn.signature}\n```")
                    lines.append("")
                    lines.append(f"- **What it does**: {help_txt}")
                    lines.append(f"- **Calls**: {calls_md}")
                    lines.append(f"- **Called by**: {callers_md}")
                    lines.append("")

            test_fns = [f for f in fns if f.is_test]
            if test_fns:
                lines.append("### Unit / Integration Tests")
                lines.append("")
                for fn in test_fns:
                    calls_md = (
                        ", ".join(format_fn_link(c, gid) for c in fn.calls)
                        if fn.calls
                        else "*self-contained*"
                    )
                    lines.append(f"<a id=\"{fn.anchor}\"></a>")
                    lines.append(
                        f"- **`{fn.qual_name}`** ([L{fn.line}–L{fn.end_line}]({src_url}#{fn.line})) — {synthesize_help(fn)} Exercises: {calls_md}"
                    )
                lines.append("")

        (ROOT / out_rel).write_text("\n".join(lines), encoding="utf-8")

    # Build Master Code Index (08_code_index.md)
    total_loc = sum(v[3] for v in file_records.values())
    total_types = sum(len(v[0]) for v in file_records.values())
    total_prod_fns = sum(sum(1 for f in v[1] if not f.is_test) for v in file_records.values())
    total_tests = sum(sum(1 for f in v[1] if f.is_test) for v in file_records.values())

    # Cross-subsystem call counts
    cross_edges: dict[tuple[str, str], int] = defaultdict(int)
    for fn in all_fns:
        if fn.is_test:
            continue
        for c in fn.calls:
            if c in fn_by_qual:
                cg = fn_by_qual[c].group_id
                if cg != fn.group_id:
                    cross_edges[(fn.group_id, cg)] += 1

    idx_lines: list[str] = [
        "# Complete Codebase Index & Call-Graph Reference",
        "",
        "This index is automatically generated from the live Rust source tree (`scripts/gen_code_index.py`) every time `./scripts/docs.sh` builds or checks documentation.",
        "",
        f"- **Total Files Indexed**: {len(file_records)} (`{total_loc}` lines of Rust)",
        f"- **Data Types / Enums / Constants**: {total_types}",
        f"- **Production Functions & Methods**: {total_prod_fns}",
        f"- **Automated Tests**: {total_tests}",
        "",
        "## Subsystem Code Reference Chapters",
        "",
        "| Subsystem Chapter | Files Covered | Rustdoc Link |",
        "| --- | --- | --- |",
    ]
    for gid, title, _out_rel, files in GROUPS:
        f_list = ", ".join(f"`{f}`" for f in files if f in file_records)
        idx_lines.append(
            f"| **{title}** | {f_list} | [`code_ref::{gid}`](crate::manual::code_ref::{gid}) |"
        )
    idx_lines.append("")

    idx_lines.append("## Cross-Subsystem Call Matrix")
    idx_lines.append("")
    idx_lines.append("| Caller Subsystem | Callee Subsystem | Direct Internal Call Edges |")
    idx_lines.append("| --- | --- | ---: |")
    for (src_g, dst_g), cnt in sorted(cross_edges.items(), key=lambda x: (-x[1], x[0])):
        idx_lines.append(
            f"| [`{src_g}`](crate::manual::code_ref::{src_g}) | [`{dst_g}`](crate::manual::code_ref::{dst_g}) | {cnt} |"
        )
    idx_lines.append("")

    idx_lines.append("## Full Repository File Inventory")
    idx_lines.append("")
    idx_lines.append("| File | Lines | Types | Functions/Methods | Tests | Reference Chapter |")
    idx_lines.append("| --- | ---: | ---: | ---: | ---: | --- |")
    for gid, _title, _out_rel, files in GROUPS:
        for fp in files:
            if fp not in file_records:
                continue
            types, fns, _mdoc, loc = file_records[fp]
            prod_n = sum(1 for f in fns if not f.is_test)
            test_n = sum(1 for f in fns if f.is_test)
            src_url = src_html_rel(fp, depth_from_manual_sub=3)
            f_anchor = "file-" + re.sub(r"[^a-zA-Z0-9_-]+", "-", fp).lower()
            idx_lines.append(
                f"| [`{fp}`](../code_ref/{gid}/index.html#{f_anchor}) ([src]({src_url})) | {loc} | {len(types)} | {prod_n} | {test_n} | [`{gid}`](crate::manual::code_ref::{gid}) |"
            )
    idx_lines.append("")

    # Most-connected (hub) functions
    hubs = sorted(
        [f for f in all_fns if not f.is_test and (len(f.called_by) >= 2 or len(f.calls) >= 4)],
        key=lambda f: (-(len(f.called_by) + len(f.calls)), f.file, f.line),
    )[:30]
    if hubs:
        idx_lines.append("## Top Architectural Hub Functions (Most Callers / Callees)")
        idx_lines.append("")
        idx_lines.append("| Symbol | File | Outgoing Calls | Incoming Callers |")
        idx_lines.append("| --- | --- | ---: | ---: |")
        for h in hubs:
            idx_lines.append(
                f"| [`{h.qual_name}`](../code_ref/{h.group_id}/index.html#{h.anchor}) | `{h.file}:{h.line}` | {len(h.calls)} | {len(h.called_by)} |"
            )
        idx_lines.append("")

    OUT_INDEX.write_text("\n".join(idx_lines), encoding="utf-8")
    print(
        f"Indexed {len(file_records)} files ({total_loc} lines, {total_types} types, "
        f"{total_prod_fns} functions/methods, {total_tests} tests)."
    )


if __name__ == "__main__":
    main()

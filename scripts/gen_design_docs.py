#!/usr/bin/env python3
"""
Deterministic Architecture Documentation, Diagram & Word (.docx) Generator for HyprPilot.

Single source of truth inputs:
  - Cargo.toml                         (crate version, edition, MSRV)
  - CHANGELOG.md                       (every release from v0.1.0 to current)
  - docs/design/architecture_spec.json (ADRs, NFRs, HLD/LLD specs, schemas, release focus)
  - src/ & server/src/                 (live file count & LOC inventory)

Outputs:
  1. 7 shared SVG diagrams in docs/assets/
  2. 3 industry-standard Word (.docx) files in docs/design/
       - HyprPilot_Design_Document.docx
       - HyprPilot_HLD.docx
       - HyprPilot_LLD.docx
  3. 2 static manual chapters in docs/manual/
       - 09_cloud_and_design_docs.md
       - 10_release_history_extended.md

Zero third-party Python packages required (Python 3 stdlib + `/usr/bin/rsvg-convert`).
"""

from __future__ import annotations

import datetime as dt
import html
import json
import os
import pathlib
import re
import shutil
import struct
import subprocess
import tempfile
import zipfile
from dataclasses import dataclass, field
from typing import Dict, List, Optional, Tuple


ROOT = pathlib.Path(__file__).resolve().parent.parent
DESIGN_DIR = ROOT / "docs" / "design"
ASSETS_DIR = ROOT / "docs" / "assets"
MANUAL_DIR = ROOT / "docs" / "manual"
SPEC_PATH = DESIGN_DIR / "architecture_spec.json"
CHANGELOG_PATH = ROOT / "CHANGELOG.md"
CARGO_PATH = ROOT / "Cargo.toml"

# Palette shared across SVGs & Word documents
PALETTE = {
    "bg_dark": "#0F172A",
    "surface": "#1E293B",
    "surface_alt": "#334155",
    "border": "#475569",
    "indigo": "#4F46E5",
    "indigo_soft": "#EEF2FF",
    "blue": "#0284C7",
    "blue_soft": "#E0F2FE",
    "teal": "#0D9488",
    "teal_soft": "#CCFBF1",
    "emerald": "#059669",
    "emerald_soft": "#D1FAE5",
    "amber": "#D97706",
    "amber_soft": "#FEF3C7",
    "rose": "#E11D48",
    "rose_soft": "#FFE4E6",
    "purple": "#7C3AED",
    "purple_soft": "#EDE9FE",
    "text_dark": "#0F172A",
    "text_muted": "#475569",
    "text_light": "#F8FAFC",
    "text_slate": "#CBD5E1",
    "row_alt": "F8FAFC",
    "hdr_navy": "1E293B",
    "accent_hex": "3730A3",
    "border_hex": "CBD5E1",
    "code_bg": "F1F5F9",
    "callout_bg": "EEF2FF",
}


@dataclass
class ChangelogRelease:
    version: str
    date: str
    headline: str
    sections: Dict[str, List[str]] = field(default_factory=dict)

    @property
    def added_count(self) -> int:
        return len(self.sections.get("Added", []))

    @property
    def changed_count(self) -> int:
        return len(self.sections.get("Changed", []))

    @property
    def fixed_count(self) -> int:
        return len(self.sections.get("Fixed", []))

    @property
    def removed_count(self) -> int:
        return len(self.sections.get("Removed", [])) + len(self.sections.get("Security", []))

    @property
    def total_items(self) -> int:
        return sum(len(v) for v in self.sections.values())


def parse_cargo_version() -> str:
    txt = CARGO_PATH.read_text(encoding="utf-8")
    m = re.search(r'^version\s*=\s*"([^"]+)"', txt, re.M)
    return m.group(1) if m else "0.26.0"


def count_rust_metrics() -> Dict[str, int]:
    def walk(base: pathlib.Path) -> Tuple[int, int]:
        files, lines = 0, 0
        if not base.exists():
            return 0, 0
        for p in sorted(base.rglob("*.rs")):
            files += 1
            lines += len(p.read_text(encoding="utf-8", errors="ignore").splitlines())
        return files, lines

    src_files, src_lines = walk(ROOT / "src")
    srv_files, srv_lines = walk(ROOT / "server" / "src")
    test_files, test_lines = walk(ROOT / "tests")
    return {
        "src_files": src_files,
        "src_lines": src_lines,
        "server_files": srv_files,
        "server_lines": srv_lines,
        "test_files": test_files,
        "test_lines": test_lines,
        "total_files": src_files + srv_files + test_files,
        "total_lines": src_lines + srv_lines + test_lines,
    }


def parse_changelog() -> List[ChangelogRelease]:
    """Parse all dated version blocks from CHANGELOG.md (newest first)."""
    text = CHANGELOG_PATH.read_text(encoding="utf-8")
    pattern = re.compile(r"^## \[(\d+\.\d+\.\d+)\]\s*-\s*(\d{4}-\d{2}-\d{2})\s*$", re.M)
    matches = list(pattern.finditer(text))
    releases: List[ChangelogRelease] = []

    for i, m in enumerate(matches):
        ver = m.group(1)
        date = m.group(2)
        start = m.end()
        end = matches[i + 1].start() if i + 1 < len(matches) else len(text)
        block = text[start:end].strip()

        headline_lines: List[str] = []
        sections: Dict[str, List[str]] = {}
        current_sec: Optional[str] = None
        current_item_parts: List[str] = []

        def flush_item() -> None:
            if current_sec is not None and current_item_parts:
                joined = " ".join(p.strip() for p in current_item_parts if p.strip())
                if joined:
                    sections.setdefault(current_sec, []).append(joined)
                current_item_parts.clear()

        for raw in block.splitlines():
            line = raw.rstrip()
            if line.strip() == "---":
                continue
            if re.match(r"^\[[^\]]+\]:\s*https?://", line.strip()):
                continue
            sec_m = re.match(r"^###\s+(.+?)\s*$", line)
            if sec_m:
                flush_item()
                current_sec = sec_m.group(1).strip()
                sections.setdefault(current_sec, [])
                continue
            if current_sec is None:
                if line.strip():
                    headline_lines.append(line.strip())
                continue
            if re.match(r"^- ", line):
                flush_item()
                current_item_parts.append(line[2:].strip())
            elif re.match(r"^  +- ", line):
                sub = re.sub(r"^\s+-\s+", "", line).strip()
                if current_item_parts:
                    current_item_parts.append("— " + sub)
                else:
                    current_item_parts.append(sub)
            elif line.strip() and current_item_parts:
                current_item_parts.append(line.strip())

        flush_item()
        headline = " ".join(headline_lines).strip()
        if not headline:
            headline = f"Release v{ver}"
        releases.append(
            ChangelogRelease(
                version=ver,
                date=date,
                headline=headline,
                sections=sections,
            )
        )
    return releases


# ---------------------------------------------------------------------------
# SVG Diagram Builders (7 Shared High-Resolution SVGs)
# ---------------------------------------------------------------------------

def _esc(s: str) -> str:
    return html.escape(str(s), quote=True)


def _svg_header(w: int, h: int, title: str, subtitle: str) -> List[str]:
    return [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" font-family="Inter, Segoe UI, Liberation Sans, Arial, sans-serif">',
        "<defs>",
        '  <linearGradient id="hdrGrad" x1="0%" y1="0%" x2="100%" y2="0%">',
        '    <stop offset="0%" stop-color="#0F172A"/>',
        '    <stop offset="60%" stop-color="#1E1B4B"/>',
        '    <stop offset="100%" stop-color="#0F172A"/>',
        "  </linearGradient>",
        '  <marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">',
        '    <path d="M 0 1 L 10 5 L 0 9 z" fill="#475569"/>',
        "  </marker>",
        '  <marker id="arrowBlue" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">',
        '    <path d="M 0 1 L 10 5 L 0 9 z" fill="#0284C7"/>',
        "  </marker>",
        '  <marker id="arrowTeal" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">',
        '    <path d="M 0 1 L 10 5 L 0 9 z" fill="#0D9488"/>',
        "  </marker>",
        '  <marker id="arrowRose" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">',
        '    <path d="M 0 1 L 10 5 L 0 9 z" fill="#E11D48"/>',
        "  </marker>",
        "</defs>",
        f'<rect width="{w}" height="{h}" rx="12" fill="#F8FAFC" stroke="#CBD5E1" stroke-width="1.5"/>',
        f'<rect x="0" y="0" width="{w}" height="68" rx="12" fill="url(#hdrGrad)"/>',
        f'<rect x="0" y="54" width="{w}" height="14" fill="url(#hdrGrad)"/>',
        f'<text x="26" y="31" font-size="19" font-weight="700" fill="#F8FAFC">{_esc(title)}</text>',
        f'<text x="26" y="53" font-size="12" fill="#CBD5E1">{_esc(subtitle)}</text>',
    ]


def _box(
    x: int, y: int, w: int, h: int, title: str, lines: List[str],
    fill: str = "#FFFFFF", stroke: str = "#64748B", hdr_fill: str = "#1E293B", hdr_txt: str = "#FFFFFF"
) -> str:
    parts = [
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="9" fill="{fill}" stroke="{stroke}" stroke-width="1.8"/>',
        f'<rect x="{x}" y="{y}" width="{w}" height="28" rx="9" fill="{hdr_fill}"/>',
        f'<rect x="{x}" y="{y+18}" width="{w}" height="10" fill="{hdr_fill}"/>',
        f'<text x="{x + 12}" y="{y + 19}" font-size="12.5" font-weight="700" fill="{hdr_txt}">{_esc(title)}</text>',
    ]
    cy = y + 47
    for ln in lines:
        parts.append(f'<text x="{x + 12}" y="{cy}" font-size="11" fill="#1E293B">{_esc(ln)}</text>')
        cy += 16
    return "\n".join(parts)


def gen_system_landscape_svg(version: str) -> str:
    w, h = 1120, 640
    out = _svg_header(
        w, h,
        f"HyprPilot v{version} — System Context & Integration Landscape",
        "Dual desktop frontends bridged via single-user local IPC to hyprpilotd, external LLMs, host OS, and optional cloud telemetry",
    )
    # Zone backgrounds
    out.append('<rect x="24" y="88" width="248" height="492" rx="10" fill="#EEF2FF" stroke="#818CF8" stroke-dasharray="6,4" stroke-width="1.5"/>')
    out.append('<text x="38" y="109" font-size="11.5" font-weight="700" fill="#3730A3">CLIENT FRONTENDS (LINUX / WIN / MAC)</text>')

    out.append('<rect x="318" y="88" width="420" height="492" rx="10" fill="#ECFDF5" stroke="#34D399" stroke-dasharray="6,4" stroke-width="1.5"/>')
    out.append('<text x="332" y="109" font-size="11.5" font-weight="700" fill="#065F46">UNIFIED SESSION CORE &amp; LOCAL STORAGE</text>')

    out.append('<rect x="784" y="88" width="312" height="492" rx="10" fill="#FFF7ED" stroke="#FB923C" stroke-dasharray="6,4" stroke-width="1.5"/>')
    out.append('<text x="798" y="109" font-size="11.5" font-weight="700" fill="#9A3412">EXTERNAL SERVICES &amp; TARGETS</text>')

    # Clients
    out.append(_box(40, 128, 216, 128, "GTK4 GUI (hyprpilot)", [
        "Libadwaita window & sidebar",
        "NativeChatPane + Streaming",
        "PreviewPane (Zoom / 2MiB cap)",
        "Web Portals (WebKit/WV2/WK)",
        "Ctrl+F Find, Drag-Drop, Paste"
    ], stroke="#4F46E5", hdr_fill="#4338CA"))

    out.append(_box(40, 276, 216, 124, "Ratatui TUI (hyprpilot-tui)", [
        "3-Pane Chat / Thread / Preview",
        "Vim + Ergonomic navigation",
        "Kitty / Sixel / ANSI media",
        ":history, :config, :update, :bug",
        "TTY masked SSH passphrase"
    ], stroke="#4F46E5", hdr_fill="#4F46E5"))

    out.append(_box(40, 420, 216, 118, "Launcher (hyprpilot-toggle)", [
        "Instant Alt+Space / Super+Space",
        "Hyprland workspace & geometry",
        "Windows / macOS WM focus",
        "Zero-lag single-instance raise"
    ], stroke="#6366F1", hdr_fill="#312E81"))

    # Daemon & Storage
    out.append(_box(340, 128, 376, 210, "Session Daemon (hyprpilotd)", [
        "LocalListener IPC (UDS on Unix / Named Pipe on Win)",
        "HYPRPILOT_BUILD_ID handshake & self-heal replace",
        "Per-conversation Tokio concurrent stream workers",
        "ToolTagStreamFilter + 20s heartbeat + 120s watchdog",
        "3-Tier CommandRisk agent loop (max 8 steps / 30s)",
        "Smart OS/Env context injector + Web tool router",
        "Async telemetry ring buffer (max 100, flush 2m + after each reply)"
    ], stroke="#059669", hdr_fill="#065F46"))

    out.append(_box(340, 358, 180, 180, "SQLite WAL (history.db)", [
        "conversations table",
        "messages + stats_json",
        "Indexed LIKE search",
        "Branch & pin metadata",
        "Additive schema PRAGMA",
        "Export/Import JSON/HTML"
    ], stroke="#0D9488", hdr_fill="#0F766E"))

    out.append(_box(536, 358, 180, 180, "Config & OS Layer", [
        "config.toml / tui.toml",
        "API keys & base URLs",
        "Hyprland/WM keybinds",
        "UUIDv4 install_id",
        "GitHub updater check",
        "Cross-platform paths"
    ], stroke="#0D9488", hdr_fill="#0F766E"))

    # External Services
    out.append(_box(800, 128, 280, 108, "AI Model Providers (HTTPS/SSE)", [
        "OpenAI-Compatible (GPT / Ollama / Groq)",
        "Anthropic Messages API (Claude)",
        "Google Gemini generateContent SSE",
        "HTTP 401/404/429 actionable hints"
    ], stroke="#D97706", hdr_fill="#B45309"))

    out.append(_box(800, 250, 280, 108, "Host Shell, Files & Remote SSH", [
        "Native analyze_dir (250k / 15s cap)",
        "read_file / diff_files / write_new_file",
        "Remote SSH read & askpass pipeline",
        "Hard-blocked catastrophic guardrails"
    ], stroke="#E11D48", hdr_fill="#9F1239"))

    out.append(_box(800, 372, 280, 102, "Live Web & GitHub Ecosystem", [
        "Open-Meteo Weather & DuckDuckGo Search",
        "Cleaned public web_fetch reader",
        "GitHub Releases self-updater & Issues API"
    ], stroke="#0284C7", hdr_fill="#0369A1"))

    out.append(_box(800, 488, 280, 82, "HyprPilot Cloud (Axum Telemetry)", [
        "POST /v1/telemetry/events (Opt-In Only)",
        "GET /admin Analytics Dashboard ($0 stack)"
    ], stroke="#7C3AED", hdr_fill="#5B21B6"))

    # Arrows
    out.append('<line x1="256" y1="192" x2="338" y2="192" stroke="#475569" stroke-width="2" marker-end="url(#arrow)" marker-start="url(#arrow)"/>')
    out.append('<text x="271" y="185" font-size="10" font-weight="700" fill="#334155">NDJSON</text>')
    out.append('<line x1="256" y1="330" x2="338" y2="256" stroke="#475569" stroke-width="2" marker-end="url(#arrow)" marker-start="url(#arrow)"/>')
    out.append('<line x1="256" y1="470" x2="338" y2="450" stroke="#475569" stroke-width="1.8" stroke-dasharray="4,3" marker-end="url(#arrow)"/>')

    out.append('<line x1="528" y1="338" x2="430" y2="356" stroke="#0D9488" stroke-width="1.8" marker-end="url(#arrowTeal)"/>')
    out.append('<line x1="570" y1="338" x2="620" y2="356" stroke="#0D9488" stroke-width="1.8" marker-end="url(#arrowTeal)"/>')

    out.append('<line x1="716" y1="178" x2="798" y2="178" stroke="#0284C7" stroke-width="2" marker-end="url(#arrowBlue)" marker-start="url(#arrowBlue)"/>')
    out.append('<line x1="716" y1="230" x2="798" y2="300" stroke="#E11D48" stroke-width="2" marker-end="url(#arrowRose)"/>')
    out.append('<line x1="716" y1="276" x2="798" y2="418" stroke="#0284C7" stroke-width="1.8" marker-end="url(#arrowBlue)"/>')
    out.append('<line x1="716" y1="316" x2="798" y2="526" stroke="#7C3AED" stroke-width="1.8" stroke-dasharray="5,3" marker-end="url(#arrow)"/>')

    out.append('<text x="24" y="616" font-size="11" fill="#475569">HyprPilot Architecture — Shared Asset: docs/assets/system-landscape.svg | Zero PII crosses telemetry boundary unless explicitly opted in.</text>')
    out.append("</svg>")
    return "\n".join(out)


def gen_hld_component_map_svg(version: str) -> str:
    w, h = 1120, 620
    out = _svg_header(
        w, h,
        f"HyprPilot v{version} — High-Level Modular Component Architecture",
        "Clean separation across Presentation, IPC Daemon Hub, Engines (AI / Agent / Web / Preview), OS Abstraction, and Standalone Cloud Server",
    )

    layers = [
        (88, 92, "#EEF2FF", "#6366F1", "L1  PRESENTATION & CLI LAYER", [
            ("src/ui/window.rs + native_chat.rs", "GTK4 shell, sidebar search, Ctrl+F, attachments"),
            ("src/ui/preview.rs + settings.rs", "Zoomable preview, provider badges, updater UI"),
            ("src/bin/hyprpilot-tui.rs", "Ratatui 3-pane UI, modals & Kitty graphics"),
            ("src/bin/hyprpilot-toggle.rs", "Hotkey raise/hide & geometry restore"),
        ]),
        (194, 92, "#ECFDF5", "#10B981", "L2  DAEMON ORCHESTRATION HUB (src/daemon.rs)", [
            ("IPC Acceptor & ClientSlots", "UDS/Named Pipe NDJSON + per-client viewport"),
            ("BUILD_ID Handshake", "Compile SHA lockstep + idle auto-replace"),
            ("Stream Worker Pool", "Multi-chat Tokio SSE tasks + Abort/Regenerate"),
            ("Watchdog & Loop Breaker", "20s heartbeat, 120/180s stall guard, TagFilter"),
        ]),
        (300, 92, "#E0F2FE", "#0284C7", "L3  INTELLIGENCE, AGENT & CONTENT ENGINES", [
            ("src/ai/* + src/context.rs", "OpenAI/Anthropic/Gemini SSE + Smart OS prompt"),
            ("src/agent.rs (3-Tier Risk)", "analyze_dir, diff_files, read/write, SSH askpass"),
            ("src/web.rs + src/preview.rs", "Open-Meteo, DuckDuckGo, web_fetch, PDF/HTML"),
            ("src/export.rs + updater.rs", "pulldown_cmark HTML/JSON, GitHub release update"),
        ]),
        (406, 92, "#FEF3C7", "#D97706", "L4  PERSISTENCE, OS PLATFORM & PRIVACY LAYER", [
            ("src/storage/db.rs", "SQLite WAL history.db + paged full-text search"),
            ("src/storage/config.rs", "config.toml + tui.toml atomic persistence"),
            ("src/platform/* & hyprland/", "Windows Named Pipe, UDS, WV2/WKWebView, hyprctl"),
            ("src/telemetry.rs", "Opt-in ring buffer (max 100) + UUIDv4 install_id"),
        ]),
        (512, 84, "#EDE9FE", "#7C3AED", "L5  HYPRPILOT CLOUD WORKSPACE (server/src/*)", [
            ("lib.rs + rate_limit.rs", "Axum 0.8 router, per-IP token bucket, CORS"),
            ("schema.rs (v1 Allowlist)", "Rejects PII, limits 25 events/batch, UTC day"),
            ("db.rs (SQLite Rollups)", "installations & daily_rollups (<50 MB/year)"),
            ("dashboard.rs (/admin)", "Bearer-protected dark-mode analytics web UI"),
        ]),
    ]

    for y, lh, bg, stroke, label, cards in layers:
        out.append(f'<rect x="24" y="{y}" width="1072" height="{lh}" rx="8" fill="{bg}" stroke="{stroke}" stroke-width="1.5"/>')
        out.append(f'<text x="36" y="{y + 18}" font-size="11" font-weight="700" fill="#0F172A">{_esc(label)}</text>')
        cw = 252
        gap = 12
        start_x = 36
        for idx, (c_title, c_desc) in enumerate(cards):
            cx = start_x + idx * (cw + gap)
            cy = y + 25
            ch = lh - 34
            out.append(f'<rect x="{cx}" y="{cy}" width="{cw}" height="{ch}" rx="6" fill="#FFFFFF" stroke="#94A3B8" stroke-width="1.2"/>')
            out.append(f'<text x="{cx + 9}" y="{cy + 19}" font-size="11" font-weight="700" fill="#0F172A">{_esc(c_title)}</text>')
            out.append(f'<text x="{cx + 9}" y="{cy + 37}" font-size="10" fill="#475569">{_esc(c_desc)}</text>')

    out.append('<text x="24" y="610" font-size="11" fill="#475569">Shared Asset: docs/assets/hld-component-map.svg | Desktop crate has zero runtime dependency on server/; communication is strictly async HTTPS JSON.</text>')
    out.append("</svg>")
    return "\n".join(out)


def gen_lld_daemon_ipc_svg() -> str:
    w, h = 1120, 660
    out = _svg_header(
        w, h,
        "Low-Level IPC Sequence, BUILD_ID Lockstep & Agent Stream Pipeline",
        "NDJSON LocalListener/LocalStream framing, streaming ToolTagStreamFilter holdback, and 3-tier execution with interactive gating",
    )

    actors = [
        (110, "Client (GUI / TUI)"),
        (330, "hyprpilotd IPC Hub"),
        (560, "AI SSE Adapter"),
        (790, "Agent / CommandRisk"),
        (1000, "SQLite WAL / Host"),
    ]
    for ax, label in actors:
        out.append(f'<rect x="{ax - 76}" y="86" width="152" height="34" rx="7" fill="#1E293B" stroke="#4F46E5" stroke-width="1.5"/>')
        out.append(f'<text x="{ax}" y="107" text-anchor="middle" font-size="11.5" font-weight="700" fill="#FFFFFF">{_esc(label)}</text>')
        out.append(f'<line x1="{ax}" y1="120" x2="{ax}" y2="612" stroke="#94A3B8" stroke-width="1.5" stroke-dasharray="5,4"/>')

    steps = [
        (150, 330, 110, "#4F46E5", "1. Hello { build_id, replaceable } (Verify HYPRPILOT_BUILD_ID)"),
        (182, 110, 330, "#4F46E5", "2. Handshake { build_id, client_kind } -> GlobalSnapshot + History"),
        (216, 110, 330, "#0284C7", "3. SendPrompt { conversation_id, prompt }"),
        (246, 330, 1000, "#0D9488", "4. Persist user message -> SELECT context -> Emit StreamStarted"),
        (280, 330, 560, "#0284C7", "5. HTTPS POST SSE (+ Smart Context + Web/Agent system prompt)"),
        (314, 560, 330, "#0284C7", "6. Token chunks -> ToolTagStreamFilter (holds <tool_call> & ```tool_call)"),
        (348, 330, 110, "#059669", "7. StreamDelta { chunk } (Clean visible prose only; 20s heartbeat)"),
        (384, 330, 790, "#D97706", "8. Parse ToolCall -> Duplicate Loop Check -> CommandRisk Gate"),
        (416, 790, 1000, "#059669", "9a. AutoAllow: analyze_dir (250k/15s) / read_file / web_search / diff"),
        (450, 790, 110, "#E11D48", "9b. NeedsApproval / SshPassword -> AgentPromptRequest banner (Esc/Approve)"),
        (484, 110, 790, "#E11D48", "10. RespondAgentPrompt { approved, secret } -> Execute (30s timeout)"),
        (518, 790, 560, "#D97706", "11. Inject <tool_result> -> Loop up to MAX_AGENT_STEPS = 8"),
        (552, 560, 330, "#0284C7", "12. Final SSE Synthesis (120s idle / 180s stall watchdog active)"),
        (586, 330, 1000, "#0D9488", "13. Persist assistant reply + stats_json -> StreamFinished -> Telemetry"),
    ]
    for y, x1, x2, col, txt in steps:
        mid = (x1 + x2) // 2
        if x1 < x2:
            out.append(f'<line x1="{x1 + 6}" y1="{y}" x2="{x2 - 6}" y2="{y}" stroke="{col}" stroke-width="2" marker-end="url(#arrow)"/>')
        else:
            out.append(f'<line x1="{x1 - 6}" y1="{y}" x2="{x2 + 6}" y2="{y}" stroke="{col}" stroke-width="2" marker-end="url(#arrow)"/>')
        tw = len(txt) * 5.7 + 14
        out.append(f'<rect x="{mid - tw / 2:.1f}" y="{y - 17}" width="{tw:.1f}" height="15" rx="3" fill="#F8FAFC" opacity="0.94"/>')
        out.append(f'<text x="{mid}" y="{y - 6}" text-anchor="middle" font-size="10.2" font-weight="600" fill="{col}">{_esc(txt)}</text>')

    out.append('<text x="24" y="642" font-size="11" fill="#475569">Shared Asset: docs/assets/lld-daemon-ipc-flow.svg | Duplicate (tool, args) calls trigger loop-break into final synthesis.</text>')
    out.append("</svg>")
    return "\n".join(out)


def gen_cloud_telemetry_sync_svg() -> str:
    w, h = 1120, 620
    out = _svg_header(
        w, h,
        "HyprPilot Cloud Architecture — Phase 1 Live Telemetry & Phase 2 E2EE Sync",
        "Axum + SQLite WAL telemetry and account services with client-side PBKDF2 + AES-256-GCM cross-device sync",
    )

    # Phase 1 left panel
    out.append('<rect x="24" y="88" width="526" height="492" rx="10" fill="#ECFDF5" stroke="#059669" stroke-width="1.8"/>')
    out.append('<text x="40" y="112" font-size="13" font-weight="700" fill="#065F46">PHASE 1 (LIVE IN server/) — ANONYMOUS OPT-OUT TELEMETRY</text>')

    out.append(_box(42, 130, 490, 94, "Desktop Batcher (src/telemetry.rs -> hyprpilotd)", [
        "Enabled by default; disable in GUI Settings or TUI :telemetry off",
        "UUIDv4 install_id only; strips all prompts, paths, hostnames, keys",
        "VecDeque ring buffer (max 100) -> batches of <= 25 flushed every 2 min + after each reply"
    ], stroke="#0D9488", hdr_fill="#0F766E"))

    out.append(_box(42, 248, 490, 128, "Axum 0.8 API & Guardrails (server/src/lib.rs, rate_limit.rs, schema.rs)", [
        "GET  /v1/health            -> schema_version: 1 liveness",
        "POST /v1/telemetry/events  -> 64 KiB cap + in-memory per-IP token bucket",
        "Allowlist validator: ALLOWED_EVENTS (7), ALLOWED_OS (4), ALLOWED_DIM_KEYS (11)",
        "Rounds ts_unix server-side to UTC day (YYYY-MM-DD); IPs never hit disk"
    ], stroke="#059669", hdr_fill="#065F46"))

    out.append(_box(42, 400, 238, 160, "SQLite WAL (server/src/db.rs)", [
        "installations table",
        "  install_id, first/last_seen_day",
        "  os, arch, app_version, frontend",
        "daily_rollups table (<50MB/yr)",
        "  PK(day, os, ver, event, dim_key)"
    ], stroke="#059669", hdr_fill="#047857"))

    out.append(_box(294, 400, 238, 160, "Admin Dashboard (/admin)", [
        "GET /v1/admin/summary?days=N",
        "Bearer HYPRPILOT_ADMIN_TOKEN",
        "Constant-time token comparison",
        "Tracks OS share, update health,",
        "feature adoption & API error rates"
    ], stroke="#0284C7", hdr_fill="#0369A1"))

    out.append('<line x1="287" y1="224" x2="287" y2="246" stroke="#059669" stroke-width="2.2" marker-end="url(#arrowTeal)"/>')
    out.append('<line x1="160" y1="376" x2="160" y2="398" stroke="#059669" stroke-width="2" marker-end="url(#arrowTeal)"/>')
    out.append('<line x1="413" y1="376" x2="413" y2="398" stroke="#0284C7" stroke-width="2" marker-end="url(#arrowBlue)"/>')

    # Phase 2 right panel
    out.append('<rect x="570" y="88" width="526" height="492" rx="10" fill="#EEF2FF" stroke="#6366F1" stroke-dasharray="6,4" stroke-width="1.8"/>')
    out.append('<text x="586" y="112" font-size="13" font-weight="700" fill="#3730A3">PHASE 2 (LIVE) — ZERO-KNOWLEDGE E2EE CROSS-DEVICE SYNC</text>')

    out.append(_box(588, 130, 490, 108, "1. Sync Account Registration & Login (GUI & TUI)", [
        "POST /v1/auth/register and /v1/auth/login use username + password",
        "PBKDF2-HMAC-SHA256 password hashes; expiring bearer tokens",
        "The separate sync passphrase never leaves the client"
    ], stroke="#4F46E5", hdr_fill="#4338CA"))

    out.append(_box(588, 260, 490, 122, "2. Client-Side Encryption Engine (Zero-Knowledge Boundary)", [
        "Sync passphrase stays local -> PBKDF2-HMAC-SHA256 (210,000 rounds)",
        "Every conversation & non-secret config serialized JSON -> AES-256-GCM",
        "Random 96-bit nonce + AAD(user_id, record_id, version) bound per record",
        "Conflict resolution: Lamport timestamp + branch creation (is_branch = 1)"
    ], stroke="#7C3AED", hdr_fill="#5B21B6"))

    out.append(_box(588, 404, 490, 156, "3. Encrypted Sync Store (users & sync_records)", [
        "GET  /v1/sync/pull?since_ts=N  |  POST /v1/sync/push (optimistic cursor)",
        "Cloud receives ONLY ciphertext_b64, nonce_b64, lamport_ts, deleted flag",
        "UUIDv7 stable sync_id maps across Linux, Windows, and macOS devices",
        "Zero server ability to decrypt prompts, responses, or workspace context"
    ], stroke="#4338CA", hdr_fill="#312E81"))

    out.append('<line x1="833" y1="238" x2="833" y2="258" stroke="#4F46E5" stroke-width="2" marker-end="url(#arrow)"/>')
    out.append('<line x1="833" y1="382" x2="833" y2="402" stroke="#7C3AED" stroke-width="2" marker-end="url(#arrow)"/>')

    out.append('<text x="24" y="604" font-size="11" fill="#475569">Shared Asset: docs/assets/cloud-telemetry-sync.svg | Telemetry DB operates completely isolated from optional Phase 2 E2EE Sync tables.</text>')
    out.append("</svg>")
    return "\n".join(out)


def gen_security_boundaries_svg() -> str:
    w, h = 1120, 560
    out = _svg_header(
        w, h,
        "HyprPilot Security Architecture & Trust Boundaries",
        "Defense-in-depth across local IPC ownership, 3-tier Agent execution guardrails, outbound sanitization, and telemetry isolation",
    )

    zones = [
        (28, 326, "#EEF2FF", "#4F46E5", "TB-1: USER & FRONTEND ZONE", [
            ("Single-User Ownership", "IPC socket / Named Pipe scoped to current OS user"),
            ("Secret Masking", "API keys & SSH passwords masked in UI; SSH askpass in RAM only"),
            ("HTML / Export Safety", "pulldown_cmark + raw HTML & unsafe URL stripping"),
            ("Preview Bounds", "2 MiB text cap; no untrusted auto-eval in TUI/Preview"),
        ]),
        (386, 348, "#FFF1F2", "#E11D48", "TB-2: DAEMON & AGENT SANDBOX GATE", [
            ("Tier 1: Hard-Blocked", "rm -rf /, mkfs, dd of=/dev/*, fork bombs, shutdown — NEVER run"),
            ("Tier 2: Auto-Allow", "Read-only analyze_dir, read_file, diff_files, web_search, new file"),
            ("Tier 3: Interactive Approval", "Mutating/delete/sudo/remote cmds require GUI/TUI user Approve"),
            ("Timeout & Loop Watchdogs", "30s command timeout, 24 KiB cap, 2-repeat loop breaker"),
        ]),
        (766, 326, "#ECFDF5", "#059669", "TB-3: EXTERNAL & CLOUD BOUNDARY", [
            ("LLM Providers (HTTPS)", "Only selected chat messages + explicit Smart OS header sent"),
            ("Telemetry Allowlist", "Events/dims strictly checked in client & server schema.rs"),
            ("Rate Limit & Token", "In-memory IP rate limit; Bearer HYPRPILOT_ADMIN_TOKEN for /admin"),
            ("Phase 2 Zero-Knowledge", "PBKDF2-HMAC-SHA256 + AES-256-GCM before upload; server never sees plaintext"),
        ]),
    ]

    for x, zw, bg, stroke, title, items in zones:
        out.append(f'<rect x="{x}" y="90" width="{zw}" height="422" rx="10" fill="{bg}" stroke="{stroke}" stroke-width="2"/>')
        out.append(f'<text x="{x + 14}" y="114" font-size="12" font-weight="700" fill="{stroke}">{_esc(title)}</text>')
        iy = 132
        for it_t, it_d in items:
            out.append(f'<rect x="{x + 14}" y="{iy}" width="{zw - 28}" height="82" rx="7" fill="#FFFFFF" stroke="#CBD5E1" stroke-width="1.3"/>')
            out.append(f'<text x="{x + 24}" y="{iy + 24}" font-size="11.5" font-weight="700" fill="#0F172A">{_esc(it_t)}</text>')
            out.append(f'<text x="{x + 24}" y="{iy + 44}" font-size="10.2" fill="#475569">{_esc(it_d[:49])}</text>')
            if len(it_d) > 49:
                out.append(f'<text x="{x + 24}" y="{iy + 61}" font-size="10.2" fill="#475569">{_esc(it_d[49:])}</text>')
            iy += 94

    # Boundary shields
    out.append('<line x1="370" y1="90" x2="370" y2="512" stroke="#E11D48" stroke-width="2.5" stroke-dasharray="7,5"/>')
    out.append('<rect x="330" y="280" width="80" height="24" rx="12" fill="#E11D48"/>')
    out.append('<text x="370" y="296" text-anchor="middle" font-size="10" font-weight="700" fill="#FFFFFF">BUILD_ID</text>')

    out.append('<line x1="750" y1="90" x2="750" y2="512" stroke="#059669" stroke-width="2.5" stroke-dasharray="7,5"/>')
    out.append('<rect x="708" y="280" width="84" height="24" rx="12" fill="#059669"/>')
    out.append('<text x="750" y="296" text-anchor="middle" font-size="10" font-weight="700" fill="#FFFFFF">TLS / PII GATE</text>')

    out.append('<text x="24" y="540" font-size="11" fill="#475569">Shared Asset: docs/assets/security-trust-boundaries.svg | Every mutating shell call requires affirmative human approval across TB-1/TB-2.</text>')
    out.append("</svg>")
    return "\n".join(out)


def gen_release_timeline_svg(version: str, release_count: int) -> str:
    w, h = 1120, 560
    out = _svg_header(
        w, h,
        f"HyprPilot Release Evolution Roadmap (v0.1.0 -> v{version})",
        "Progression from an Arch Linux / Hyprland chat launcher into a cross-platform Agent, Web, Preview & Cloud Telemetry ecosystem",
    )

    eras = [
        ("v0.1.0 - v0.4.1", "Era 1: Foundation", "2026-11-28..29", "#4F46E5", [
            "GTK4 shell + Hyprland hotkeys",
            "Streaming AI pane & SQLite WAL",
            "Ratatui TUI + terminal preview",
            "Multi-monitor geometry clamping",
        ]),
        ("v0.5.0 - v0.7.0", "Era 2: Daemon & Docs", "2026-11-29..12-10", "#0D9488", [
            "Shared hyprpilotd IPC daemon",
            "Concurrent chats + token stats",
            "BUILD_ID self-healing protocol",
            "Rustdoc manual & code graphs",
        ]),
        ("v0.8.0 - v0.12.2", "Era 3: UI Redesign & UX", "2026-12-10", "#0284C7", [
            "TUI & GTK4 cohesive redesign",
            "GUI shortcuts + Export/Branch",
            "Multimodal images & themes",
            "In-app GitHub self-updater",
        ]),
        ("v0.13.0 - v0.18.0", "Era 4: Cross-Platform", "2026-12-10..11", "#D97706", [
            "Windows Named Pipe & WinUI/GTK",
            "macOS WKWebView & Homebrew",
            "Animated installers + WinGet/AUR",
            "In-app bug reporter & guides",
        ]),
        ("v0.19.0 - v0.22.0", "Era 5: Agent & Web Tools", "2026-12-11..12", "#E11D48", [
            "3-Tier System & SSH Agent Mode",
            "Structured command output cards",
            "Web search + Open-Meteo weather",
            "Smart OS/env context + UI polish",
        ]),
        (f"v0.23.0 - v{version}", "Era 6: Cloud & Architecture", "2026-12-12", "#7C3AED", [
            "Rust Axum telemetry server",
            "Issue #6 analyze_dir & watchdogs",
            "Ctrl+F, search paging, zoom, D&D",
            "Word Design/HLD/LLD + Release Atlas",
        ]),
    ]

    # Timeline spine
    out.append('<line x1="60" y1="138" x2="1060" y2="138" stroke="#334155" stroke-width="4" stroke-linecap="round"/>')
    bw = 160
    gap = 14
    start_x = 46
    for idx, (ver_rng, title, dates, col, bullets) in enumerate(eras):
        x = start_x + idx * (bw + gap)
        cx = x + bw // 2
        out.append(f'<circle cx="{cx}" cy="138" r="11" fill="{col}" stroke="#FFFFFF" stroke-width="3"/>')
        out.append(f'<text x="{cx}" y="114" text-anchor="middle" font-size="11" font-weight="700" fill="{col}">{_esc(ver_rng)}</text>')
        out.append(f'<line x1="{cx}" y1="149" x2="{cx}" y2="178" stroke="{col}" stroke-width="2"/>')

        out.append(f'<rect x="{x}" y="178" width="{bw}" height="320" rx="9" fill="#FFFFFF" stroke="{col}" stroke-width="1.8"/>')
        out.append(f'<rect x="{x}" y="178" width="{bw}" height="46" rx="9" fill="{col}"/>')
        out.append(f'<rect x="{x}" y="210" width="{bw}" height="14" fill="{col}"/>')
        out.append(f'<text x="{cx}" y="198" text-anchor="middle" font-size="11.2" font-weight="700" fill="#FFFFFF">{_esc(title)}</text>')
        out.append(f'<text x="{cx}" y="215" text-anchor="middle" font-size="9.5" fill="#E2E8F0">{_esc(dates)}</text>')

        by = 248
        for b in bullets:
            out.append(f'<circle cx="{x + 12}" cy="{by - 4}" r="2.8" fill="{col}"/>')
            # wrap short bullets cleanly
            words = b.split()
            l1, l2 = "", ""
            for wd in words:
                if len(l1) + len(wd) + 1 <= 20:
                    l1 = (l1 + " " + wd).strip()
                else:
                    l2 = (l2 + " " + wd).strip()
            out.append(f'<text x="{x + 20}" y="{by}" font-size="10.2" fill="#1E293B">{_esc(l1)}</text>')
            if l2:
                out.append(f'<text x="{x + 20}" y="{by + 14}" font-size="10.2" fill="#475569">{_esc(l2)}</text>')
                by += 44
            else:
                by += 32

    out.append(f'<text x="24" y="538" font-size="11" fill="#475569">Shared Asset: docs/assets/release-evolution-timeline.svg | {release_count} tagged releases shipped across 6 focused engineering eras.</text>')
    out.append("</svg>")
    return "\n".join(out)


def gen_release_metrics_chart_svg(releases: List[ChangelogRelease]) -> str:
    """Generate a data-driven stacked bar chart + cumulative curve from parsed CHANGELOG.md releases."""
    ordered = list(reversed(releases))  # oldest -> newest
    n = len(ordered)
    w, h = 1120, 560
    out = _svg_header(
        w, h,
        f"Data-Driven Release Change Distribution ({n} Releases: v{ordered[0].version} -> v{ordered[-1].version})",
        "Parsed live from CHANGELOG.md: Added, Changed, and Fixed/Security item counts per release with cumulative feature velocity curve",
    )

    pad_l, pad_r, pad_t, pad_b = 64, 72, 118, 92
    plot_w = w - pad_l - pad_r
    plot_h = h - pad_t - pad_b

    max_items = max([r.total_items for r in ordered] + [1])
    y_max = ((max_items + 3) // 4) * 4
    cum_vals: List[int] = []
    acc = 0
    for r in ordered:
        acc += r.total_items
        cum_vals.append(acc)
    cum_max = max(cum_vals + [1])

    # Grid & axes
    for tick_i in range(5):
        val = (y_max * tick_i) // 4
        yy = pad_t + plot_h - int(plot_h * (val / y_max))
        out.append(f'<line x1="{pad_l}" y1="{yy}" x2="{pad_l + plot_w}" y2="{yy}" stroke="#E2E8F0" stroke-width="1"/>')
        out.append(f'<text x="{pad_l - 10}" y="{yy + 4}" text-anchor="end" font-size="10.5" fill="#475569">{val}</text>')
        c_val = int(round(cum_max * tick_i / 4))
        out.append(f'<text x="{pad_l + plot_w + 10}" y="{yy + 4}" text-anchor="start" font-size="10.5" fill="#7C3AED">{c_val}</text>')

    out.append(f'<text x="{pad_l - 42}" y="{pad_t + plot_h // 2}" transform="rotate(-90 {pad_l - 42},{pad_t + plot_h // 2})" text-anchor="middle" font-size="11" font-weight="700" fill="#1E293B">Items per Release</text>')
    out.append(f'<text x="{pad_l + plot_w + 48}" y="{pad_t + plot_h // 2}" transform="rotate(90 {pad_l + plot_w + 48},{pad_t + plot_h // 2})" text-anchor="middle" font-size="11" font-weight="700" fill="#7C3AED">Cumulative Items</text>')

    step = plot_w / max(n, 1)
    bar_w = max(10.0, step * 0.62)

    poly_pts: List[str] = []
    for idx, r in enumerate(ordered):
        bx = pad_l + idx * step + (step - bar_w) / 2.0
        cx = pad_l + idx * step + step / 2.0

        # Stacked order bottom->top: Fixed/Sec (emerald), Changed (amber), Added (indigo)
        segments = [
            (r.fixed_count, "#059669"),
            (r.changed_count, "#D97706"),
            (r.added_count, "#4F46E5"),
        ]
        cur_y = float(pad_t + plot_h)
        for cnt, col in segments:
            if cnt <= 0:
                continue
            sh = (cnt / y_max) * plot_h
            cur_y -= sh
            out.append(f'<rect x="{bx:.1f}" y="{cur_y:.1f}" width="{bar_w:.1f}" height="{sh:.1f}" rx="2" fill="{col}"/>')

        # Cumulative point
        cy = pad_t + plot_h - (cum_vals[idx] / cum_max) * plot_h
        poly_pts.append(f"{cx:.1f},{cy:.1f}")

        # Angled x labels every release (rotated -45 deg cleanly fits 35 items across 984px = 28px/col)
        out.append(f'<text x="{cx:.1f}" y="{pad_t + plot_h + 14}" transform="rotate(-48 {cx:.1f},{pad_t + plot_h + 14})" text-anchor="end" font-size="9.5" fill="#334155">v{_esc(r.version)}</text>')

    # Draw cumulative curve on top
    out.append(f'<polyline fill="none" stroke="#7C3AED" stroke-width="2.6" points="{" ".join(poly_pts)}"/>')
    for pt in poly_pts:
        px, py = pt.split(",")
        out.append(f'<circle cx="{px}" cy="{py}" r="3.2" fill="#7C3AED" stroke="#FFFFFF" stroke-width="1"/>')

    out.append(f'<line x1="{pad_l}" y1="{pad_t + plot_h}" x2="{pad_l + plot_w}" y2="{pad_t + plot_h}" stroke="#475569" stroke-width="1.5"/>')

    # Legend
    lx = pad_l
    ly = 88
    legend = [
        ("Added Features", "#4F46E5"),
        ("Changed / Enhanced", "#D97706"),
        ("Fixed / Security", "#059669"),
        (f"Cumulative Changes ({acc} total)", "#7C3AED"),
    ]
    for lbl, col in legend:
        out.append(f'<rect x="{lx}" y="{ly}" width="12" height="12" rx="2" fill="{col}"/>')
        out.append(f'<text x="{lx + 18}" y="{ly + 10}" font-size="11" font-weight="600" fill="#1E293B">{_esc(lbl)}</text>')
        lx += len(lbl) * 6.5 + 42

    out.append('<text x="24" y="544" font-size="11" fill="#475569">Shared Asset: docs/assets/release-metrics-chart.svg | Regenerated directly from CHANGELOG.md headings &amp; bullet items.</text>')
    out.append("</svg>")
    return "\n".join(out)


# ---------------------------------------------------------------------------
# Pure-Python OOXML Word (.docx) Builder
# ---------------------------------------------------------------------------

def _xml_clean(text: str) -> str:
    """Strip XML 1.0 illegal control characters and XML-escape."""
    cleaned = "".join(ch for ch in str(text) if ch in "\t\n\r" or ord(ch) >= 0x20)
    return html.escape(cleaned, quote=False)


def _xml_attr(text: str) -> str:
    cleaned = "".join(ch for ch in str(text) if ch in "\t\n\r" or ord(ch) >= 0x20)
    return html.escape(cleaned, quote=True)


def _inline_runs(text: str, base_sz: int = 21, base_color: str = "1E293B") -> str:
    """Convert inline **bold** and `code` spans inside prose into w:r elements."""
    tokens = re.split(r"(\*\*[^*]+\*\*|`[^`]+`)", text)
    out: List[str] = []
    for tok in tokens:
        if not tok:
            continue
        if tok.startswith("**") and tok.endswith("**") and len(tok) > 4:
            inner = _xml_clean(tok[2:-2])
            out.append(
                f'<w:r><w:rPr><w:b/><w:color w:val="{base_color}"/><w:sz w:val="{base_sz}"/></w:rPr>'
                f'<w:t xml:space="preserve">{inner}</w:t></w:r>'
            )
        elif tok.startswith("`") and tok.endswith("`") and len(tok) > 2:
            inner = _xml_clean(tok[1:-1])
            out.append(
                f'<w:r><w:rPr><w:rFonts w:ascii="DejaVu Sans Mono" w:hAnsi="DejaVu Sans Mono" w:cs="DejaVu Sans Mono"/>'
                f'<w:color w:val="3730A3"/><w:shd w:val="clear" w:color="auto" w:fill="F1F5F9"/>'
                f'<w:sz w:val="{max(18, base_sz - 2)}"/></w:rPr>'
                f'<w:t xml:space="preserve">{inner}</w:t></w:r>'
            )
        else:
            inner = _xml_clean(tok)
            out.append(
                f'<w:r><w:rPr><w:color w:val="{base_color}"/><w:sz w:val="{base_sz}"/></w:rPr>'
                f'<w:t xml:space="preserve">{inner}</w:t></w:r>'
            )
    return "".join(out)


def _png_dimensions(png_bytes: bytes) -> Tuple[int, int]:
    if len(png_bytes) < 24 or png_bytes[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("Invalid PNG image header")
    return struct.unpack(">II", png_bytes[16:24])


class DocxBuilder:
    def __init__(self, doc_title: str, doc_code: str, version: str):
        self.doc_title = doc_title
        self.doc_code = doc_code
        self.version = version
        self.body_parts: List[str] = []
        self.images: List[Tuple[str, bytes, int, int]] = []  # (filename, bytes, cx_emu, cy_emu)
        self.next_docpr_id = 1

    def add_cover(self, subtitle: str, doc_type: str, spec_meta: Dict[str, str]) -> None:
        self.body_parts.append(
            f'<w:tbl><w:tblPr><w:tblW w:w="9360" w:type="dxa"/>'
            f'<w:tblBorders><w:top w:val="none"/><w:left w:val="single" w:sz="36" w:color="4F46E5"/>'
            f'<w:bottom w:val="none"/><w:right w:val="none"/></w:tblBorders></w:tblPr>'
            f'<w:tblGrid><w:gridCol w:w="9360"/></w:tblGrid>'
            f'<w:tr><w:tc><w:tcPr><w:tcW w:w="9360" w:type="dxa"/>'
            f'<w:shd w:val="clear" w:color="auto" w:fill="0F172A"/>'
            f'<w:tcMar><w:top w:w="360" w:type="dxa"/><w:bottom w:w="360" w:type="dxa"/>'
            f'<w:left w:w="320" w:type="dxa"/><w:right w:w="280" w:type="dxa"/></w:tcMar></w:tcPr>'
            f'<w:p><w:pPr><w:spacing w:after="100"/></w:pPr>'
            f'<w:r><w:rPr><w:b/><w:color w:val="818CF8"/><w:sz w:val="22"/></w:rPr>'
            f'<w:t>{_xml_clean(doc_type.upper())}  |  {_xml_clean(self.doc_code)}</w:t></w:r></w:p>'
            f'<w:p><w:pPr><w:spacing w:after="140"/></w:pPr>'
            f'<w:r><w:rPr><w:b/><w:color w:val="FFFFFF"/><w:sz w:val="48"/></w:rPr>'
            f'<w:t>{_xml_clean(self.doc_title)}</w:t></w:r></w:p>'
            f'<w:p><w:pPr><w:spacing w:after="40"/></w:pPr>'
            f'<w:r><w:rPr><w:color w:val="CBD5E1"/><w:sz w:val="24"/></w:rPr>'
            f'<w:t>{_xml_clean(subtitle)}</w:t></w:r></w:p>'
            f'</w:tc></w:tr></w:tbl>'
        )
        self.add_spacer(240)
        rows = [
            ["Product / Suite", f"{spec_meta['product']} (`{spec_meta['app_id']}` / `{spec_meta['tui_app_id']}`)"],
            ["Document ID & Release", f"{self.doc_code} — v{self.version} (Status: Approved Baseline)"],
            ["Effective Date", dt.date.today().isoformat()],
            ["Engineering Authors", spec_meta["author"]],
            ["Toolchain Baseline", f"Rust Edition {spec_meta['edition']} (MSRV {spec_meta['msrv']}) | Python OOXML Spec Generator"],
            ["Source Repository", spec_meta["repository"]],
            ["License", f"{spec_meta['license']} License"],
        ]
        self.add_table(["Document Control Attribute", "Specification Value"], rows, col_widths=[3000, 6360])
        self.add_spacer(180)
        self.add_callout(
            "Reproducibility Notice",
            "This document is deterministically generated from `docs/design/architecture_spec.json`, `Cargo.toml`, and `CHANGELOG.md` via `scripts/gen_design_docs.py`. Update the single-source spec and re-run the generator after architectural changes.",
        )
        self.add_page_break()

    def add_spacer(self, twips: int = 120) -> None:
        self.body_parts.append(f'<w:p><w:pPr><w:spacing w:after="{twips}"/></w:pPr></w:p>')

    def add_page_break(self) -> None:
        self.body_parts.append('<w:p><w:r><w:br w:type="page"/></w:r></w:p>')

    def add_h1(self, text: str) -> None:
        self.body_parts.append(
            f'<w:p><w:pPr><w:pStyle w:val="Heading1"/><w:keepNext/>'
            f'<w:pBdr><w:bottom w:val="single" w:sz="12" w:space="4" w:color="4F46E5"/></w:pBdr>'
            f'<w:spacing w:before="280" w:after="120"/></w:pPr>'
            f'<w:r><w:t>{_xml_clean(text)}</w:t></w:r></w:p>'
        )

    def add_h2(self, text: str) -> None:
        self.body_parts.append(
            f'<w:p><w:pPr><w:pStyle w:val="Heading2"/><w:keepNext/>'
            f'<w:spacing w:before="200" w:after="80"/></w:pPr>'
            f'<w:r><w:t>{_xml_clean(text)}</w:t></w:r></w:p>'
        )

    def add_h3(self, text: str) -> None:
        self.body_parts.append(
            f'<w:p><w:pPr><w:pStyle w:val="Heading3"/><w:keepNext/>'
            f'<w:spacing w:before="140" w:after="60"/></w:pPr>'
            f'<w:r><w:t>{_xml_clean(text)}</w:t></w:r></w:p>'
        )

    def add_para(self, text: str, after: int = 110) -> None:
        self.body_parts.append(
            f'<w:p><w:pPr><w:spacing w:line="276" w:lineRule="auto" w:after="{after}"/></w:pPr>'
            f'{_inline_runs(text)}</w:p>'
        )

    def add_bullets(self, items: List[str]) -> None:
        for item in items:
            self.body_parts.append(
                f'<w:p><w:pPr><w:ind w:left="360" w:hanging="220"/>'
                f'<w:spacing w:line="260" w:lineRule="auto" w:after="70"/></w:pPr>'
                f'<w:r><w:rPr><w:b/><w:color w:val="4F46E5"/><w:sz w:val="21"/></w:rPr>'
                f'<w:t xml:space="preserve">•  </w:t></w:r>'
                f'{_inline_runs(item)}</w:p>'
            )

    def add_callout(self, title: str, body: str, fill: str = "EEF2FF", border: str = "4F46E5") -> None:
        self.body_parts.append(
            f'<w:tbl><w:tblPr><w:tblW w:w="9360" w:type="dxa"/>'
            f'<w:tblBorders><w:top w:val="none"/><w:bottom w:val="none"/><w:right w:val="none"/>'
            f'<w:left w:val="single" w:sz="24" w:color="{border}"/></w:tblBorders></w:tblPr>'
            f'<w:tblGrid><w:gridCol w:w="9360"/></w:tblGrid>'
            f'<w:tr><w:tc><w:tcPr><w:tcW w:w="9360" w:type="dxa"/>'
            f'<w:shd w:val="clear" w:color="auto" w:fill="{fill}"/>'
            f'<w:tcMar><w:top w:w="120" w:type="dxa"/><w:bottom w:w="120" w:type="dxa"/>'
            f'<w:left w:w="180" w:type="dxa"/><w:right w:w="160" w:type="dxa"/></w:tcMar></w:tcPr>'
            f'<w:p><w:pPr><w:spacing w:after="50"/></w:pPr>'
            f'<w:r><w:rPr><w:b/><w:color w:val="1E293B"/><w:sz w:val="21"/></w:rPr>'
            f'<w:t>{_xml_clean(title)}</w:t></w:r></w:p>'
            f'<w:p><w:pPr><w:spacing w:after="0"/></w:pPr>{_inline_runs(body, base_sz=20)}</w:p>'
            f'</w:tc></w:tr></w:tbl>'
        )
        self.add_spacer(100)

    def add_code_block(self, title: str, code: str) -> None:
        lines = code.splitlines() or [""]
        paras = [
            f'<w:p><w:pPr><w:spacing w:after="60"/></w:pPr>'
            f'<w:r><w:rPr><w:b/><w:color w:val="475569"/><w:sz w:val="17"/></w:rPr>'
            f'<w:t>{_xml_clean(title)}</w:t></w:r></w:p>'
        ]
        for idx, ln in enumerate(lines):
            after = "0" if idx == len(lines) - 1 else "20"
            paras.append(
                f'<w:p><w:pPr><w:spacing w:line="220" w:lineRule="auto" w:after="{after}"/></w:pPr>'
                f'<w:r><w:rPr><w:rFonts w:ascii="DejaVu Sans Mono" w:hAnsi="DejaVu Sans Mono" w:cs="DejaVu Sans Mono"/>'
                f'<w:color w:val="0F172A"/><w:sz w:val="17"/></w:rPr>'
                f'<w:t xml:space="preserve">{_xml_clean(ln)}</w:t></w:r></w:p>'
            )
        self.body_parts.append(
            f'<w:tbl><w:tblPr><w:tblW w:w="9360" w:type="dxa"/>'
            f'<w:tblBorders>'
            f'<w:top w:val="single" w:sz="4" w:color="CBD5E1"/>'
            f'<w:bottom w:val="single" w:sz="4" w:color="CBD5E1"/>'
            f'<w:left w:val="single" w:sz="16" w:color="64748B"/>'
            f'<w:right w:val="single" w:sz="4" w:color="CBD5E1"/>'
            f'</w:tblBorders></w:tblPr>'
            f'<w:tblGrid><w:gridCol w:w="9360"/></w:tblGrid>'
            f'<w:tr><w:tc><w:tcPr><w:tcW w:w="9360" w:type="dxa"/>'
            f'<w:shd w:val="clear" w:color="auto" w:fill="F1F5F9"/>'
            f'<w:tcMar><w:top w:w="100" w:type="dxa"/><w:bottom w:w="100" w:type="dxa"/>'
            f'<w:left w:w="160" w:type="dxa"/><w:right w:w="140" w:type="dxa"/></w:tcMar></w:tcPr>'
            + "".join(paras)
            + "</w:tc></w:tr></w:tbl>"
        )
        self.add_spacer(100)

    def add_table(self, headers: List[str], rows: List[List[str]], col_widths: Optional[List[int]] = None) -> None:
        n_cols = len(headers)
        if col_widths is None:
            even = 9360 // n_cols
            col_widths = [even] * n_cols
            col_widths[-1] += 9360 - sum(col_widths)
        grid = "".join(f'<w:gridCol w:w="{cw}"/>' for cw in col_widths)

        def make_row(cells: List[str], is_hdr: bool, row_idx: int) -> str:
            fill = "1E293B" if is_hdr else ("F8FAFC" if row_idx % 2 == 1 else "FFFFFF")
            tr_pr = "<w:trPr><w:tblHeader/><w:cantSplit/></w:trPr>" if is_hdr else "<w:trPr><w:cantSplit/></w:trPr>"
            tcs = []
            for ci, cell in enumerate(cells):
                cw = col_widths[ci]
                if is_hdr:
                    content = (
                        f'<w:r><w:rPr><w:b/><w:color w:val="FFFFFF"/><w:sz w:val="19"/></w:rPr>'
                        f'<w:t>{_xml_clean(cell)}</w:t></w:r>'
                    )
                else:
                    content = _inline_runs(cell, base_sz=19, base_color="1E293B")
                tcs.append(
                    f'<w:tc><w:tcPr><w:tcW w:w="{cw}" w:type="dxa"/>'
                    f'<w:shd w:val="clear" w:color="auto" w:fill="{fill}"/>'
                    f'<w:tcMar><w:top w:w="80" w:type="dxa"/><w:bottom w:w="80" w:type="dxa"/>'
                    f'<w:left w:w="110" w:type="dxa"/><w:right w:w="110" w:type="dxa"/></w:tcMar></w:tcPr>'
                    f'<w:p><w:pPr><w:spacing w:line="240" w:lineRule="auto" w:after="0"/></w:pPr>{content}</w:p></w:tc>'
                )
            return f"<w:tr>{tr_pr}{''.join(tcs)}</w:tr>"

        xml_rows = [make_row(headers, True, 0)] + [make_row(r, False, i) for i, r in enumerate(rows)]
        self.body_parts.append(
            f'<w:tbl><w:tblPr><w:tblW w:w="9360" w:type="dxa"/>'
            f'<w:tblBorders>'
            f'<w:top w:val="single" w:sz="6" w:color="CBD5E1"/>'
            f'<w:bottom w:val="single" w:sz="8" w:color="94A3B8"/>'
            f'<w:left w:val="single" w:sz="4" w:color="CBD5E1"/>'
            f'<w:right w:val="single" w:sz="4" w:color="CBD5E1"/>'
            f'<w:insideH w:val="single" w:sz="4" w:color="E2E8F0"/>'
            f'<w:insideV w:val="single" w:sz="4" w:color="E2E8F0"/>'
            f'</w:tblBorders></w:tblPr><w:tblGrid>{grid}</w:tblGrid>'
            + "".join(xml_rows)
            + "</w:tbl>"
        )
        self.add_spacer(110)

    def add_figure(self, png_path: pathlib.Path, caption: str) -> None:
        raw = png_path.read_bytes()
        w_px, h_px = _png_dimensions(raw)
        # Fit comfortably within 6.4 in (5,850,000 EMUs) width and <= 6.2 in height
        cx = 5850000
        cy = (cx * h_px) // max(w_px, 1)
        max_cy = 5600000
        if cy > max_cy:
            cx = (max_cy * w_px) // max(h_px, 1)
            cy = max_cy
        img_idx = len(self.images) + 1
        img_name = f"image{img_idx}.png"
        rid = f"rIdImg{img_idx}"
        docpr_id = self.next_docpr_id
        self.next_docpr_id += 1
        self.images.append((img_name, raw, cx, cy))

        drawing = (
            f'<w:p><w:pPr><w:jc w:val="center"/><w:keepNext/><w:spacing w:before="120" w:after="60"/></w:pPr>'
            f'<w:r><w:drawing>'
            f'<wp:inline distT="0" distB="0" distL="0" distR="0">'
            f'<wp:extent cx="{cx}" cy="{cy}"/>'
            f'<wp:effectExtent l="0" t="0" r="0" b="0"/>'
            f'<wp:docPr id="{docpr_id}" name="{_xml_attr(img_name)}"/>'
            f'<wp:cNvGraphicFramePr><a:graphicFrameLocks xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" noChangeAspect="1"/></wp:cNvGraphicFramePr>'
            f'<a:graphic xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
            f'<a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture">'
            f'<pic:pic xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture">'
            f'<pic:nvPicPr><pic:cNvPr id="0" name="{_xml_attr(img_name)}"/><pic:cNvPicPr/></pic:nvPicPr>'
            f'<pic:blipFill><a:blip r:embed="{rid}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>'
            f'<pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm>'
            f'<a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr>'
            f'</pic:pic></a:graphicData></a:graphic>'
            f'</wp:inline></w:drawing></w:r></w:p>'
        )
        cap = (
            f'<w:p><w:pPr><w:jc w:val="center"/><w:spacing w:after="140"/></w:pPr>'
            f'<w:r><w:rPr><w:i/><w:color w:val="475569"/><w:sz w:val="18"/></w:rPr>'
            f'<w:t>{_xml_clean(caption)}</w:t></w:r></w:p>'
        )
        self.body_parts.append(drawing + cap)

    def write(self, out_path: pathlib.Path) -> None:
        out_path.parent.mkdir(parents=True, exist_ok=True)
        content_types = (
            '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
            '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
            '<Default Extension="xml" ContentType="application/xml"/>'
            '<Default Extension="png" ContentType="image/png"/>'
            '<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>'
            '<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>'
            '<Override PartName="/word/header1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml"/>'
            '<Override PartName="/word/footer1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml"/>'
            '</Types>'
        )
        root_rels = (
            '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
            '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>'
            '</Relationships>'
        )
        doc_rels_list = [
            '<Relationship Id="rIdStyles" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>',
            '<Relationship Id="rIdHdr" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/header" Target="header1.xml"/>',
            '<Relationship Id="rIdFtr" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer" Target="footer1.xml"/>',
        ]
        for idx, (img_name, _, _, _) in enumerate(self.images, start=1):
            doc_rels_list.append(
                f'<Relationship Id="rIdImg{idx}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/{img_name}"/>'
            )
        doc_rels = (
            '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
            + "".join(doc_rels_list)
            + "</Relationships>"
        )
        styles_xml = (
            '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">'
            '<w:docDefaults><w:rPrDefault><w:rPr>'
            '<w:rFonts w:ascii="Liberation Sans" w:hAnsi="Liberation Sans" w:cs="Liberation Sans"/>'
            '<w:color w:val="1E293B"/><w:sz w:val="21"/>'
            '</w:rPr></w:rPrDefault></w:docDefaults>'
            '<w:style w:type="paragraph" w:default="1" w:styleId="Normal">'
            '<w:name w:val="Normal"/></w:style>'
            '<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/>'
            '<w:rPr><w:b/><w:color w:val="0F172A"/><w:sz w:val="32"/></w:rPr></w:style>'
            '<w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:basedOn w:val="Normal"/>'
            '<w:rPr><w:b/><w:color w:val="3730A3"/><w:sz w:val="26"/></w:rPr></w:style>'
            '<w:style w:type="paragraph" w:styleId="Heading3"><w:name w:val="heading 3"/><w:basedOn w:val="Normal"/>'
            '<w:rPr><w:b/><w:color w:val="0F766E"/><w:sz w:val="22"/></w:rPr></w:style>'
            '</w:styles>'
        )
        header_xml = (
            '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<w:hdr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">'
            '<w:p><w:pPr><w:pBdr><w:bottom w:val="single" w:sz="4" w:space="3" w:color="CBD5E1"/></w:pBdr></w:pPr>'
            f'<w:r><w:rPr><w:color w:val="64748B"/><w:sz w:val="16"/></w:rPr>'
            f'<w:t>{_xml_clean(self.doc_title)}  |  {_xml_clean(self.doc_code)}  |  v{_xml_clean(self.version)}</w:t></w:r></w:p>'
            '</w:hdr>'
        )
        footer_xml = (
            '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<w:ftr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">'
            '<w:p><w:pPr><w:jc w:val="right"/>'
            '<w:pBdr><w:top w:val="single" w:sz="4" w:space="3" w:color="CBD5E1"/></w:pBdr></w:pPr>'
            '<w:r><w:rPr><w:color w:val="64748B"/><w:sz w:val="16"/></w:rPr>'
            '<w:t xml:space="preserve">HyprPilot Engineering Documentation   |   Page </w:t></w:r>'
            '<w:r><w:rPr><w:color w:val="64748B"/><w:sz w:val="16"/></w:rPr><w:fldChar w:fldCharType="begin"/></w:r>'
            '<w:r><w:instrText xml:space="preserve"> PAGE </w:instrText></w:r>'
            '<w:r><w:fldChar w:fldCharType="separate"/></w:r>'
            '<w:r><w:rPr><w:color w:val="64748B"/><w:sz w:val="16"/></w:rPr><w:t>1</w:t></w:r>'
            '<w:r><w:fldChar w:fldCharType="end"/></w:r>'
            '<w:r><w:rPr><w:color w:val="64748B"/><w:sz w:val="16"/></w:rPr><w:t xml:space="preserve"> of </w:t></w:r>'
            '<w:r><w:rPr><w:color w:val="64748B"/><w:sz w:val="16"/></w:rPr><w:fldChar w:fldCharType="begin"/></w:r>'
            '<w:r><w:instrText xml:space="preserve"> NUMPAGES </w:instrText></w:r>'
            '<w:r><w:fldChar w:fldCharType="separate"/></w:r>'
            '<w:r><w:rPr><w:color w:val="64748B"/><w:sz w:val="16"/></w:rPr><w:t>1</w:t></w:r>'
            '<w:r><w:fldChar w:fldCharType="end"/></w:r>'
            '</w:p></w:ftr>'
        )
        document_xml = (
            '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" '
            'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" '
            'xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing">'
            '<w:body>'
            + "".join(self.body_parts)
            + '<w:sectPr>'
            '<w:headerReference w:type="default" r:id="rIdHdr"/>'
            '<w:footerReference w:type="default" r:id="rIdFtr"/>'
            '<w:pgSz w:w="12240" w:h="15840"/>'
            '<w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="720" w:footer="720" w:gutter="0"/>'
            '</w:sectPr></w:body></w:document>'
        )

        with zipfile.ZipFile(out_path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
            def write_entry(name: str, data: str | bytes) -> None:
                info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
                info.compress_type = zipfile.ZIP_DEFLATED
                info.create_system = 3
                info.external_attr = 0o100644 << 16
                zf.writestr(info, data)

            write_entry("[Content_Types].xml", content_types)
            write_entry("_rels/.rels", root_rels)
            write_entry("word/_rels/document.xml.rels", doc_rels)
            write_entry("word/styles.xml", styles_xml)
            write_entry("word/header1.xml", header_xml)
            write_entry("word/footer1.xml", footer_xml)
            write_entry("word/document.xml", document_xml)
            for img_name, img_bytes, _, _ in self.images:
                write_entry(f"word/media/{img_name}", img_bytes)


# ---------------------------------------------------------------------------
# Document Assemblers (Design Doc, HLD, LLD)
# ---------------------------------------------------------------------------

def _populate_nfrs_and_adrs(doc: DocxBuilder, spec: dict) -> None:
    doc.add_h2("Non-Functional Requirements & Quality Targets")
    nfr_rows = [[n["id"], n["category"], n["target"], n["mechanism"]] for n in spec["nfrs"]]
    doc.add_table(["ID", "Category", "Target SLA / Bounds", "Enforcement Mechanism"], nfr_rows, [900, 1900, 2900, 3660])

    doc.add_h2("Architectural Decision Records (ADRs)")
    adr_rows = [[a["id"], a["title"], a["status"], a["decision"]] for a in spec["adrs"]]
    doc.add_table(["ADR", "Decision Topic", "Status", "Accepted Approach"], adr_rows, [950, 2300, 1050, 5060])


def build_design_document(
    spec: dict, metrics: dict, releases: List[ChangelogRelease], pngs: Dict[str, pathlib.Path], version: str
) -> None:
    doc = DocxBuilder("HyprPilot Master Software Design Document", "SDD-HYPRPILOT-001", version)
    doc.add_cover(
        "Complete End-to-End Architecture across Dual Desktop Frontends, Shared Session Daemon, System-Interactive Agent, Preview Engine, and Cloud Telemetry",
        "Software Design Document (SDD)",
        spec["meta"],
    )

    doc.add_h1("1. Executive Overview & Scope")
    doc.add_para(
        f"**HyprPilot v{version}** is a dual-frontend, cross-platform AI workstation written cleanly in Rust. It pairs a GPU-accelerated GTK4/Libadwaita GUI (`hyprpilot`) and an instantaneous Ratatui terminal UI (`hyprpilot-tui`) behind a unified single-user background session daemon (`hyprpilotd`), ensuring zero duplicated state, uninterrupted background streaming, and sub-100ms hotkey toggle invocation (`hyprpilot-toggle`)."
    )
    doc.add_bullets([
        f"**Codebase Scale (Live Metrics)**: **{metrics['src_files']}** desktop source files (**{metrics['src_lines']:,}** LOC), **{metrics['server_files']}** cloud telemetry server files (**{metrics['server_lines']:,}** LOC), and **{metrics['test_files']}** integration suites across **{len(releases)}** shipped releases.",
        "**Three Core Pillars**: (1) Multi-provider native AI chat + live filesystem/PDF/HTML preview + embedded Web Portals; (2) Three-tier System-Interactive Agent (`CommandRisk`) + Live Web tools; (3) User-controllable privacy-first `axum` Cloud Telemetry server (`server/`) with implemented zero-knowledge Phase 2 E2EE cross-device sync.",
    ])
    doc.add_figure(pngs["system-landscape"], f"Figure 1: HyprPilot v{version} End-to-End System Context & External Integration Landscape")

    doc.add_h1("2. Architectural Principles, NFRs & Decision Records")
    _populate_nfrs_and_adrs(doc, spec)

    doc.add_h1("3. Subsystem Architecture & Cross-Platform Matrix")
    comp_rows = [[c["layer"], c["module"], c["responsibility"]] for c in spec["hld_components"]]
    doc.add_table(["Layer", "Module / Binary", "Primary Responsibilities"], comp_rows, [1900, 2600, 4860])
    doc.add_figure(pngs["hld-component-map"], "Figure 2: Layered Modular Decomposition Across Desktop Crate and Cloud Workspace")

    doc.add_h2("Cross-Platform Capability Matrix")
    plat_rows = [[p["target"], p["gui"], p["ipc"], p["hotkey"], p["packaging"]] for p in spec["platforms"]]
    doc.add_table(["OS / Desktop Target", "UI & Portal Host", "Local IPC", "Hotkey / Toggle", "Distribution"], plat_rows, [1900, 2200, 2000, 1760, 1500])

    doc.add_h1("4. IPC Runtime, Streaming & System Agent Execution")
    doc.add_para(
        "Frontends never access SQLite or call AI endpoints directly. Every operation streams over newline-delimited JSON (`DaemonCmd` -> `DaemonEvent`) anchored by a compile-time `HYPRPILOT_BUILD_ID` lockstep check."
    )
    doc.add_figure(pngs["lld-daemon-ipc-flow"], "Figure 3: Daemon Handshake, Streaming ToolTagStreamFilter Holdback, and 3-Tier Agent Loop")

    doc.add_h1("5. Security Model, Privacy & Cloud Ecosystem")
    doc.add_figure(pngs["security-trust-boundaries"], "Figure 4: Zero-Trust System Boundaries (Local IPC, CommandRisk Gate, Outbound Privacy)")
    doc.add_figure(pngs["cloud-telemetry-sync"], "Figure 5: Cloud Architecture — Phase 1 Live Telemetry Server & Phase 2 E2EE Sync Blueprint")

    doc.add_h1("6. Release Velocity & Engineering Evolution")
    doc.add_para(
        f"Across **{len(releases)}** tagged releases from `v0.1.0` ({releases[-1].date}) to `v{version}` ({releases[0].date}), HyprPilot evolved cleanly through six planned engineering eras."
    )
    doc.add_figure(pngs["release-evolution-timeline"], "Figure 6: Architectural Evolution Across Six Engineering Eras")
    doc.add_figure(pngs["release-metrics-chart"], "Figure 7: Changelog Breakdown and Cumulative Feature Delivery Curve")
    doc.add_callout(
        "Related Engineering Artifacts",
        "Consult `HyprPilot_HLD.docx` for deep component/deployment architecture and `HyprPilot_LLD.docx` for wire framing, SQL schemas, watchdogs, and module-level contracts.",
    )
    doc.write(DESIGN_DIR / "HyprPilot_Design_Document.docx")


def build_hld_document(spec: dict, metrics: dict, pngs: Dict[str, pathlib.Path], version: str) -> None:
    doc = DocxBuilder("HyprPilot High-Level Design (HLD)", "HLD-HYPRPILOT-002", version)
    doc.add_cover(
        "Component Boundaries, Deployment Topology, Cross-Platform Runtime Abstraction, Security Trust Zones, and Architectural Decision Records",
        "High-Level Design Document (HLD)",
        spec["meta"],
    )

    doc.add_h1("1. System Context & Container Topology")
    doc.add_para(
        "HyprPilot decomposes its runtime into a lightweight multi-binary process group (`hyprpilot`, `hyprpilot-tui`, `hyprpilot-toggle`, `hyprpilotd`) plus an optional self-hostable cloud analytics service (`hyprpilot-telemetry-server`). Separating presentation processes from `hyprpilotd` guarantees fast toggle wakeup and seamless multi-window synchronization."
    )
    doc.add_figure(pngs["system-landscape"], f"Figure 1: System Context & Container Boundaries (v{version})")

    doc.add_h1("2. Layered Component Architecture")
    comp_rows = [[c["layer"], c["module"], c["responsibility"]] for c in spec["hld_components"]]
    doc.add_table(["Architecture Layer", "Module / Crate Root", "High-Level Responsibility"], comp_rows, [1900, 2600, 4860])
    doc.add_figure(pngs["hld-component-map"], "Figure 2: Five-Layer Logical Architecture Map")

    doc.add_h1("3. Cross-Platform Abstraction & Packaging HLD")
    doc.add_para(
        "Platform variance is isolated cleanly inside `src/platform/` (IPC transport, URL opening, webview host selection, hotkeys, and OS keyring/paths) and `src/ui/web_portal.rs` (WebKitGTK 6.0 on Linux, WebView2 COM on Windows, native WKWebView bridge on macOS)."
    )
    plat_rows = [[p["target"], p["gui"], p["ipc"], p["preview"], p["packaging"]] for p in spec["platforms"]]
    doc.add_table(["Platform", "GUI / Portal", "IPC Transport", "Preview Engine", "Installers"], plat_rows, [1700, 2000, 1900, 2060, 1700])

    doc.add_h1("4. Cloud Server Architecture (Phase 1 Live & Phase 2 E2EE)")
    doc.add_para(
        "The `server/` crate provides the public product and documentation pages, telemetry, admin dashboard, account authentication, and encrypted sync APIs. Telemetry is enabled by default with user-controlled opt-out. Phase 2 sync uses a local passphrase with `PBKDF2-HMAC-SHA256` and client-side `AES-256-GCM` encryption; the server stores ciphertext only."
    )
    doc.add_figure(pngs["cloud-telemetry-sync"], "Figure 3: HyprPilot Cloud Phase 1 Telemetry Rollup & Phase 2 E2EE Sync Flow")
    ep_rows = [[e["method"], f"`{e['path']}`", e["auth"], e["phase"], e["purpose"]] for e in spec["cloud_endpoints"]]
    doc.add_table(["Method", "Endpoint", "Auth / Guard", "Phase", "Contract Summary"], ep_rows, [950, 2150, 1850, 1450, 2960])

    doc.add_h1("5. Security Trust Boundaries & Quality Attributes")
    doc.add_figure(pngs["security-trust-boundaries"], "Figure 4: Security Trust Boundaries & Defense-in-Depth Controls")
    _populate_nfrs_and_adrs(doc, spec)

    doc.add_para(
        f"Current repository size metrics: {metrics['src_files']} desktop Rust files ({metrics['src_lines']:,} LOC) + {metrics['server_files']} cloud server files ({metrics['server_lines']:,} LOC)."
    )
    doc.write(DESIGN_DIR / "HyprPilot_HLD.docx")


def build_lld_document(spec: dict, pngs: Dict[str, pathlib.Path], version: str) -> None:
    doc = DocxBuilder("HyprPilot Low-Level Design (LLD)", "LLD-HYPRPILOT-003", version)
    doc.add_cover(
        "Wire Protocol Framing, DaemonCmd/DaemonEvent Contracts, SQLite WAL & Cloud Rollup DDL, Agent CommandRisk Rules, and Stream Watchdogs",
        "Low-Level Design Document (LLD)",
        spec["meta"],
    )

    doc.add_h1("1. Local IPC Framing & Wire Contract (`src/daemon.rs`)")
    doc.add_para(
        "Clients connect over `LocalStream` (Unix Domain Socket on `$XDG_RUNTIME_DIR/hyprpilot.sock` / `$TMPDIR` or Windows Named Pipe `\\\\.\\pipe\\hyprpilot-<user>`). Every frame is a single UTF-8 JSON object terminated by `\\n` (NDJSON), tagged via `\"cmd\"` (`DaemonCmd`) and `\"ev\"` (`DaemonEvent`)."
    )
    doc.add_figure(pngs["lld-daemon-ipc-flow"], "Figure 1: Daemon Handshake, Streaming Pipeline & Interactive Approval Sequence")

    ipc_rows = [[g["group"], g["commands"], g["events"]] for g in spec["ipc_groups"]]
    doc.add_table(["Domain Group", "Client -> Daemon (`DaemonCmd`)", "Daemon -> Client (`DaemonEvent`)"], ipc_rows, [1800, 4100, 3460])

    doc.add_h2("BUILD_ID Self-Heal Handshake Protocol")
    doc.add_bullets([
        "At compile time, `build.rs` sets `HYPRPILOT_BUILD_ID`. On connect, `hyprpilotd` immediately pushes `DaemonEvent::Hello { build_id, replaceable }`.",
        "If `client.build_id != daemon.build_id` and `replaceable == true` (no other clients, no active streams, or `hyprpilotd` binary changed on disk), the client issues `QuitDaemon { force: false }`, waits cleanly for socket release, spawns the new daemon, and reconnects.",
        "If another live window holds an active stream (`replaceable == false`), stale termination is safely refused and the UI surfaces a clear version-mismatch banner.",
    ])

    doc.add_h1("2. Database Schemas (Desktop SQLite & Cloud Server)")
    doc.add_h2("2.1 Desktop Chat Persistence (`history.db`, `src/storage/db.rs`)")
    doc.add_code_block("DDL: Desktop SQLite WAL Schema (conversations + messages)", spec["lld_schemas"]["desktop_sqlite"])

    doc.add_h2("2.2 Cloud Telemetry Rollup Store (`server/src/db.rs`)")
    doc.add_code_block("DDL: Phase 1 Telemetry Rollup Schema", spec["lld_schemas"]["cloud_sqlite"])

    doc.add_h2("2.3 Implemented Phase 2 E2EE Sync Store")
    doc.add_code_block("DDL: Phase 2 Zero-Knowledge Sync Schema", spec["lld_schemas"]["phase2_e2ee_sync"])

    doc.add_h1("3. System-Interactive Agent & Streaming Watchdogs")
    tool_rows = [[f"`{t['tool']}`", t["risk"], t["limits"], t["purpose"]] for t in spec["agent_and_streaming"]["builtin_tools"]]
    doc.add_table(["Built-in Tool", "CommandRisk Tier", "Bounds / Timeout", "Execution Contract"], tool_rows, [2150, 1700, 1850, 3660])

    doc.add_h2("SSE Filtering, Loop Detection & Stall Recovery (`src/daemon.rs`, `src/ai/mod.rs`)")
    doc.add_bullets(spec["agent_and_streaming"]["stream_reliability"])
    doc.add_callout(
        "Actionable Error Classification (`classify_friendly_error`)",
        "HTTP 401/403 maps directly to provider API-key remediation (`Open Settings`); HTTP 404/model errors surface `Switch Model`; HTTP 429 extracts `Retry-After` headers for timed `Retry`; TLS/DNS failures preserve unsent draft state.",
    )

    doc.add_h1("4. Cloud REST & Privacy Validation Contract (`server/src/`)")
    doc.add_para(
        "The telemetry crate (`src/telemetry.rs`) enforces strict client-side schema filtering (`TELEMETRY_SCHEMA_VERSION = 1`, `MAX_RING_EVENTS = 100`, `MAX_BATCH_EVENTS = 25`) paired with independent server-side validation (`server/src/schema.rs`) rejecting unknown event keys, non-UUIDv4 `install_id`s, or unallowlisted dimensions with `HTTP 400`."
    )
    ep_rows = [[e["method"], f"`{e['path']}`", e["auth"], e["phase"], e["purpose"]] for e in spec["cloud_endpoints"]]
    doc.add_table(["HTTP", "Route", "Rate / Auth Guard", "Status", "Behavior"], ep_rows, [900, 2100, 1850, 1450, 3060])

    doc.add_para(f"Generated for HyprPilot v{version}. Re-run `python3 scripts/gen_design_docs.py` whenever IPC enums, DDL tables, or cloud endpoints evolve.")
    doc.write(DESIGN_DIR / "HyprPilot_LLD.docx")


# ---------------------------------------------------------------------------
# Static Rustdoc Manual Markdown Generators (Chapters 09 & 10)
# ---------------------------------------------------------------------------

def _rustdoc_safe(text: str) -> str:
    """Prevent rustdoc::broken_intra_doc_links and rustdoc::bare_urls outside code spans/links."""
    parts = re.split(r"(`[^`]+`|\[[^\]]+\]\([^)]+\)|<https?://[^>]+>)", text)
    fixed: List[str] = []
    for p in parts:
        if not p:
            continue
        if (
            (p.startswith("`") and p.endswith("`"))
            or re.match(r"^\[[^\]]+\]\([^)]+\)$", p)
            or re.match(r"^<https?://[^>]+>$", p)
        ):
            fixed.append(p)
        else:
            p = re.sub(r"(https?://[^\s)>]+)", r"<\1>", p)
            p = p.replace("[", "\\[").replace("]", "\\]")
            fixed.append(p)
    return "".join(fixed)


def write_manual_ch09(spec: dict, metrics: dict, version: str) -> None:
    lines = [
        f"# Cloud Server, Security & Design Documents (v{version})",
        "",
        "This chapter is automatically generated from `docs/design/architecture_spec.json` via `scripts/gen_design_docs.py`. It connects the live codebase metrics with our downloadable Word (`.docx`) architecture suite and Cloud Telemetry server design.",
        "",
        "## Downloadable Word Design Suite",
        "",
        "Each `.docx` document bundles 2x high-DPI renders of the shared SVG diagrams in `docs/assets/`, full ADRs, protocol tables, and DDL schemas:",
        "",
        "| Document | Scope | Download |",
        "| --- | --- | --- |",
        "| **Master Software Design Document (SDD)** | Complete end-to-end architecture across Desktop, Agent, Preview & Cloud | [HyprPilot_Design_Document.docx](../design/HyprPilot_Design_Document.docx) |",
        "| **High-Level Design (HLD)** | Component layers, cross-platform matrix, cloud topology & ADRs | [HyprPilot_HLD.docx](../design/HyprPilot_HLD.docx) |",
        "| **Low-Level Design (LLD)** | NDJSON wire schemas, SQLite WAL / Cloud DDL, watchdogs & agent tiers | [HyprPilot_LLD.docx](../design/HyprPilot_LLD.docx) |",
        "",
        f"## Live Repository Metrics (`v{version}`)",
        "",
        f"- **Desktop Crate (`src/`)**: {metrics['src_files']} Rust source files ({metrics['src_lines']:,} lines)",
        f"- **Cloud Server (`server/src/`)**: {metrics['server_files']} Rust source files ({metrics['server_lines']:,} lines)",
        f"- **Integration Suites (`tests/`)**: {metrics['test_files']} test files ({metrics['test_lines']:,} lines)",
        "",
        "## System & Layered Component Architecture",
        "",
        "![HyprPilot System Context](../assets/system-landscape.svg)",
        "",
        "![HyprPilot HLD Component Map](../assets/hld-component-map.svg)",
        "",
        "## Low-Level IPC, Streaming & Agent Gate",
        "",
        "![Low-Level Daemon IPC & Agent Pipeline](../assets/lld-daemon-ipc-flow.svg)",
        "",
        "## Cloud Telemetry Server (`server/`) & Zero-Knowledge Sync",
        "",
        "HyprPilot Cloud is split cleanly into two phases:",
        "- **Phase 1 (Implemented in `server/`)**: Single-binary Rust `axum 0.8` + bundled SQLite WAL analytics service (`POST /v1/telemetry/events`, `GET /v1/admin/summary`, `GET /admin`). Anonymous telemetry is enabled by default and can be disabled in GUI Settings or with TUI `:telemetry off`; allowlist validation and aggregation avoid storing prompts, paths, URLs, or IP addresses.",
        "- **Phase 2 (Implemented)**: Optional account authentication and client-side `AES-256-GCM` encrypted conversation/settings records. The sync key is derived locally with `PBKDF2-HMAC-SHA256`; the server stores ciphertext and cannot decrypt synchronized content.",
        "",
        "![Cloud Telemetry & Phase 2 E2EE Sync](../assets/cloud-telemetry-sync.svg)",
        "",
        "## Security Trust Boundaries",
        "",
        "![Security Trust Boundaries](../assets/security-trust-boundaries.svg)",
        "",
        "| ADR ID | Title | Status | Summary |",
        "| --- | --- | --- | --- |",
    ]
    for a in spec["adrs"]:
        lines.append(f"| `{a['id']}` | {_rustdoc_safe(a['title'])} | **{a['status']}** | {_rustdoc_safe(a['decision'])} |")
    lines.append("")
    (MANUAL_DIR / "09_cloud_and_design_docs.md").write_text("\n".join(lines), encoding="utf-8")


def write_manual_ch10(spec: dict, releases: List[ChangelogRelease], version: str) -> None:
    rel_meta = spec.get("releases_meta", {})
    total_items = sum(r.total_items for r in releases)
    lines = [
        f"# Extended Release Atlas & Change Breakdown (v0.1.0 - v{version})",
        "",
        f"This chapter is auto-generated directly from `CHANGELOG.md` and `docs/design/architecture_spec.json` across **{len(releases)} tagged releases** (**{total_items} documented feature, enhancement, and bug-fix entries**). It maps every single release to its architectural **Era**, **Feature Focus**, **Components Touched**, and full categorized changelog.",
        "",
        "## Release Evolution Roadmap",
        "",
        "![Release Evolution Timeline](../assets/release-evolution-timeline.svg)",
        "",
        "## Release Velocity & Change Distribution",
        "",
        "![Release Change Distribution](../assets/release-metrics-chart.svg)",
        "",
        "## Complete Release Matrix",
        "",
        "| Version | Date | Era | Primary Feature Focus | Components Touched | +Add / ~Chg / !Fix |",
        "| --- | --- | --- | --- | --- | --- |",
    ]

    for r in releases:
        meta = rel_meta.get(r.version, {})
        era = _rustdoc_safe(meta.get("era", "Release"))
        focus = _rustdoc_safe(meta.get("focus", r.headline[:80]))
        comps = _rustdoc_safe(meta.get("components", "src/"))
        counts = f"+{r.added_count} / ~{r.changed_count} / !{r.fixed_count}"
        anchor = "v" + r.version.replace(".", "")
        lines.append(f"| [`v{r.version}`](#{anchor}) | {r.date} | {era} | {focus} | `{comps}` | {counts} |")

    lines.append("")
    lines.append("---")
    lines.append("")
    lines.append("## Per-Release Detailed Breakdown")
    lines.append("")

    for r in releases:
        meta = rel_meta.get(r.version, {})
        era = meta.get("era", "Release")
        focus = meta.get("focus", r.headline)
        comps = meta.get("components", "Core workspace")
        anchor = "v" + r.version.replace(".", "")
        lines.append(f'<a id="{anchor}"></a>')
        lines.append("")
        lines.append(f"### `v{r.version}` ({r.date}) — {_rustdoc_safe(era)}")
        lines.append("")
        lines.append(f"- **Feature Focus**: {_rustdoc_safe(focus)}")
        lines.append(f"- **Summary**: {_rustdoc_safe(r.headline)}")
        lines.append(f"- **Components Touched**: `{comps}`")
        lines.append(
            f"- **Change Counts**: {r.added_count} Added, {r.changed_count} Changed, {r.fixed_count} Fixed/Security"
        )
        lines.append("")
        for sec_name in ("Added", "Changed", "Fixed", "Removed", "Security"):
            items = r.sections.get(sec_name, [])
            if not items:
                continue
            lines.append(f"**{sec_name}**")
            lines.append("")
            for item in items:
                lines.append(f"- {_rustdoc_safe(item)}")
            lines.append("")

    (MANUAL_DIR / "10_release_history_extended.md").write_text("\n".join(lines), encoding="utf-8")


# ---------------------------------------------------------------------------
# Main Entrypoint
# ---------------------------------------------------------------------------

def main() -> None:
    version = parse_cargo_version()
    spec = json.loads(SPEC_PATH.read_text(encoding="utf-8"))
    releases = parse_changelog()
    metrics = count_rust_metrics()

    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    DESIGN_DIR.mkdir(parents=True, exist_ok=True)
    MANUAL_DIR.mkdir(parents=True, exist_ok=True)

    svgs: Dict[str, str] = {
        "system-landscape": gen_system_landscape_svg(version),
        "hld-component-map": gen_hld_component_map_svg(version),
        "lld-daemon-ipc-flow": gen_lld_daemon_ipc_svg(),
        "cloud-telemetry-sync": gen_cloud_telemetry_sync_svg(),
        "security-trust-boundaries": gen_security_boundaries_svg(),
        "release-evolution-timeline": gen_release_timeline_svg(version, len(releases)),
        "release-metrics-chart": gen_release_metrics_chart_svg(releases),
    }

    for name, content in svgs.items():
        (ASSETS_DIR / f"{name}.svg").write_text(content, encoding="utf-8")

    rsvg_bin = shutil.which("rsvg-convert")
    if not rsvg_bin:
        raise RuntimeError("rsvg-convert is required in PATH to rasterize SVGs into high-DPI Word PNGs")

    with tempfile.TemporaryDirectory(prefix="hyprpilot-doc-pngs-") as tmp:
        tmp_dir = pathlib.Path(tmp)
        pngs: Dict[str, pathlib.Path] = {}
        for name in svgs:
            svg_p = ASSETS_DIR / f"{name}.svg"
            png_p = tmp_dir / f"{name}.png"
            subprocess.run([rsvg_bin, "-z", "2", "-o", str(png_p), str(svg_p)], check=True)
            pngs[name] = png_p

        build_design_document(spec, metrics, releases, pngs, version)
        build_hld_document(spec, metrics, pngs, version)
        build_lld_document(spec, pngs, version)

    write_manual_ch09(spec, metrics, version)
    write_manual_ch10(spec, releases, version)

    print(
        f"Generated 7 SVGs, 3 .docx files, and 2 manual chapters for v{version} "
        f"({len(releases)} releases parsed, {metrics['src_lines'] + metrics['server_lines']:,} Rust LOC)."
    )


if __name__ == "__main__":
    main()

#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

HEAD_HTML="$ROOT_DIR/docs/assets/rustdoc-head.html"
DOC_DIR="$ROOT_DIR/target/doc"

render_extra_source_html() {
    local src_rel="$1"
    local out_rel="$2"
    local crate_label="$3"
    local out_path="$DOC_DIR/src/$out_rel"
    mkdir -p "$(dirname "$out_path")"
    python3 - "$ROOT_DIR/$src_rel" "$out_path" "$src_rel" "$crate_label" <<'PY'
import html, sys
from pathlib import Path

src_path, out_path, title, crate_label = sys.argv[1:5]
lines = Path(src_path).read_text(encoding="utf-8").splitlines()
rows = []
for idx, line in enumerate(lines, 1):
    esc = html.escape(line)
    rows.append(f'<a href="#{idx}" id="{idx}" data-nosnippet>{idx:>4}</a>  {esc}')
body = "\n".join(rows)
doc = f"""<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>{html.escape(title)} - source</title>
  <style>
    body {{ margin: 0; background: #14161b; color: #eceff4; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 13px; }}
    header {{ padding: 12px 20px; background: #1f232c; border-bottom: 1px solid #3b4252; font-family: ui-sans-serif, system-ui, sans-serif; }}
    header a {{ color: #f0a388; text-decoration: none; }}
    pre {{ margin: 0; padding: 16px 20px; overflow-x: auto; line-height: 1.45; }}
    pre a {{ color: #6c7693; text-decoration: none; user-select: none; }}
    pre a:target {{ background: #d97757; color: #14161b; padding: 0 3px; border-radius: 3px; }}
  </style>
</head>
<body>
  <header><a href="../../hyprpilot/manual/code_index/index.html">&larr; Back to Code Index</a> &nbsp;|&nbsp; <strong>{html.escape(crate_label)} / {html.escape(title)}</strong></header>
  <pre><code>{body}</code></pre>
</body>
</html>
"""
Path(out_path).write_text(doc, encoding="utf-8")
PY
}

build_docs() {
    local extra_flags="${1:-}"
    python3 "$ROOT_DIR/scripts/gen_code_index.py"
    python3 "$ROOT_DIR/scripts/gen_design_docs.py"

    export RUSTDOCFLAGS="--html-in-header $HEAD_HTML $extra_flags"
    # Local builds stay offline (see .ai/ARCHITECTURE.md invariant 3); CI containers start
    # with an empty cargo registry, so let cargo fetch there.
    local offline_arg="--offline"
    if [[ "${CI:-}" == "true" ]]; then
        offline_arg=""
    fi
    cargo doc ${offline_arg} --locked --no-deps --document-private-items

    mkdir -p \
        "$DOC_DIR/hyprpilot/assets" \
        "$DOC_DIR/hyprpilot/design" \
        "$DOC_DIR/hyprpilot/manual/assets" \
        "$DOC_DIR/hyprpilot/manual/design" \
        "$DOC_DIR/hyprpilot/manual/code_ref/assets"
    cp -f "$ROOT_DIR/docs/assets/"*.svg "$DOC_DIR/hyprpilot/assets/"
    cp -f "$ROOT_DIR/docs/assets/"*.svg "$DOC_DIR/hyprpilot/manual/assets/"
    cp -f "$ROOT_DIR/docs/assets/"*.svg "$DOC_DIR/hyprpilot/manual/code_ref/assets/"
    cp -f "$ROOT_DIR/docs/design/"*.docx "$DOC_DIR/hyprpilot/design/"
    cp -f "$ROOT_DIR/docs/design/"*.docx "$DOC_DIR/hyprpilot/manual/design/"

    # Ensure source HTML pages exist for binary/test/build files not emitted by lib rustdoc
    render_extra_source_html "src/main.rs" "hyprpilot_bin/main.rs.html" "hyprpilot (GUI bin)"
    render_extra_source_html "tests/behavior_integration.rs" "hyprpilot_tests/behavior_integration.rs.html" "integration tests"
    render_extra_source_html "build.rs" "hyprpilot_build/build.rs.html" "build script"

    cat > "$DOC_DIR/index.html" <<'EOF'
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta http-equiv="refresh" content="0; url=hyprpilot/manual/index.html">
  <title>HyprPilot Maintainer Docs</title>
  <style>
    body { font-family: ui-sans-serif, system-ui, sans-serif; background: #14161b; color: #eceff4; padding: 48px; }
    a { color: #f0a388; }
    .card { max-width: 720px; margin: 0 auto; background: #1f232c; border: 1px solid #3b4252; border-radius: 12px; padding: 28px; }
  </style>
</head>
<body>
  <div class="card">
    <h1>HyprPilot Maintainer Portal</h1>
    <p>Redirecting to the Rustdoc Maintainer Manual...</p>
    <ul>
      <li><a href="hyprpilot/manual/index.html">Maintainer Manual (Architecture, Protocol, Runbooks)</a></li>
      <li><a href="hyprpilot/manual/cloud_and_design_docs/index.html">Cloud Server, Trust Boundaries &amp; Word Design Suite</a></li>
      <li><a href="hyprpilot/manual/release_history_extended/index.html">Extended Release Atlas &amp; Visual Changelog (v0.1.0–v0.26.0)</a></li>
      <li><a href="hyprpilot/manual/code_index/index.html">Complete Codebase Index &amp; Call-Graph Reference</a></li>
      <li><a href="hyprpilot/index.html">Crate API &amp; Module Reference (<code>hyprpilot</code>)</a></li>
      <li><a href="hyprpilotd/index.html">Daemon Binary (<code>hyprpilotd</code>)</a></li>
      <li><a href="hyprpilot_tui/index.html">TUI Binary (<code>hyprpilot-tui</code>)</a></li>
      <li><a href="hyprpilot_toggle/index.html">Toggle Launcher (<code>hyprpilot-toggle</code>)</a></li>
    </ul>
    <p><strong>Word Architecture Documents (.docx):</strong>
      <a href="hyprpilot/design/HyprPilot_Design_Document.docx">Master Design Doc (SDD)</a> ·
      <a href="hyprpilot/design/HyprPilot_HLD.docx">High-Level Design (HLD)</a> ·
      <a href="hyprpilot/design/HyprPilot_LLD.docx">Low-Level Design (LLD)</a>
    </p>
  </div>
</body>
</html>
EOF
}

cmd="${1:-build}"
case "$cmd" in
    build)
        build_docs ""
        echo "Docs built at: $DOC_DIR/index.html"
        ;;
    check)
        build_docs "-D warnings -D rustdoc::broken_intra_doc_links"
        echo "Docs check passed with zero warnings or broken intra-doc links."
        ;;
    serve)
        port="${2:-8080}"
        build_docs ""
        echo "Serving HyprPilot Maintainer Docs at http://127.0.0.1:${port}/ (Ctrl+C to stop)"
        exec python3 -m http.server "$port" --bind 127.0.0.1 --directory "$DOC_DIR"
        ;;
    *)
        echo "Usage: $0 {build|check|serve [port]}" >&2
        exit 1
        ;;
esac

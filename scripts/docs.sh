#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

HEAD_HTML="$ROOT_DIR/docs/assets/rustdoc-head.html"
DOC_DIR="$ROOT_DIR/target/doc"

build_docs() {
    local extra_flags="${1:-}"
    export RUSTDOCFLAGS="--html-in-header $HEAD_HTML $extra_flags"
    cargo doc --offline --no-deps --document-private-items

    mkdir -p "$DOC_DIR/hyprpilot/assets" "$DOC_DIR/hyprpilot/manual/assets"
    cp -f "$ROOT_DIR/docs/assets/"*.svg "$DOC_DIR/hyprpilot/assets/"
    cp -f "$ROOT_DIR/docs/assets/"*.svg "$DOC_DIR/hyprpilot/manual/assets/"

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
    .card { max-width: 680px; margin: 0 auto; background: #1f232c; border: 1px solid #3b4252; border-radius: 12px; padding: 28px; }
  </style>
</head>
<body>
  <div class="card">
    <h1>HyprPilot Maintainer Portal</h1>
    <p>Redirecting to the Rustdoc Maintainer Manual...</p>
    <ul>
      <li><a href="hyprpilot/manual/index.html">Maintainer Manual (Architecture, Protocol, Runbooks)</a></li>
      <li><a href="hyprpilot/index.html">Crate API &amp; Module Reference (<code>hyprpilot</code>)</a></li>
      <li><a href="hyprpilotd/index.html">Daemon Binary (<code>hyprpilotd</code>)</a></li>
      <li><a href="hyprpilot_tui/index.html">TUI Binary (<code>hyprpilot-tui</code>)</a></li>
      <li><a href="hyprpilot_toggle/index.html">Toggle Launcher (<code>hyprpilot-toggle</code>)</a></li>
    </ul>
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

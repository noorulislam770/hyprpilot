#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n1)"
TAG="v${VERSION}"
ARCH="$(uname -m)"
DIST_DIR="$ROOT_DIR/dist/${TAG}"

DRY_RUN=false
SKIP_PUSH=false
UPLOAD_GH=false

for arg in "$@"; do
    case "$arg" in
        --version|-V)
            echo "hyprpilot release version: ${VERSION} (${TAG})"
            exit 0
            ;;
        --dry-run)
            DRY_RUN=true
            ;;
        --skip-push)
            SKIP_PUSH=true
            ;;
        --upload-gh)
            UPLOAD_GH=true
            ;;
        --help|-h)
            cat <<EOF
Usage: $0 [OPTIONS]

Build, verify, package, tag, and publish HyprPilot release binaries.

Options:
  --version     Print Cargo.toml version and exit
  --dry-run     Run checks, build, package into dist/${TAG}, and install locally without git tag/push
  --skip-push   Create local git tag without pushing to origin
  --upload-gh   Also upload packaged binaries directly to GitHub Release via 'gh release' (updates latest)
EOF
            exit 0
            ;;
        *)
            echo "Unknown option: $arg" >&2
            exit 1
            ;;
    esac
done

echo "==> Checking CHANGELOG.md for section [${VERSION}]..."
if ! grep -q "^## \[${VERSION}\]" CHANGELOG.md; then
    echo "Error: CHANGELOG.md is missing header '## [${VERSION}]'" >&2
    exit 1
fi

echo "==> Running unit & integration test suite..."
cargo test --offline --locked

echo "==> Running maintainer documentation & intra-doc link check..."
./scripts/docs.sh check

echo "==> Building release binaries (${TAG})..."
cargo build --release --offline --locked --bins

if [[ -n "${WAYLAND_DISPLAY:-}${DISPLAY:-}" ]]; then
    echo "==> Running GTK4 live widget self-test..."
    ./target/release/hyprpilot --self-test
fi

echo "==> Installing release binaries into ~/.local/bin..."
for bin in hyprpilot hyprpilot-tui hyprpilot-toggle hyprpilotd; do
    install -Dm755 "target/release/${bin}" "$HOME/.local/bin/${bin}"
done

echo "==> Packaging release archives in ${DIST_DIR}..."
rm -rf "$DIST_DIR"
PKG_ROOT="${DIST_DIR}/hyprpilot-${TAG}-linux-${ARCH}"
mkdir -p "$PKG_ROOT" "${DIST_DIR}/assets"
for bin in hyprpilot hyprpilot-tui hyprpilot-toggle hyprpilotd; do
    install -Dm755 "target/release/${bin}" "${PKG_ROOT}/${bin}"
    install -Dm755 "target/release/${bin}" "${DIST_DIR}/assets/${bin}-linux-${ARCH}"
done
cp -f README.md CHANGELOG.md docs/GETTING_STARTED.html docs/GETTING_STARTED.txt "${PKG_ROOT}/"
install -Dm755 scripts/install-linux.sh "${PKG_ROOT}/install.sh"
install -Dm644 assets/dev.noor.HyprPilot.svg "${PKG_ROOT}/dev.noor.HyprPilot.svg"

tar -C "$DIST_DIR" -czf "${DIST_DIR}/assets/hyprpilot-${TAG}-linux-${ARCH}.tar.gz" "hyprpilot-${TAG}-linux-${ARCH}"
cp -f "${DIST_DIR}/assets/hyprpilot-${TAG}-linux-${ARCH}.tar.gz" "${DIST_DIR}/assets/hyprpilot-linux-${ARCH}.tar.gz"
(cd "${DIST_DIR}/assets" && sha256sum * > SHA256SUMS.txt)

python3 - "$VERSION" > "${DIST_DIR}/RELEASE_NOTES.md" <<'PY'
import re, sys
from pathlib import Path

ver = sys.argv[1]
text = Path("CHANGELOG.md").read_text(encoding="utf-8")
m = re.search(rf"^## \[{re.escape(ver)}\][^\n]*\n(.*?)(?=^## \[|\Z)", text, re.M | re.S)
print(f"## HyprPilot v{ver}\n")
if m:
    # Drop the "---" rule that separates versions in CHANGELOG.md.
    print(re.sub(r"\n-{3,}\s*$", "", m.group(1).strip()).strip())
PY

if [[ "$DRY_RUN" == "true" ]]; then
    echo "==> Dry run complete. Bundles created under ${DIST_DIR}/assets/"
    ls -lh "${DIST_DIR}/assets/"
    exit 0
fi

if ! git diff --quiet || ! git diff --cached --quiet; then
    echo "Error: working tree has uncommitted changes. Commit before tagging a release." >&2
    exit 1
fi

if git rev-parse "$TAG" >/dev/null 2>&1; then
    echo "Tag ${TAG} already exists locally."
else
    git tag -a "$TAG" -m "Release ${TAG}"
    echo "==> Created annotated tag ${TAG}"
fi

if [[ "$SKIP_PUSH" != "true" ]]; then
    echo "==> Pushing main and ${TAG} to origin (triggers GitHub Actions Release workflow)..."
    git push origin main
    git push origin "$TAG"
fi

if [[ "$UPLOAD_GH" == "true" ]]; then
    if gh auth status >/dev/null 2>&1; then
        echo "==> Uploading release assets directly via GitHub CLI..."
        if gh release view "$TAG" >/dev/null 2>&1; then
            gh release upload "$TAG" "${DIST_DIR}/assets/"* --clobber
            gh release edit "$TAG" --latest --notes-file "${DIST_DIR}/RELEASE_NOTES.md"
        else
            gh release create "$TAG" "${DIST_DIR}/assets/"* \
                --title "HyprPilot ${TAG}" \
                --notes-file "${DIST_DIR}/RELEASE_NOTES.md" \
                --latest
        fi
    else
        echo "Warning: 'gh' is not authenticated; skipped direct upload (CI workflow handles upload when tag is pushed)." >&2
    fi
fi

echo "==> Release ${TAG} ready!"

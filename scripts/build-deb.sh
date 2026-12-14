#!/usr/bin/env bash
set -euo pipefail

# Package prebuilt HyprPilot Linux binaries into a Debian/Ubuntu .deb package.
# Usage: ./scripts/build-deb.sh [--tui-only] [bin_dir] [output_dir]
#
#   --tui-only  Package the GTK-free build (`cargo build --no-default-features`):
#               hyprpilot-tui, hyprpilot-toggle and hyprpilotd, without the GUI.
#               Produces package `hyprpilot-tui` for distros whose GTK4/libadwaita
#               are too old for the GUI (Ubuntu 22.04: GTK 4.6, libadwaita 1.1).

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

TUI_ONLY=false
POSITIONAL=()
for arg in "$@"; do
    case "$arg" in
        --tui-only) TUI_ONLY=true ;;
        *)          POSITIONAL+=("$(realpath -m "$arg")") ;;
    esac
done
cd "$ROOT_DIR"

VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n1)"
BIN_DIR="${POSITIONAL[0]:-$ROOT_DIR/target/release}"
OUT_DIR="${POSITIONAL[1]:-$ROOT_DIR/dist/v${VERSION}/assets}"

if [[ "$TUI_ONLY" == "true" ]]; then
    PKG_NAME="hyprpilot-tui"
    BINS=(hyprpilot-tui hyprpilot-toggle hyprpilotd)
else
    PKG_NAME="hyprpilot"
    BINS=(hyprpilot hyprpilot-tui hyprpilot-toggle hyprpilotd)
fi

RAW_ARCH="$(uname -m)"
case "$RAW_ARCH" in
    x86_64)  DEB_ARCH="amd64" ;;
    aarch64) DEB_ARCH="arm64" ;;
    *)       DEB_ARCH="$RAW_ARCH" ;;
esac

STAGE_DIR="$(mktemp -d)"
trap 'rm -rf "$STAGE_DIR"' EXIT

PKG_ROOT="${STAGE_DIR}/${PKG_NAME}_${VERSION}_${DEB_ARCH}"
mkdir -p \
    "${PKG_ROOT}/DEBIAN" \
    "${PKG_ROOT}/usr/bin" \
    "${PKG_ROOT}/usr/share/applications" \
    "${PKG_ROOT}/usr/share/icons/hicolor/scalable/apps" \
    "${PKG_ROOT}/usr/share/doc/hyprpilot"

for bin in "${BINS[@]}"; do
    if [[ ! -f "${BIN_DIR}/${bin}" ]]; then
        echo "Error: missing binary ${BIN_DIR}/${bin}" >&2
        exit 1
    fi
    install -Dm755 "${BIN_DIR}/${bin}" "${PKG_ROOT}/usr/bin/${bin}"
done

install -Dm644 assets/dev.noor.HyprPilot.svg \
    "${PKG_ROOT}/usr/share/icons/hicolor/scalable/apps/dev.noor.HyprPilot.svg"
install -Dm644 README.md "${PKG_ROOT}/usr/share/doc/hyprpilot/README.md"
install -Dm644 CHANGELOG.md "${PKG_ROOT}/usr/share/doc/hyprpilot/CHANGELOG.md"
install -Dm644 docs/GETTING_STARTED.html "${PKG_ROOT}/usr/share/doc/hyprpilot/GETTING_STARTED.html"
install -Dm644 docs/GETTING_STARTED.txt "${PKG_ROOT}/usr/share/doc/hyprpilot/GETTING_STARTED.txt"

if [[ "$TUI_ONLY" == "false" ]]; then
cat > "${PKG_ROOT}/usr/share/applications/dev.noor.HyprPilot.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=HyprPilot
Comment=Lightweight AI Assistant with Native Streaming & Web Portals
Exec=/usr/bin/hyprpilot
Icon=dev.noor.HyprPilot
Terminal=false
Categories=Utility;Development;Network;
StartupWMClass=dev.noor.HyprPilot
EOF
fi

cat > "${PKG_ROOT}/usr/share/applications/dev.noor.HyprPilotTui.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=HyprPilot TUI
Comment=Terminal AI Assistant & Multi-Format Preview Engine
Exec=/usr/bin/hyprpilot-toggle --tui
Icon=dev.noor.HyprPilot
Terminal=false
Categories=Utility;Development;ConsoleOnly;
EOF

INSTALLED_SIZE="$(du -sk "${PKG_ROOT}/usr" | cut -f1)"

if [[ "$TUI_ONLY" == "true" ]]; then
    DEPENDS="libc6 (>= 2.35)"
    RELATIONS="Conflicts: hyprpilot
Replaces: hyprpilot"
    DESCRIPTION="Lightweight AI assistant (Ratatui TUI + shared daemon, no GUI)
 Terminal-only HyprPilot build for systems whose GTK4/libadwaita are too old
 for the desktop GUI (e.g. Ubuntu 22.04). Provides the Ratatui TUI, the
 shortcut launcher and the shared background multi-chat session daemon."
else
    # Minimums match the build host (Ubuntu 24.04) and the gtk4 `v4_14` / libadwaita
    # `v1_5` features, so apt refuses the package on older systems (e.g. Ubuntu
    # 22.04) instead of installing binaries that cannot load. Use --tui-only there.
    DEPENDS="libc6 (>= 2.39), libgtk-4-1 (>= 4.14.0), libadwaita-1-0 (>= 1.5.0), libwebkitgtk-6.0-4 (>= 2.46.0), libsqlite3-0"
    RELATIONS="Conflicts: hyprpilot-tui
Replaces: hyprpilot-tui"
    DESCRIPTION="Lightweight AI assistant (GTK4 GUI + Ratatui TUI + shared daemon)
 HyprPilot provides a fast native GTK4/Libadwaita desktop GUI, a Ratatui
 terminal TUI, persistent WebKitGTK web portals, inline HTML/SVG/Markdown/PDF
 previews, and a shared background multi-chat session daemon."
fi

cat > "${PKG_ROOT}/DEBIAN/control" <<EOF
Package: ${PKG_NAME}
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${DEB_ARCH}
Installed-Size: ${INSTALLED_SIZE}
Maintainer: Noorul Islam <noorulislam770@users.noreply.github.com>
Homepage: https://github.com/noorulislam770/hyprpilot
Depends: ${DEPENDS}
${RELATIONS}
Recommends: poppler-utils, wl-clipboard | xclip | xsel
Description: ${DESCRIPTION}
EOF

mkdir -p "$OUT_DIR"
DEB_FILE="${OUT_DIR}/${PKG_NAME}_${VERSION}_${DEB_ARCH}.deb"

if command -v dpkg-deb >/dev/null 2>&1; then
    dpkg-deb --root-owner-group --build "$PKG_ROOT" "$DEB_FILE"
else
    # Fallback pure-POSIX .deb builder (ar archive of debian-binary, control.tar.gz, data.tar.gz)
    echo "2.0" > "${STAGE_DIR}/debian-binary"
    tar -C "${PKG_ROOT}/DEBIAN" --owner=0 --group=0 -czf "${STAGE_DIR}/control.tar.gz" .
    tar -C "${PKG_ROOT}" --exclude='./DEBIAN' --owner=0 --group=0 -czf "${STAGE_DIR}/data.tar.gz" ./usr
    rm -f "$DEB_FILE"
    ar rcs "$DEB_FILE" "${STAGE_DIR}/debian-binary" "${STAGE_DIR}/control.tar.gz" "${STAGE_DIR}/data.tar.gz"
fi

echo "==> Built Debian/Ubuntu package: ${DEB_FILE}"
ls -lh "$DEB_FILE"

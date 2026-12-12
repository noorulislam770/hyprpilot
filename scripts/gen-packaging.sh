#!/usr/bin/env bash
set -euo pipefail

# Generates Arch AUR (PKGBUILD), macOS Homebrew (hyprpilot.rb), and Windows WinGet
# manifests stamped with the current Cargo.toml version and optional SHA256SUMS.txt.
#
# Usage:
#   ./scripts/gen-packaging.sh [sha256sums_file] [out_root]
#   ./scripts/gen-packaging.sh --from-release [vX.Y.Z]

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n1)"
TAG="v${VERSION}"
REPO="noorulislam770/hyprpilot"

TMP_SUMS=""
cleanup() {
    if [[ -n "$TMP_SUMS" && -f "$TMP_SUMS" ]]; then
        rm -f "$TMP_SUMS"
    fi
}
trap cleanup EXIT

if [[ "${1:-}" == "--from-release" ]]; then
    REL_TAG="${2:-$TAG}"
    REL_VER="${REL_TAG#v}"
    TAG="v${REL_VER}"
    VERSION="$REL_VER"
    TMP_SUMS="$(mktemp)"
    URL="https://github.com/${REPO}/releases/download/${TAG}/SHA256SUMS.txt"
    echo "==> Downloading ${URL} ..."
    curl -fsSL "$URL" -o "$TMP_SUMS"
    SUMS_FILE="$TMP_SUMS"
    OUT_ROOT="${3:-$ROOT_DIR/packaging}"
else
    SUMS_FILE="${1:-}"
    OUT_ROOT="${2:-$ROOT_DIR/packaging}"
fi

lookup_sha() {
    local asset="$1"
    if [[ -n "$SUMS_FILE" && -f "$SUMS_FILE" ]]; then
        awk -v name="$asset" '$2 == name || $2 == "*" name { print $1; exit }' "$SUMS_FILE"
    fi
}

LINUX_TAR="hyprpilot-${TAG}-linux-x86_64.tar.gz"
MACOS_TAR="hyprpilot-${TAG}-macos-aarch64.tar.gz"
WIN_ZIP="hyprpilot-${TAG}-windows-x86_64.zip"

SHA_LINUX="$(lookup_sha "$LINUX_TAR")"; [[ -z "$SHA_LINUX" ]] && SHA_LINUX="SKIP"
SHA_MACOS="$(lookup_sha "$MACOS_TAR")"; [[ -z "$SHA_MACOS" ]] && SHA_MACOS="SKIP"
SHA_WIN="$(lookup_sha "$WIN_ZIP")";     [[ -z "$SHA_WIN" ]]   && SHA_WIN="0000000000000000000000000000000000000000000000000000000000000000"
SHA_WIN="${SHA_WIN^^}"

mkdir -p "${OUT_ROOT}/aur" "${OUT_ROOT}/homebrew" "${OUT_ROOT}/winget"

# 1. Arch Linux AUR (hyprpilot-bin)
cat > "${OUT_ROOT}/aur/PKGBUILD" <<EOF
# Maintainer: Noorul Islam <noorulislam770@users.noreply.github.com>
pkgname=hyprpilot-bin
pkgver=${VERSION}
pkgrel=1
pkgdesc="Lightweight AI assistant (GTK4 GUI + Ratatui TUI + shared daemon + preview engine)"
arch=('x86_64')
url="https://github.com/${REPO}"
license=('MIT')
depends=('gtk4' 'libadwaita' 'webkitgtk-6.0' 'sqlite')
optdepends=(
  'poppler: PDF preview support'
  'wl-clipboard: Wayland clipboard integration'
  'hyprland: Instant hotkey toggle and geometry restoration'
  'kitty: Inline image and PDF previews in the TUI'
)
provides=('hyprpilot')
conflicts=('hyprpilot')
source=("https://github.com/${REPO}/releases/download/v\${pkgver}/hyprpilot-v\${pkgver}-linux-x86_64.tar.gz")
sha256sums=('${SHA_LINUX}')

package() {
  cd "\${srcdir}/hyprpilot-v\${pkgver}-linux-x86_64"
  for bin in hyprpilot hyprpilot-tui hyprpilot-toggle hyprpilotd; do
    install -Dm755 "\${bin}" "\${pkgdir}/usr/bin/\${bin}"
  done
  install -Dm644 dev.noor.HyprPilot.svg "\${pkgdir}/usr/share/icons/hicolor/scalable/apps/dev.noor.HyprPilot.svg"
  install -Dm644 GETTING_STARTED.html "\${pkgdir}/usr/share/doc/hyprpilot/GETTING_STARTED.html"
  install -Dm644 GETTING_STARTED.txt "\${pkgdir}/usr/share/doc/hyprpilot/GETTING_STARTED.txt"
}
EOF

# 2. macOS Homebrew Formula
cat > "${OUT_ROOT}/homebrew/hyprpilot.rb" <<EOF
class Hyprpilot < Formula
  desc "Lightweight AI assistant (GTK4 GUI + Ratatui TUI + shared daemon)"
  homepage "https://github.com/${REPO}"
  version "${VERSION}"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/${REPO}/releases/download/${TAG}/${MACOS_TAR}"
      sha256 "${SHA_MACOS}"
    end
  end

  depends_on "gtk4"
  depends_on "libadwaita"
  depends_on "poppler" => :recommended

  def install
    bin.install "hyprpilot", "hyprpilot-tui", "hyprpilot-toggle", "hyprpilotd"
    doc.install "README.md", "CHANGELOG.md", "GETTING_STARTED.html", "GETTING_STARTED.txt"
  end

  test do
    assert_match "${VERSION}", shell_output("#{bin}/hyprpilot-tui --version")
  end
end
EOF

# 3. Windows WinGet Manifests (Schema 1.6.0 — Portable Zip)
cat > "${OUT_ROOT}/winget/NoorulIslam.HyprPilot.yaml" <<EOF
PackageIdentifier: NoorulIslam.HyprPilot
PackageVersion: ${VERSION}
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.6.0
EOF

cat > "${OUT_ROOT}/winget/NoorulIslam.HyprPilot.installer.yaml" <<EOF
PackageIdentifier: NoorulIslam.HyprPilot
PackageVersion: ${VERSION}
InstallerType: zip
NestedInstallerType: portable
NestedInstallerFiles:
  - RelativeFilePath: hyprpilot-${TAG}-windows-x86_64\\hyprpilot.exe
    PortableCommandAlias: hyprpilot
  - RelativeFilePath: hyprpilot-${TAG}-windows-x86_64\\hyprpilot-tui.exe
    PortableCommandAlias: hyprpilot-tui
  - RelativeFilePath: hyprpilot-${TAG}-windows-x86_64\\hyprpilot-toggle.exe
    PortableCommandAlias: hyprpilot-toggle
  - RelativeFilePath: hyprpilot-${TAG}-windows-x86_64\\hyprpilotd.exe
    PortableCommandAlias: hyprpilotd
Installers:
  - Architecture: x64
    InstallerUrl: https://github.com/${REPO}/releases/download/${TAG}/${WIN_ZIP}
    InstallerSha256: ${SHA_WIN}
ManifestType: installer
ManifestVersion: 1.6.0
EOF

cat > "${OUT_ROOT}/winget/NoorulIslam.HyprPilot.locale.en-US.yaml" <<EOF
PackageIdentifier: NoorulIslam.HyprPilot
PackageVersion: ${VERSION}
PackageLocale: en-US
Publisher: Noorul Islam
PublisherUrl: https://github.com/${REPO}
PackageName: HyprPilot
PackageUrl: https://github.com/${REPO}
License: MIT
ShortDescription: Lightweight AI assistant (GTK4 GUI + Ratatui TUI + shared daemon)
Tags:
  - ai
  - assistant
  - chat
  - gtk4
  - tui
ManifestType: defaultLocale
ManifestVersion: 1.6.0
EOF

echo "==> Generated AUR, Homebrew, and WinGet manifests in ${OUT_ROOT} (v${VERSION})"

#!/usr/bin/env bash
set -euo pipefail

# Bundles HyprPilot Windows binaries (hyprpilot.exe, hyprpilot-tui.exe,
# hyprpilot-toggle.exe, hyprpilotd.exe) together with all required MSYS2
# GTK4 / Libadwaita / GLib / Pango / Cairo / librsvg DLLs, GSettings schemas,
# and gdk-pixbuf loaders into a self-contained portable directory.
#
# Usage (inside MSYS2 MINGW64 or UCRT64 shell):
#   ./scripts/bundle-windows-gtk.sh <bin_dir> <out_dir>

BIN_DIR="${1:?usage: bundle-windows-gtk.sh <bin_dir> <out_dir>}"
OUT_DIR="${2:?usage: bundle-windows-gtk.sh <bin_dir> <out_dir>}"
PREFIX="${MINGW_PREFIX:-/mingw64}"

mkdir -p "$OUT_DIR"

echo "==> Copying HyprPilot Windows binaries from ${BIN_DIR}..."
for bin in hyprpilot.exe hyprpilot-tui.exe hyprpilot-toggle.exe hyprpilotd.exe; do
    if [[ ! -f "${BIN_DIR}/${bin}" ]]; then
        echo "Error: missing binary ${BIN_DIR}/${bin}" >&2
        exit 1
    fi
    cp -f "${BIN_DIR}/${bin}" "${OUT_DIR}/${bin}"
done

cp -f README.md CHANGELOG.md docs/GETTING_STARTED.html docs/GETTING_STARTED.txt "${OUT_DIR}/"
if [[ -f scripts/install-windows.bat ]]; then
    cp -f scripts/install-windows.bat "${OUT_DIR}/install.bat"
fi
if [[ -f scripts/install-windows.ps1 ]]; then
    cp -f scripts/install-windows.ps1 "${OUT_DIR}/install-windows.ps1"
fi
if [[ -f assets/dev.noor.HyprPilot.svg ]]; then
    cp -f assets/dev.noor.HyprPilot.svg "${OUT_DIR}/"
fi

# GLib helper executables (needed for UriLauncher / GSpawn on Windows)
for helper in gdbus.exe gspawn-win64-helper.exe gspawn-win64-helper-console.exe; do
    if [[ -f "${PREFIX}/bin/${helper}" ]]; then
        cp -f "${PREFIX}/bin/${helper}" "${OUT_DIR}/${helper}"
    fi
done

# GSettings compiled schemas (GTK4 crashes on startup without these)
mkdir -p "${OUT_DIR}/share/glib-2.0/schemas"
if [[ -f "${PREFIX}/share/glib-2.0/schemas/gschemas.compiled" ]]; then
    cp -f "${PREFIX}/share/glib-2.0/schemas/gschemas.compiled" \
        "${OUT_DIR}/share/glib-2.0/schemas/"
else
    glib-compile-schemas --targetdir="${OUT_DIR}/share/glib-2.0/schemas" \
        "${PREFIX}/share/glib-2.0/schemas"
fi

# Minimal hicolor icon theme index (app bundles its own hp-*-symbolic SVGs)
if [[ -f "${PREFIX}/share/icons/hicolor/index.theme" ]]; then
    mkdir -p "${OUT_DIR}/share/icons/hicolor"
    cp -f "${PREFIX}/share/icons/hicolor/index.theme" "${OUT_DIR}/share/icons/hicolor/"
fi

# gdk-pixbuf loaders (SVG + PNG + JPEG) with portable relative paths in loaders.cache
PIXBUF_VER="$(ls "${PREFIX}/lib/gdk-pixbuf-2.0" | head -n1)"
if [[ -n "$PIXBUF_VER" ]]; then
    LOADERS_SRC="${PREFIX}/lib/gdk-pixbuf-2.0/${PIXBUF_VER}/loaders"
    LOADERS_DST="${OUT_DIR}/lib/gdk-pixbuf-2.0/${PIXBUF_VER}/loaders"
    mkdir -p "$LOADERS_DST"
    cp -f "${LOADERS_SRC}"/*.dll "$LOADERS_DST/" 2>/dev/null || true
    if [[ -f "${PREFIX}/lib/gdk-pixbuf-2.0/${PIXBUF_VER}/loaders.cache" ]]; then
        sed "s|${PREFIX}/||g" "${PREFIX}/lib/gdk-pixbuf-2.0/${PIXBUF_VER}/loaders.cache" \
            > "${OUT_DIR}/lib/gdk-pixbuf-2.0/${PIXBUF_VER}/loaders.cache"
    fi
fi

# Collect all transitive non-system DLLs from PREFIX/bin using ldd
echo "==> Collecting transitive DLLs from ${PREFIX}/bin..."
collect_dlls() {
    local target="$1"
    ldd "$target" 2>/dev/null \
        | awk -v pfx="${PREFIX}/" '$3 ~ "^" pfx { print $3 }'
}

SEEN_FILE="$(mktemp)"
QUEUE_FILE="$(mktemp)"
trap 'rm -f "$SEEN_FILE" "$QUEUE_FILE"' EXIT

for f in "${OUT_DIR}"/*.exe "${OUT_DIR}"/lib/gdk-pixbuf-2.0/*/loaders/*.dll; do
    [[ -f "$f" ]] || continue
    collect_dlls "$f" >> "$QUEUE_FILE"
done

while [[ -s "$QUEUE_FILE" ]]; do
    NEXT_FILE="$(mktemp)"
    while IFS= read -r dll; do
        [[ -z "$dll" || ! -f "$dll" ]] && continue
        if grep -Fqx "$dll" "$SEEN_FILE" 2>/dev/null; then
            continue
        fi
        echo "$dll" >> "$SEEN_FILE"
        cp -f "$dll" "${OUT_DIR}/"
        collect_dlls "$dll" >> "$NEXT_FILE"
    done < "$QUEUE_FILE"
    mv -f "$NEXT_FILE" "$QUEUE_FILE"
done

DLL_COUNT="$(ls -1 "${OUT_DIR}"/*.dll 2>/dev/null | wc -l)"
echo "==> Bundled Windows GTK4 package in ${OUT_DIR} (${DLL_COUNT} DLLs)"

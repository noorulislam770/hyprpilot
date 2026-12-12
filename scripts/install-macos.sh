#!/usr/bin/env bash
set -euo pipefail

# ==============================================================================
#  HyprPilot — Animated macOS Installer (Apple Silicon & Intel)
#  Installs binaries into /opt/homebrew/bin or /usr/local/bin (or ~/.local/bin),
#  creates /Applications/HyprPilot.app, checks Homebrew GTK4/Libadwaita deps,
#  and configures default shortcuts (Alt+Space TUI, Super/Cmd+Space GUI).
# ==============================================================================

REPO="noorulislam770/hyprpilot"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" 2>/dev/null && pwd || pwd)"
AUTO_YES=false
UNINSTALL=false

for arg in "$@"; do
    case "$arg" in
        -y|--yes)    AUTO_YES=true ;;
        --uninstall) UNINSTALL=true ;;
        -h|--help)
            cat <<'EOF'
HyprPilot macOS Installer

USAGE:
  ./install.sh [OPTIONS]

OPTIONS:
  -y, --yes    Non-interactive mode
  --uninstall  Remove HyprPilot binaries and HyprPilot.app
  -h, --help   Show this help
EOF
            exit 0
            ;;
    esac
done

if [[ -t 1 ]]; then
    C_RESET=$'\033[0m'; C_BOLD=$'\033[1m'; C_DIM=$'\033[2m'
    C_BRAND=$'\033[38;2;217;119;87m'; C_SKY=$'\033[38;2;105;190;225m'
    C_OK=$'\033[38;2;118;208;152m'; C_WARN=$'\033[38;2;232;186;98m'
    C_ERR=$'\033[38;2;235;111;146m'
else
    C_RESET=""; C_BOLD=""; C_DIM=""; C_BRAND=""; C_SKY=""; C_OK=""; C_WARN=""; C_ERR=""
fi

draw_progress() {
    local pct="$1" label="$2" width=26
    local filled=$(( pct * width / 100 ))
    local empty=$(( width - filled ))
    local bf="" be=""
    for ((i = 0; i < filled; i++)); do bf+="█"; done
    for ((i = 0; i < empty; i++)); do be+="░"; done
    printf "\r  %s[%s%s%s]%s %3d%%  %s%-36s%s" \
        "$C_DIM" "$C_BRAND" "$bf" "$C_DIM$be" "$C_RESET" "$pct" "$C_SKY" "$label" "$C_RESET"
}

run_step() {
    local pct="$1" label="$2"; shift 2
    local frames=('⠋' '⠙' '⠹' '⠸' '⠼' '⠴' '⠦' '⠧' '⠇' '⠏')
    local log_file; log_file="$(mktemp)"
    ("$@") >"$log_file" 2>&1 &
    local pid=$! idx=0
    while kill -0 "$pid" 2>/dev/null; do
        if [[ -t 1 ]]; then
            printf "\r  %s%s%s %s..." "$C_SKY" "${frames[$idx]}" "$C_RESET" "$label"
            idx=$(( (idx + 1) % ${#frames[@]} ))
        fi
        sleep 0.08
    done
    if wait "$pid"; then
        printf "\r\033[K"
        draw_progress "$pct" "$label"
        printf " %s✓%s\n" "$C_OK" "$C_RESET"
        rm -f "$log_file"
    else
        printf "\r\033[K  %s✗ %s failed:%s\n" "$C_ERR" "$label" "$C_RESET"
        cat "$log_file" >&2; rm -f "$log_file"; exit 1
    fi
}

printf "\n  %s%s✦ HyprPilot Installer (macOS)%s\n" "$C_BOLD" "$C_BRAND" "$C_RESET"
printf "  %s──────────────────────────────────────────────%s\n" "$C_DIM" "$C_RESET"

# Determine standard macOS bin & Applications dirs
if [[ -d "/opt/homebrew/bin" && -w "/opt/homebrew/bin" ]]; then
    BIN_DIR="/opt/homebrew/bin"
elif [[ -d "/usr/local/bin" && -w "/usr/local/bin" ]]; then
    BIN_DIR="/usr/local/bin"
else
    BIN_DIR="${HOME}/.local/bin"
fi

if [[ -w "/Applications" ]]; then
    APP_BUNDLE="/Applications/HyprPilot.app"
else
    APP_BUNDLE="${HOME}/Applications/HyprPilot.app"
fi

if [[ "$UNINSTALL" == "true" ]]; then
    rm -f "${BIN_DIR}/hyprpilot" "${BIN_DIR}/hyprpilot-tui" \
          "${BIN_DIR}/hyprpilot-toggle" "${BIN_DIR}/hyprpilotd"
    rm -rf "$APP_BUNDLE"
    printf "  %s✓ HyprPilot removed from %s and %s.%s\n\n" "$C_OK" "$BIN_DIR" "$APP_BUNDLE" "$C_RESET"
    exit 0
fi

# Locate or download archive
SRC_DIR="$SCRIPT_DIR"
TMP_DL=""
trap '[[ -n "$TMP_DL" ]] && rm -rf "$TMP_DL"' EXIT

if [[ ! -f "${SRC_DIR}/hyprpilot" ]]; then
    TMP_DL="$(mktemp -d)"
    ARCH="$(uname -m)"; [[ "$ARCH" == "arm64" ]] && ARCH="aarch64"
    TAR_NAME="hyprpilot-macos-${ARCH}.tar.gz"
    TAR_URL="https://github.com/${REPO}/releases/latest/download/${TAR_NAME}"
    SUM_URL="https://github.com/${REPO}/releases/latest/download/SHA256SUMS.txt"
    dl_mac() {
        curl -fsSL "$TAR_URL" -o "${TMP_DL}/${TAR_NAME}"
        if curl -fsSL "$SUM_URL" -o "${TMP_DL}/SHA256SUMS.txt" 2>/dev/null; then
            local expected
            expected="$(grep "  ${TAR_NAME}$" "${TMP_DL}/SHA256SUMS.txt" | awk '{print $1}' | head -n1)"
            if [[ -n "$expected" ]]; then
                local actual
                actual="$(shasum -a 256 "${TMP_DL}/${TAR_NAME}" | awk '{print $1}')"
                if [[ "$actual" != "$expected" ]]; then
                    echo "SHA-256 checksum mismatch for ${TAR_NAME}!" >&2
                    return 1
                fi
            fi
        fi
        tar -xzf "${TMP_DL}/${TAR_NAME}" -C "$TMP_DL"
    }
    run_step 25 "Downloading & verifying latest macOS release (${ARCH})" dl_mac
    SRC_DIR="$(find "$TMP_DL" -maxdepth 2 -name hyprpilot -type f -exec dirname {} \; | head -n1)"
else
    draw_progress 25 "Using local release bundle"
    printf " %s✓%s\n" "$C_OK" "$C_RESET"
fi

# Check Homebrew GTK4 + Libadwaita runtime
check_brew_deps() {
    if command -v brew >/dev/null 2>&1; then
        brew list gtk4 >/dev/null 2>&1 || brew install gtk4
        brew list libadwaita >/dev/null 2>&1 || brew install libadwaita
    fi
}
if command -v brew >/dev/null 2>&1; then
    run_step 50 "Verifying Homebrew GTK4 & Libadwaita" check_brew_deps
else
    printf "  %s! Homebrew not found:%s install it from https://brew.sh then run:\n" "$C_WARN" "$C_RESET"
    printf "    brew install gtk4 libadwaita poppler\n"
fi

# Install binaries
install_bins() {
    mkdir -p "$BIN_DIR"
    for bin in hyprpilot hyprpilot-tui hyprpilot-toggle hyprpilotd; do
        if [[ -f "${SRC_DIR}/${bin}" ]]; then
            install -m755 "${SRC_DIR}/${bin}" "${BIN_DIR}/${bin}"
        fi
    done
}
run_step 75 "Installing binaries to ${BIN_DIR}" install_bins

# Create HyprPilot.app bundle
create_app_bundle() {
    mkdir -p "${APP_BUNDLE}/Contents/MacOS" "${APP_BUNDLE}/Contents/Resources"
    cat > "${APP_BUNDLE}/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>HyprPilot</string>
  <key>CFBundleDisplayName</key><string>HyprPilot</string>
  <key>CFBundleIdentifier</key><string>dev.noor.HyprPilot</string>
  <key>CFBundleExecutable</key><string>hyprpilot-launcher</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF
    cat > "${APP_BUNDLE}/Contents/MacOS/hyprpilot-launcher" <<EOF
#!/usr/bin/env bash
export PATH="/opt/homebrew/bin:/usr/local/bin:\$HOME/.local/bin:\$PATH"
exec "${BIN_DIR}/hyprpilot" "\$@"
EOF
    chmod +x "${APP_BUNDLE}/Contents/MacOS/hyprpilot-launcher"
}
run_step 90 "Creating ${APP_BUNDLE}" create_app_bundle

# Configure default shortcuts (skhd if present, plus guidance)
KEYBIND_NOTE="Add shortcuts in System Settings > Keyboard or skhd"
configure_mac_keys() {
    local skhd_rc="${HOME}/.skhdrc"
    if command -v skhd >/dev/null 2>&1; then
        touch "$skhd_rc"
        if ! grep -q "hyprpilot-toggle" "$skhd_rc" 2>/dev/null; then
            {
                echo ""
                echo "# HyprPilot shortcuts (added by HyprPilot installer)"
                echo "alt - space : ${BIN_DIR}/hyprpilot-toggle --tui"
                echo "cmd + shift - space : ${BIN_DIR}/hyprpilot-toggle"
            } >> "$skhd_rc"
            skhd --reload >/dev/null 2>&1 || true
        fi
        KEYBIND_NOTE="skhd bound (TUI: Option+Space, GUI: Cmd+Shift+Space)"
    fi
}
run_step 100 "Configuring macOS shortcuts" configure_mac_keys

printf "\n  %s%s✓ HyprPilot installed on macOS!%s\n\n" "$C_BOLD" "$C_OK" "$C_RESET"
printf "  %sBinaries:%s    %s\n" "$C_DIM" "$C_RESET" "$BIN_DIR"
printf "  %sApp Bundle:%s  %s\n" "$C_DIM" "$C_RESET" "$APP_BUNDLE"
printf "  %sShortcuts:%s   %s\n" "$C_DIM" "$C_RESET" "$KEYBIND_NOTE"
printf "  %sTip:%s         macOS reserves Cmd+Space for Spotlight; use skhd or Raycast/Shortcuts\n" "$C_WARN" "$C_RESET"
printf "               to bind '%s/hyprpilot-toggle' (GUI) and '--tui' (Alt+Space).\n\n" "$BIN_DIR"

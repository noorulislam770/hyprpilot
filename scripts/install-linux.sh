#!/usr/bin/env bash
set -euo pipefail

# ==============================================================================
#  HyprPilot — Animated Linux Installer (Arch, Ubuntu, Debian, Fedora, etc.)
#  Installs hyprpilot, hyprpilot-tui, hyprpilot-toggle, hyprpilotd, desktop
#  entries, icons, and binds default shortcuts:
#    - GUI: Super + Space
#    - TUI: Alt + Space
# ==============================================================================

REPO="noorulislam770/hyprpilot"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" 2>/dev/null && pwd || pwd)"

MODE="auto"       # auto | user | system
AUTO_YES=false
UNINSTALL=false
SKIP_KEYS=false

for arg in "$@"; do
    case "$arg" in
        --user)      MODE="user" ;;
        --system)    MODE="system" ;;
        -y|--yes)    AUTO_YES=true ;;
        --uninstall) UNINSTALL=true ;;
        --no-keys)   SKIP_KEYS=true ;;
        -h|--help)
            cat <<'EOF'
HyprPilot Linux Installer

USAGE:
  ./install.sh [OPTIONS]

OPTIONS:
  --user       Install to ~/.local/bin (no sudo required)
  --system     Install to /usr/local/bin (system-wide, requires sudo/root)
  -y, --yes    Non-interactive mode (accept defaults)
  --no-keys    Skip desktop keybinding setup
  --uninstall  Remove installed HyprPilot binaries & desktop entries
  -h, --help   Show this help
EOF
            exit 0
            ;;
    esac
done

# --- ANSI TUI Helpers ---------------------------------------------------------
if [[ -t 1 ]]; then
    C_RESET=$'\033[0m'
    C_BOLD=$'\033[1m'
    C_DIM=$'\033[2m'
    C_BRAND=$'\033[38;2;217;119;87m'
    C_SKY=$'\033[38;2;105;190;225m'
    C_OK=$'\033[38;2;118;208;152m'
    C_WARN=$'\033[38;2;232;186;98m'
    C_ERR=$'\033[38;2;235;111;146m'
else
    C_RESET=""; C_BOLD=""; C_DIM=""; C_BRAND=""; C_SKY=""; C_OK=""; C_WARN=""; C_ERR=""
fi

draw_banner() {
    printf "\n"
    printf "%s%s  ✦ HyprPilot Installer (Linux)%s\n" "$C_BOLD" "$C_BRAND" "$C_RESET"
    printf "%s  ──────────────────────────────────────────────%s\n" "$C_DIM" "$C_RESET"
}

draw_progress() {
    local pct="$1"
    local label="$2"
    local width=26
    local filled=$(( pct * width / 100 ))
    local empty=$(( width - filled ))
    local bar_fill=""
    local bar_empty=""
    for ((i = 0; i < filled; i++)); do bar_fill+="█"; done
    for ((i = 0; i < empty; i++)); do bar_empty+="░"; done
    printf "\r  %s[%s%s%s]%s %3d%%  %s%-36s%s" \
        "$C_DIM" "$C_BRAND" "$bar_fill" "$C_DIM$bar_empty" "$C_RESET" \
        "$pct" "$C_SKY" "$label" "$C_RESET"
}

run_step() {
    local pct="$1"
    local label="$2"
    shift 2
    local frames=('⠋' '⠙' '⠹' '⠸' '⠼' '⠴' '⠦' '⠧' '⠇' '⠏')
    local log_file
    log_file="$(mktemp)"

    ("$@") >"$log_file" 2>&1 &
    local pid=$!
    local idx=0
    while kill -0 "$pid" 2>/dev/null; do
        if [[ -t 1 ]]; then
            printf "\r  %s%s%s %s..." "$C_SKY" "${frames[$idx]}" "$C_RESET" "$label"
            idx=$(( (idx + 1) % ${#frames[@]} ))
        fi
        sleep 0.08
    done

    if wait "$pid"; then
        if [[ -t 1 ]]; then
            printf "\r\033[K"
            draw_progress "$pct" "$label"
            printf " %s✓%s\n" "$C_OK" "$C_RESET"
        else
            printf "  [OK] %s\n" "$label"
        fi
        rm -f "$log_file"
    else
        printf "\r\033[K  %s✗ %s failed:%s\n" "$C_ERR" "$label" "$C_RESET"
        cat "$log_file" >&2
        rm -f "$log_file"
        exit 1
    fi
}

# --- Resolve Install Directories ----------------------------------------------
if [[ "$MODE" == "auto" ]]; then
    if [[ "$(id -u)" -eq 0 ]]; then
        MODE="system"
    else
        MODE="user"
    fi
fi

if [[ "$MODE" == "system" ]]; then
    BIN_DIR="/usr/local/bin"
    APP_DIR="/usr/share/applications"
    ICON_DIR="/usr/share/icons/hicolor/scalable/apps"
else
    BIN_DIR="${HOME}/.local/bin"
    APP_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
    ICON_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/scalable/apps"
fi

draw_banner

if [[ "$UNINSTALL" == "true" ]]; then
    printf "  %sUninstalling HyprPilot from %s...%s\n\n" "$C_WARN" "$BIN_DIR" "$C_RESET"
    rm -f "${BIN_DIR}/hyprpilot" "${BIN_DIR}/hyprpilot-tui" \
          "${BIN_DIR}/hyprpilot-toggle" "${BIN_DIR}/hyprpilotd" \
          "${APP_DIR}/dev.noor.HyprPilot.desktop" \
          "${APP_DIR}/dev.noor.HyprPilotTui.desktop" \
          "${ICON_DIR}/dev.noor.HyprPilot.svg"
    printf "  %s✓ HyprPilot removed cleanly.%s\n\n" "$C_OK" "$C_RESET"
    exit 0
fi

# --- Locate or Download Release Binaries --------------------------------------
SRC_DIR="$SCRIPT_DIR"
TMP_DL=""
cleanup() { [[ -n "$TMP_DL" ]] && rm -rf "$TMP_DL"; }
trap cleanup EXIT

if [[ ! -f "${SRC_DIR}/hyprpilot" || ! -f "${SRC_DIR}/hyprpilot-tui" ]]; then
    TMP_DL="$(mktemp -d)"
    ARCH="$(uname -m)"
    TAR_URL="https://github.com/${REPO}/releases/latest/download/hyprpilot-linux-${ARCH}.tar.gz"
    SUM_URL="https://github.com/${REPO}/releases/latest/download/SHA256SUMS.txt"

    download_release() {
        curl -fsSL "$TAR_URL" -o "${TMP_DL}/hyprpilot-linux-${ARCH}.tar.gz"
        if curl -fsSL "$SUM_URL" -o "${TMP_DL}/SHA256SUMS.txt" 2>/dev/null; then
            (cd "$TMP_DL" && sha256sum -c --ignore-missing SHA256SUMS.txt)
        fi
        tar -xzf "${TMP_DL}/hyprpilot-linux-${ARCH}.tar.gz" -C "$TMP_DL"
    }
    run_step 25 "Downloading latest release (${ARCH})" download_release
    SRC_DIR="$(find "$TMP_DL" -maxdepth 2 -name hyprpilot -type f -exec dirname {} \; | head -n1)"
    if [[ -z "$SRC_DIR" ]]; then
        printf "  %s✗ Could not locate extracted binaries.%s\n" "$C_ERR" "$C_RESET" >&2
        exit 1
    fi
else
    draw_progress 20 "Using local release bundle"
    printf " %s✓%s\n" "$C_OK" "$C_RESET"
fi

# --- Install Binaries ---------------------------------------------------------
install_binaries() {
    mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"
    for bin in hyprpilot hyprpilot-tui hyprpilot-toggle hyprpilotd; do
        if [[ -f "${SRC_DIR}/${bin}" ]]; then
            install -Dm755 "${SRC_DIR}/${bin}" "${BIN_DIR}/${bin}"
        fi
    done
    if [[ -f "${SRC_DIR}/dev.noor.HyprPilot.svg" ]]; then
        install -Dm644 "${SRC_DIR}/dev.noor.HyprPilot.svg" "${ICON_DIR}/dev.noor.HyprPilot.svg"
    fi
}
run_step 55 "Installing binaries to ${BIN_DIR}" install_binaries

# --- Install Desktop Entries --------------------------------------------------
install_desktop_entries() {
    cat > "${APP_DIR}/dev.noor.HyprPilot.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=HyprPilot
Comment=Lightweight AI Assistant with Native Streaming & Web Portals
Exec=${BIN_DIR}/hyprpilot
Icon=dev.noor.HyprPilot
Terminal=false
Categories=Utility;Development;Network;
StartupWMClass=dev.noor.HyprPilot
EOF

    cat > "${APP_DIR}/dev.noor.HyprPilotTui.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=HyprPilot TUI
Comment=Terminal AI Assistant & Multi-Format Preview Engine
Exec=${BIN_DIR}/hyprpilot-toggle --tui
Icon=dev.noor.HyprPilot
Terminal=false
Categories=Utility;Development;ConsoleOnly;
EOF

    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
    fi
}
run_step 75 "Installing desktop entries & icon" install_desktop_entries

# --- Bind Default Shortcuts (GUI: Super+Space, TUI: Alt+Space) ----------------
KEYBIND_NOTE="Skipped (--no-keys)"
if [[ "$SKIP_KEYS" == "false" ]]; then
    configure_keybindings() {
        local cfg_dir="${XDG_CONFIG_HOME:-$HOME/.config}/hyprpilot"
        local cfg_file="${cfg_dir}/config.toml"
        mkdir -p "$cfg_dir"
        if [[ ! -f "$cfg_file" ]]; then
            cat > "$cfg_file" <<'EOF'
toggle_hotkey = "SUPER + SPACE"
tui_toggle_hotkey = "ALT + SPACE"
EOF
        fi

        if [[ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ]]; then
            "${BIN_DIR}/hyprpilot" --install-hyprland >/dev/null 2>&1 || true
            KEYBIND_NOTE="Hyprland bound (GUI: Super+Space, TUI: Alt+Space)"
        elif command -v gsettings >/dev/null 2>&1 && [[ "${XDG_CURRENT_DESKTOP:-}" == *GNOME* ]]; then
            local base="org.gnome.settings-daemon.plugins.media-keys"
            local path_gui="/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/hyprpilot-gui/"
            local path_tui="/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/hyprpilot-tui/"
            local existing
            existing="$(gsettings get "$base" custom-keybindings 2>/dev/null || echo "@as []")"
            local updated
            updated="$(python3 - "$existing" "$path_gui" "$path_tui" <<'PY'
import ast, sys
raw, p1, p2 = sys.argv[1], sys.argv[2], sys.argv[3]
raw = raw.replace("@as ", "")
try:
    items = list(ast.literal_eval(raw))
except Exception:
    items = []
for p in (p1, p2):
    if p not in items:
        items.append(p)
print(repr(items))
PY
)"
            gsettings set "$base" custom-keybindings "$updated" || true
            gsettings set "${base}.custom-keybinding:${path_gui}" name "HyprPilot GUI" || true
            gsettings set "${base}.custom-keybinding:${path_gui}" command "${BIN_DIR}/hyprpilot-toggle" || true
            gsettings set "${base}.custom-keybinding:${path_gui}" binding "<Super>space" || true
            gsettings set "${base}.custom-keybinding:${path_tui}" name "HyprPilot TUI" || true
            gsettings set "${base}.custom-keybinding:${path_tui}" command "${BIN_DIR}/hyprpilot-toggle --tui" || true
            gsettings set "${base}.custom-keybinding:${path_tui}" binding "<Alt>space" || true
            KEYBIND_NOTE="GNOME bound (GUI: Super+Space, TUI: Alt+Space)"
        else
            KEYBIND_NOTE="Bind '${BIN_DIR}/hyprpilot-toggle' (Super+Space) & '--tui' (Alt+Space) in your DE"
        fi
    }
    run_step 100 "Configuring default shortcuts (Super+Space / Alt+Space)" configure_keybindings
else
    draw_progress 100 "Installation complete"
    printf " %s✓%s\n" "$C_OK" "$C_RESET"
fi

# --- Summary ------------------------------------------------------------------
printf "\n"
printf "  %s%s✓ HyprPilot installed successfully!%s\n\n" "$C_BOLD" "$C_OK" "$C_RESET"
printf "  %sBinaries:%s   %s\n" "$C_DIM" "$C_RESET" "$BIN_DIR"
printf "  %sShortcuts:%s  %s\n" "$C_DIM" "$C_RESET" "$KEYBIND_NOTE"
if [[ ":${PATH}:" != *":${BIN_DIR}:"* ]]; then
    printf "  %sNote:%s       Add %s to your PATH:\n" "$C_WARN" "$C_RESET" "$BIN_DIR"
    printf "              export PATH=\"%s:\$PATH\"\n" "$BIN_DIR"
fi
printf "\n  %sRun:%s  hyprpilot        (GUI)   |   hyprpilot-tui  (Terminal)\n\n" "$C_SKY" "$C_RESET"

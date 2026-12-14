#!/usr/bin/env bash
set -euo pipefail

# ==============================================================================
#  HyprPilot — Animated Linux Installer (Arch, Ubuntu, Debian, Fedora, etc.)
#  Installs hyprpilot, hyprpilot-tui, hyprpilot-toggle, hyprpilotd, desktop
#  entries, icons, and binds default shortcuts. On systems too old for the GTK
#  GUI (glibc < 2.39, e.g. Ubuntu 22.04) it installs the TUI-only bundle and
#  both shortcuts open the TUI:
#    - GUI: Super + Space
#    - TUI: Alt + Space
# ==============================================================================

REPO="noorulislam770/hyprpilot"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" 2>/dev/null && pwd || pwd)"

MODE="auto"       # auto | user | system
AUTO_YES=false
UNINSTALL=false
SKIP_KEYS=false
TUI_ONLY=false

# glibc of the oldest supported GUI build host (Ubuntu 24.04). Older systems get
# the TUI-only bundle, built on Ubuntu 22.04 (glibc 2.35).
GUI_MIN_GLIBC="2.39"

for arg in "$@"; do
    case "$arg" in
        --user)      MODE="user" ;;
        --system)    MODE="system" ;;
        -y|--yes)    AUTO_YES=true ;;
        --uninstall) UNINSTALL=true ;;
        --no-keys)   SKIP_KEYS=true ;;
        --tui-only)  TUI_ONLY=true ;;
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
  --tui-only   Install only the terminal client, daemon and toggle (no GTK GUI).
               Chosen automatically on systems older than glibc 2.39
               (e.g. Ubuntu 22.04).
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
# Must return 0: the EXIT trap's status becomes the script's exit status.
cleanup() { if [[ -n "$TMP_DL" ]]; then rm -rf "$TMP_DL"; fi; }
trap cleanup EXIT

# Prints the system glibc version (e.g. "2.35"), or nothing if it cannot be read.
glibc_version() {
    getconf GNU_LIBC_VERSION 2>/dev/null | awk '{print $2}'
}

# True when version $1 >= version $2.
version_ge() {
    [[ "$(printf '%s\n%s\n' "$2" "$1" | sort -V | head -n1)" == "$2" ]]
}

# True when the binary loads and runs on this system (catches missing shared
# libraries and too-new glibc symbol versions).
binary_runs() {
    [[ -x "$1" ]] && "$1" --version >/dev/null 2>&1
}

SYS_GLIBC="$(glibc_version)"
if [[ "$TUI_ONLY" == "false" && -n "$SYS_GLIBC" ]] && ! version_ge "$SYS_GLIBC" "$GUI_MIN_GLIBC"; then
    TUI_ONLY=true
    TUI_REASON="glibc ${SYS_GLIBC} is older than ${GUI_MIN_GLIBC}"
fi

if [[ ! -f "${SRC_DIR}/hyprpilot-tui" ]]; then
    TMP_DL="$(mktemp -d)"
    ARCH="$(uname -m)"

    download_release() {
        local asset="hyprpilot-linux-${ARCH}.tar.gz"
        [[ "$TUI_ONLY" == "true" ]] && asset="hyprpilot-linux-${ARCH}-tui.tar.gz"
        local base="https://github.com/${REPO}/releases/latest/download"
        rm -rf "${TMP_DL:?}"/*
        curl -fsSL "${base}/${asset}" -o "${TMP_DL}/${asset}"
        if curl -fsSL "${base}/SHA256SUMS.txt" -o "${TMP_DL}/SHA256SUMS.txt" 2>/dev/null; then
            (cd "$TMP_DL" && sha256sum -c --ignore-missing SHA256SUMS.txt)
        fi
        tar -xzf "${TMP_DL}/${asset}" -C "$TMP_DL"
    }
    locate_extracted() {
        find "$TMP_DL" -maxdepth 2 -name hyprpilot-tui -type f -exec dirname {} \; | head -n1
    }

    if [[ "$TUI_ONLY" == "true" ]]; then
        run_step 25 "Downloading TUI-only release (${ARCH})" download_release
    else
        run_step 25 "Downloading latest release (${ARCH})" download_release
    fi
    SRC_DIR="$(locate_extracted)"

    # The full bundle may still need newer libraries than this system has.
    # In that case, retry with the TUI-only bundle.
    if [[ "$TUI_ONLY" == "false" && -n "$SRC_DIR" ]] && ! binary_runs "${SRC_DIR}/hyprpilot-tui"; then
        TUI_ONLY=true
        TUI_REASON="the full build does not run on this system"
        run_step 30 "Downloading TUI-only release (${ARCH})" download_release
        SRC_DIR="$(locate_extracted)"
    fi
    if [[ -z "$SRC_DIR" ]]; then
        printf "  %s✗ Could not locate extracted binaries.%s\n" "$C_ERR" "$C_RESET" >&2
        exit 1
    fi
else
    draw_progress 20 "Using local release bundle"
    printf " %s✓%s\n" "$C_OK" "$C_RESET"
fi

if ! binary_runs "${SRC_DIR}/hyprpilot-tui"; then
    printf "  %s✗ hyprpilot-tui does not run on this system:%s\n" "$C_ERR" "$C_RESET" >&2
    "${SRC_DIR}/hyprpilot-tui" --version >&2 || true
    exit 1
fi

# Install the GUI only if it is present, wanted, and actually loads here.
INSTALL_GUI=false
if [[ "$TUI_ONLY" == "false" && -f "${SRC_DIR}/hyprpilot" ]]; then
    if binary_runs "${SRC_DIR}/hyprpilot"; then
        INSTALL_GUI=true
    else
        TUI_REASON="the GUI's GTK4/libadwaita libraries are missing or too old"
    fi
fi

# --- Install Binaries ---------------------------------------------------------
install_binaries() {
    mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"
    local bins=(hyprpilot-tui hyprpilot-toggle hyprpilotd)
    [[ "$INSTALL_GUI" == "true" ]] && bins=(hyprpilot "${bins[@]}")
    for bin in "${bins[@]}"; do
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
    if [[ "$INSTALL_GUI" == "true" ]]; then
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
    fi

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
# Decide the desktop and summary text here: run_step runs each step in a
# subshell, so variables set inside configure_keybindings never reach the summary.
KEYBIND_NOTE="Skipped (--no-keys)"
SUPER_SPACE_CONFLICT=false
if [[ "$INSTALL_GUI" == "true" ]]; then
    GUI_KEY_LABEL="GUI: Super+Space, TUI: Alt+Space"
else
    GUI_KEY_LABEL="Super+Space and Alt+Space both open the TUI"
fi
KEY_DESKTOP="other"
if [[ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ]]; then
    KEY_DESKTOP="hyprland"
elif command -v gsettings >/dev/null 2>&1 && [[ "${XDG_CURRENT_DESKTOP:-}" == *GNOME* ]]; then
    KEY_DESKTOP="gnome"
fi

if [[ "$SKIP_KEYS" == "false" ]]; then
    case "$KEY_DESKTOP" in
        hyprland)
            if [[ "$INSTALL_GUI" == "true" ]]; then
                KEYBIND_NOTE="Hyprland bound (${GUI_KEY_LABEL})"
            else
                KEYBIND_NOTE="Add 'bind = SUPER, SPACE, exec, ${BIN_DIR}/hyprpilot-toggle --tui' to your Hyprland config"
            fi
            ;;
        gnome)
            KEYBIND_NOTE="GNOME bound (${GUI_KEY_LABEL})"
            # GNOME binds Super+Space to "switch input source" by default, and
            # that binding wins. Report it instead of changing keyboard settings.
            if gsettings get org.gnome.desktop.wm.keybindings switch-input-source 2>/dev/null \
                | grep -qi "'<Super>space'"; then
                SUPER_SPACE_CONFLICT=true
            fi
            ;;
        *)
            KEYBIND_NOTE="Bind '${BIN_DIR}/hyprpilot-toggle' (Super+Space) & '--tui' (Alt+Space) in your DE"
            ;;
    esac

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

        if [[ "$KEY_DESKTOP" == "hyprland" && "$INSTALL_GUI" == "true" ]]; then
            "${BIN_DIR}/hyprpilot" --install-hyprland >/dev/null 2>&1 || true
        elif [[ "$KEY_DESKTOP" == "gnome" ]]; then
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
            # Without the GUI, hyprpilot-toggle falls back to the TUI by itself.
            gsettings set "$base" custom-keybindings "$updated" || true
            gsettings set "${base}.custom-keybinding:${path_gui}" name "HyprPilot GUI" || true
            gsettings set "${base}.custom-keybinding:${path_gui}" command "${BIN_DIR}/hyprpilot-toggle" || true
            gsettings set "${base}.custom-keybinding:${path_gui}" binding "<Super>space" || true
            gsettings set "${base}.custom-keybinding:${path_tui}" name "HyprPilot TUI" || true
            gsettings set "${base}.custom-keybinding:${path_tui}" command "${BIN_DIR}/hyprpilot-toggle --tui" || true
            gsettings set "${base}.custom-keybinding:${path_tui}" binding "<Alt>space" || true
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
if [[ "$INSTALL_GUI" == "true" ]]; then
    printf "  %sEdition:%s    GUI + TUI\n" "$C_DIM" "$C_RESET"
else
    printf "  %sEdition:%s    TUI only%s\n" "$C_DIM" "$C_RESET" "${TUI_REASON:+ (${TUI_REASON})}"
fi
printf "  %sShortcuts:%s  %s\n" "$C_DIM" "$C_RESET" "$KEYBIND_NOTE"
if [[ "$SUPER_SPACE_CONFLICT" == "true" ]]; then
    printf "  %sNote:%s       GNOME uses Super+Space to switch input sources, so the\n" "$C_WARN" "$C_RESET"
    printf "              HyprPilot shortcut may not fire. To use it for HyprPilot:\n"
    printf "              gsettings set org.gnome.desktop.wm.keybindings switch-input-source \"['XF86Keyboard']\"\n"
    printf "              (or keep Super+Space for input sources and use Alt+Space).\n"
fi
if [[ ":${PATH}:" != *":${BIN_DIR}:"* ]]; then
    printf "  %sNote:%s       Add %s to your PATH:\n" "$C_WARN" "$C_RESET" "$BIN_DIR"
    printf "              export PATH=\"%s:\$PATH\"\n" "$BIN_DIR"
fi
if [[ "$INSTALL_GUI" == "true" ]]; then
    printf "\n  %sRun:%s  hyprpilot        (GUI)   |   hyprpilot-tui  (Terminal)\n\n" "$C_SKY" "$C_RESET"
else
    printf "\n  %sRun:%s  hyprpilot-tui  (Terminal)\n\n" "$C_SKY" "$C_RESET"
fi

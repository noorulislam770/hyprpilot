#!/bin/sh
set -eu
mkdir -p /data
chown -R hyprpilot:hyprpilot /data
exec setpriv --reuid="$(id -u hyprpilot)" --regid="$(id -g hyprpilot)" --clear-groups /usr/local/bin/hyprpilot-telemetry-server

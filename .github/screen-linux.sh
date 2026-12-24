#!/usr/bin/env bash
# The tests with real windows, on a display of their own, and what they need of
# Ubuntu.
set -euo pipefail
sudo apt-get update
sudo apt-get install -y --no-install-recommends xvfb openbox x11-xkb-utils at-spi2-core dbus dbus-x11 \
  python3-gi gir1.2-gtk-3.0
exec linux/scripts/e2e.sh

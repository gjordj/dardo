#!/usr/bin/env bash
# Build Dardo-x86_64.AppImage out of what build.sh makes. Builds only; never
# uploads or publishes. No release has it yet.
#
#   linux/packaging/build-appimage.sh
#
# On Linux x86_64. Needs what build.sh needs, curl and sha256sum. What it
# downloads is pinned, and checked against its SHA-256 before use.
#
# Output: target/appimage/Dardo-x86_64.AppImage
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
HERE="$ROOT/linux/packaging"
OUT="$ROOT/target/appimage"
APPDIR="$OUT/Dardo.AppDir"
MADE="$ROOT/target/package/Dardo-for-Linux"

if [ "$(uname -s)-$(uname -m)" != "Linux-x86_64" ]; then
  echo "build-appimage.sh runs on Linux x86_64 only" >&2
  exit 2
fi

# name|url|sha256
TOOL="appimagetool-1.9.1-x86_64.AppImage|https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage|ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0"
RUNTIME="runtime-20251108-x86_64|https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64|2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d"

fetch() { # spec -> prints the local path, once it is what was pinned
  local name url sum file
  IFS='|' read -r name url sum <<<"$1"
  file="$OUT/cache/$name"
  mkdir -p "$OUT/cache"
  if [ ! -f "$file" ]; then
    curl --fail --location --proto '=https' --silent --show-error -o "$file.part" "$url" && mv "$file.part" "$file"
  fi
  if ! echo "$sum  $file" | sha256sum --check --status; then
    echo "$file is not what was pinned: delete it and try again" >&2
    return 1
  fi
  echo "$file"
}

echo "1/2 the program"
"$HERE/build.sh"
rm -rf -- "${APPDIR:?}"
mkdir -p "$APPDIR/usr/bin"
install -m 0755 "$MADE/dardo" "$APPDIR/usr/bin/dardo"
install -m 0755 "$HERE/AppRun" "$APPDIR/AppRun"
install -m 0644 "$HERE/ai.dardo.app.desktop" "$HERE/dardo.svg" "$ROOT/LICENSE" "$APPDIR/"

echo "2/2 the AppImage"
TOOL_PATH=$(fetch "$TOOL")
RUNTIME_PATH=$(fetch "$RUNTIME")
chmod +x "$TOOL_PATH"
# --appimage-extract-and-run: no FUSE needed on build machines.
ARCH=x86_64 "$TOOL_PATH" --appimage-extract-and-run --runtime-file "$RUNTIME_PATH" --no-appstream \
  "$APPDIR" "$OUT/Dardo-x86_64.AppImage"
sha256sum "$OUT/Dardo-x86_64.AppImage"
echo "built $OUT/Dardo-x86_64.AppImage (not published)"

#!/usr/bin/env bash
# Build Dardo-for-Linux.tar.gz, which people download. Builds only; never
# uploads or publishes.
#
#   linux/packaging/build.sh [--try]
#
# On Linux. Needs: cargo, libpipewire-0.3-dev and clang. What comes out runs
# where glibc is not older than on the machine that builds it. --try unpacks it
# and starts it there: without a screen, a key or a file of whoever builds it.
#
# Output: target/package/Dardo-for-Linux.tar.gz
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
HERE="$ROOT/linux/packaging"
OUT="$ROOT/target/package"
NAME=Dardo-for-Linux

if [ "$(uname -s)" != Linux ]; then
  echo "build.sh runs on Linux only" >&2
  exit 2
fi

# Panic locations name the checkout, the cargo registry and with them the
# home folder: all are mapped to neutral names. Whichever mapping wins for a
# path under two of them, no real one stays.
export RUSTFLAGS="--remap-path-prefix=$HOME=/build-home --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$ROOT=/dardo"
# Its own target dir: other RUSTFLAGS would build the normal one again.
export CARGO_TARGET_DIR="$ROOT/target/release-build"
cargo build --locked --release --manifest-path "$ROOT/Cargo.toml" -p dardo-linux --features pipewire

rm -rf -- "${OUT:?}"
mkdir -p "$OUT/$NAME"
install -m 0755 "$CARGO_TARGET_DIR/release/dardo-linux" "$OUT/$NAME/dardo"
install -m 0644 "$HERE/README.txt" "$HERE/ai.dardo.app.desktop" "$ROOT/LICENSE" "$OUT/$NAME/"
if grep -rlF --binary-files=text -e "$HOME" -e "$ROOT" "$OUT/$NAME"; then
  echo "these hold paths of this machine" >&2
  exit 1
fi
# Without the name of whoever builds it.
tar -C "$OUT" --owner=0 --group=0 --numeric-owner -czf "$OUT/$NAME.tar.gz" "$NAME"
echo "built $OUT/$NAME.tar.gz (not published)"

if [ "${1:-}" = --try ]; then
  AWAY=$(mktemp -d)
  trap 'rm -rf -- "${AWAY:?}"' EXIT
  tar -C "$AWAY" -xzf "$OUT/$NAME.tar.gz"
  start() {
    printf '\n$ dardo %s\n' "$*"
    env -i HOME="$AWAY" PATH=/usr/bin:/bin "$AWAY/$NAME/dardo" "$@"
  }
  start --version
  start doctor
  start --fake --yes --provider fake:demo --text "show me what you do"
fi

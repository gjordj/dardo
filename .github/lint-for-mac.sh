#!/usr/bin/env bash
# Clippy for a Mac, on a Linux, with what else it gets to hear. Lints build no
# program: what is C in the crates of others needs neither a compiler for the
# Mac nor what Apple gives with it, so `true` and `/` stand in for them.
set -euo pipefail
stand_in=$(mktemp -d)
printf '#!/bin/sh\necho /\n' > "$stand_in/xcrun"
chmod +x "$stand_in/xcrun"
export PATH="$stand_in:$PATH" SDKROOT=/
export CC_aarch64_apple_darwin=true CXX_aarch64_apple_darwin=true AR_aarch64_apple_darwin=true
rustup target add aarch64-apple-darwin
cargo clippy --locked --target aarch64-apple-darwin "$@" -- -D warnings
echo "- lints for the Mac: nothing to say about $*"

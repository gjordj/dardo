#!/bin/sh
# Everything that has to hold before a change goes in. With `lints`, all but the
# tests.
set -eu
cd "$(dirname "$0")"
lint() { cargo clippy --locked --all-targets "$@" -- -D warnings; }
all=--workspace
# The program for the Mac is empty anywhere else, and has not even a start.
[ "$(uname)" = Darwin ] || all="--workspace --exclude dardo-mac"

cargo fmt --all --check
lint $all
# What the whole workspace hides: a brain without the engine for speech models,
# and each program of the terminal alone.
lint -p dardo -p dardo-speech --no-default-features
lint -p dardo-linux -p dardo-windows
# And the app without what only its tests ask for.
[ "$(uname)" != Darwin ] || cargo clippy --locked -p dardo-mac -- -D warnings
[ "${1:-}" != lints ] || exit 0
# Not the examples, which the lints have seen. No comment holds a test.
cargo test --locked $all --tests --no-fail-fast

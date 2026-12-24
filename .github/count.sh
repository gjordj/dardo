#!/usr/bin/env bash
# Runs the tests of this system and counts which lines of our crates they reach:
# target/reached/lcov. The compiler does it, and the tools that come with it.
set -uo pipefail
case $(uname -s) in
  Darwin)
    # What has code of its own for a Mac.
    crates=$(sed -n -E 's/^name = "(dardo.*)"$/-p \1/p' mac/*/Cargo.toml)
    what="${crates//$'\n'/ } -p dardo-speech -p dardo-data -p dardo"
    screen=".github/screen-mac.sh $what"
    ;;
  *)
    what="--workspace --exclude dardo-mac --features dardo-linux/pipewire"
    screen=linux/scripts/e2e.sh
    ;;
esac
out=$PWD/target/reached
mkdir -p "$out"
# Only ours count. The crates of others stay as they came out of the cache.
printf '#!/bin/sh\nexec "$@" -C instrument-coverage\n' > "$out/rustc"
chmod +x "$out/rustc"
export RUSTC_WORKSPACE_WRAPPER=$out/rustc LLVM_PROFILE_FILE=$out/%4m.profraw

# One that fails is no reason to learn nothing. What only it reaches is missing.
.github/test.sh $what || echo "::warning::some tests failed"
$screen || echo "::warning::some tests on a real screen failed"

set -e
rustup component add llvm-tools
tools=$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin
# A process that was killed while it wrote leaves half a file.
"$tools/llvm-profdata" merge --failure-mode=all -sparse "$out"/*.profraw -o "$out/all"
programs=$(find target/debug target/debug/deps -maxdepth 1 -type f -perm -100 ! -name '*.so' ! -name '*.dylib')
"$tools/llvm-cov" export --format=lcov --instr-profile="$out/all" $(sed 's/^/-object /' <<< "$programs") |
  grep -E '^(SF|DA):' | sed "s|^SF:$PWD/|SF:|" > "$out/lcov"
echo "$(grep -c '^SF:' "$out/lcov") files"

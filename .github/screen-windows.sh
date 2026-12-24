#!/usr/bin/env bash
# The tests of the program on the desktop of this Windows. A process for each, for
# some of it Windows is told only once. And a second try for each: closing the
# capture of the screen crashes now and then.
set -uo pipefail
export DARDO_WINDOWS_E2E=1
e2e() { cargo test --locked -p dardo-windows --test e2e_windows -- "$@"; }
tests=$(e2e --list --format terse | tr -d '\r' | sed -n 's/: test$//p')
[ -n "$tests" ] || { echo "no test is listed"; exit 1; }
failed=
for test in $tests; do
  e2e --exact "$test" --nocapture && continue
  echo "::warning::$test failed the first time"
  e2e --exact "$test" --nocapture || failed="$failed $test"
done
[ -z "$failed" ] || { echo "failed:$failed"; exit 1; }

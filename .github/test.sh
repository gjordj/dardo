#!/usr/bin/env bash
# The tests, with what else cargo gets to hear, and at the end how many passed,
# how many failed, and which.
set -uo pipefail
said=$(mktemp)
# Who names one test program gets that one, and not all of them.
[[ " $* " == *" --test "* ]] || set -- --tests "$@"
cargo test --locked --no-fail-fast "$@" 2>&1 | tee "$said"
code=${PIPESTATUS[0]}
{
  awk '/^test result: / { p += $4; f += $6 } END { print p + 0 " passed, " f + 0 " failed" }' "$said"
  sed -n -E 's/^test (.*) \.\.\. FAILED$/- \1/p; s/^error: test failed, to rerun pass `(.*)`$/- in \1/p; s/^(error(\[.*)?: .*)$/- \1/p' "$said" | sort -u
} | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
exit "$code"

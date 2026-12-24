#!/usr/bin/env bash
# The tests that act on a Mac with nobody at it, each alone and for four minutes
# at most: two at once would take the front from each other. Cargo gets to hear
# what the tests before them told it, so it builds nothing again.
set -uo pipefail
said=$(mktemp)
programs=$(cargo test --locked --tests --no-run --message-format json "$@" 2> /dev/null |
  jq -r 'select(.executable != null and .target.kind == ["test"]) | "\(.manifest_path) \(.target.name) \(.executable)"')
code=0
for what in mac/program:own_windows mac/hands:{mac,tabs,cancels,scroll,settings,shortcuts} mac/eyes:{mac,on_top} \
  mac/stage:mac mac/update:mac; do
  folder=${what%:*} test=${what#*:} start=$SECONDS
  crate=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$folder/Cargo.toml" | head -n 1)
  [[ " $* " == *" -p $crate "* ]] || continue
  program=$(awk -v of="/$folder/Cargo.toml" -v test="$test" 'index($1, of) && $2 == test { print $3 }' <<< "$programs")
  # Into a file: a pipe would wait for whatever such a test leaves open.
  (cd "$folder" && DARDO_MAC=1 exec perl -e 'alarm 240; exec @ARGV' "${program:-not-built}") > "$said" 2>&1
  ended=$?
  echo "::group::$what"
  cat "$said"
  echo "::endgroup::"
  # It says so itself when it did nothing, as it does while the screen is locked.
  if [ "$ended" = 0 ] && ! grep -q '^left out: ' "$said"; then how=passed; else how="FAILED ($ended)" code=1; fi
  echo "- screen: $what $how after $((SECONDS - start)) s" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
done
exit "$code"

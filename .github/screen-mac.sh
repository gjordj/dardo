#!/usr/bin/env bash
# The tests that act on a Mac with nobody at it, each alone: two at once would
# take the front from each other. The number is how many seconds one may take,
# twice what it needs where all is well, or 30: one that hangs costs no more.
# Cargo gets to hear what the tests before them told it, so it builds nothing again.
set -uo pipefail
said=$(mktemp)
programs=$(cargo test --locked --tests --no-run --message-format json "$@" 2> /dev/null |
  jq -r 'select(.executable != null and .target.kind == ["test"]) | "\(.manifest_path) \(.target.name) \(.executable)"')
code=0
# Those of the dialogs end by themselves after 60 and say why.
for what in mac/program:own_windows:120 mac/hands:{mac:30,behind:30,tabs:30,cancels:90,scroll:60,settings:30,shortcuts:30} \
  mac/eyes:{mac:150,on_top:30} mac/stage:mac:30 mac/update:mac:30; do
  IFS=: read -r folder test limit <<< "$what"
  start=$SECONDS
  crate=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$folder/Cargo.toml" | head -n 1)
  [[ " $* " == *" -p $crate "* ]] || continue
  program=$(awk -v of="/$folder/Cargo.toml" -v test="$test" 'index($1, of) && $2 == test { print $3 }' <<< "$programs")
  # Into a file: a pipe would wait for whatever such a test leaves open.
  (cd "$folder" && DARDO_MAC=1 exec perl -e 'alarm shift; exec @ARGV or die "@ARGV: $!\n"' "$limit" "${program:-not-built}") > "$said" 2>&1
  ended=$?
  echo "::group::$folder:$test"
  cat "$said"
  echo "::endgroup::"
  # It says so itself when it did nothing, as it does while the screen is locked.
  if [ "$ended" = 0 ] && ! grep -q '^left out: ' "$said"; then how=passed
  elif [ "$ended" = 142 ]; then how="FAILED, it hangs and was ended" code=1
  else how="FAILED ($ended)" code=1; fi
  echo "- screen: $folder:$test $how after $((SECONDS - start)) s" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
done
exit "$code"

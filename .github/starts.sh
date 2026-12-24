#!/usr/bin/env bash
# The app as people get it, on a Mac that has never seen it: it starts, breaks
# nowhere, and is still there half a minute later. Whoever has Dardo gets the
# next one by itself, so one that does not start would leave them without.
#   starts.sh Dardo.app PICTURE    what is on the screen then goes to PICTURE
set -euo pipefail
program="$1/Contents/MacOS/Dardo" picture=$2
folder="$HOME/Library/Application Support/Dardo"
"$program" --version
"$program" &
dardo=$!
sleep 30
screencapture -x "$picture"
kill -0 "$dardo" || { echo "::error::It has ended by itself"; exit 1; }
[ ! -s "$folder/crashes.log" ] || { cat "$folder/crashes.log"; echo "::error::It broke"; exit 1; }
cat "$folder/diary.txt"
kill "$dardo"

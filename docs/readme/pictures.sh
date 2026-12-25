#!/bin/sh
# Draws every picture of the README, dark and light: docs/readme/pictures.sh [LANGUAGE ...]
# It takes Chrome, or another Chromium in $CHROME, and `brew install imagemagick webp`.
set -eu
cd "$(dirname "$0")"
chrome=${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}
work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT
[ $# -gt 0 ] || set -- $(ls texts | sed 's/\.md$//')

for language; do
  cargo run --quiet -p dardo-readme -- words "$language" > pictures/texts.js
  to=../../assets/readme/$language
  mkdir -p "$to"
  for look in dark light; do
    "$chrome" --headless --hide-scrollbars --allow-file-access-from-files --default-background-color=00000000 \
      --force-device-scale-factor=1.75 --window-size=960,12000 --virtual-time-budget=2500 \
      --user-data-dir="$work/chrome" --enable-logging=stderr --screenshot="$work/all.png" \
      "file://$PWD/pictures/page.html?look=$look&language=$language" > "$work/said" 2>&1
    # An error of the page is there, too: a text that is missing, a place that is not in the picture.
    if grep -i "uncaught" "$work/said"; then exit 1; fi
    sed -n 's/.*picture \([a-z]*\) \([0-9x+]*\)".*/\1 \2/p' "$work/said" > "$work/places"
    [ -s "$work/places" ] || { cat "$work/said"; exit 1; }
    while read -r name place; do
      magick "$work/all.png" -crop "$place" +repage "$work/one.png"
      cwebp -quiet -q 86 "$work/one.png" -o "$to/$name-$look.webp"
    done < "$work/places"
  done
done

#!/usr/bin/env bash
# A table of our files, from what count.sh found on each system: how many lines
# of code each has, how many of them some test reaches, and which ones none does.
# What is there only for tests is not counted.
set -euo pipefail
tab=$'\t'
# "mod x;" under #[cfg(test)]: that file and those of its folder.
for_tests=$(git grep -A1 -E '^#\[cfg\((test|any\(test, feature = "testing"\))\)\]' -- '*.rs' |
  sed -n -E 's/^(.*)\.rs-(pub(\(crate\))? )?mod ([a-z_]+);$/\1 \4/p' | sed -E 's#/(lib|main|mod) #/#; s# #/#')
rows=$(awk -v for_tests="${for_tests//$'\n'/ }" '
  function ours(file,  n, names, i) {
    if (file ~ /^\// || file ~ /(^|\/)tests\//) return 0
    n = split(for_tests, names, " ")
    for (i = 1; i <= n; i++) if (file == names[i] ".rs" || index(file, names[i] "/") == 1) return 0
    return 1
  }
  # The line of a file where its tests begin.
  function code_ends(file,  n, line, before) {
    while ((getline line < file) > 0) {
      n++
      if (before == "#[cfg(test)]" && line ~ /^(pub(\(crate\))? )?mod [a-z_]+ \{$/) { n--; break }
      before = line
    }
    close(file)
    return n + 1
  }
  /^SF:/ { file = substr($0, 4); if (!(file in end)) end[file] = ours(file) ? code_ends(file) : 0 }
  /^DA:/ {
    split(substr($0, 4), line, ","); n = line[1] + 0
    if (n >= end[file]) next
    if (!((file, n) in times)) lines[file]++
    times[file, n] += line[2]
    if (n > last[file]) last[file] = n
  }
  END {
    for (file in lines) {
      missing = from = 0; where = ""
      for (n = 1; n <= last[file] + 1; n++) {
        if (n <= last[file] && !((file, n) in times)) continue  # no code in it
        if (n <= last[file] && times[file, n] == 0) { missing++; if (!from) from = n; to = n }
        else if (from) { where = where (where == "" ? "" : ", ") from (to > from ? "-" to : ""); from = 0 }
      }
      print missing "\t" lines[file] "\t" file "\t" where
    }
  }' "$@")

echo "| Folder | Lines | Reached | |"
echo "|---|---:|---:|---:|"
awk -F "$tab" '
  function row(name, lines, missing) {
    printf "| %s | %d | %d | %d %% |\n", name, lines, lines - missing, 100 * (lines - missing) / lines | "LC_ALL=C sort"
  }
  { split($3, part, "/"); name = part[2] == "src" ? part[1] : part[1] "/" part[2]; missing[name] += $1; lines[name] += $2; m += $1; l += $2 }
  END { row("**all**", l, m); for (name in lines) row(name, lines[name], missing[name]) }' <<< "$rows"
echo
echo "| File | Lines | Reached | Not reached |"
echo "|---|---:|---:|---|"
sort -t "$tab" -k 1,1nr -k 3,3 <<< "$rows" | awk -F "$tab" '{ printf "| %s | %d | %d | %s |\n", $3, $2, $2 - $1, $4 }'

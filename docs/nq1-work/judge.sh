#!/bin/bash
# judge.sh file.tex : 先頭が「T 」「F 」の行を流し、期待とちがう行だけを出す
cd "$(dirname "$0")"
O=${OUT:-/tmp}
BIN=${BIN:-/home/user/graphploter/core/target/fasttest/examples/row_answers}
b=$(basename "$1" .tex)
grep '^[TF] ' "$1" | cut -c3- > "$O/$b.rows.tex"
grep '^[TF] ' "$1" | cut -c1 > "$O/$b.want"
node --experimental-strip-types --no-warnings conv.mjs "$O/$b.rows.tex" "$O/$b.txt" || exit 1
"$BIN" "$O/$b.txt" "$O/$b.out" 4 20 >/dev/null 2>&1
paste -d '\t' "$O/$b.want" "$O/$b.out" | awk -F'\t' '
  { g = ($3 ~ /（真）/) ? "T" : ($3 ~ /（偽）/) ? "F" : "?"; if (g == $1) ok++; else { if (g == "?") unk++; else bad++; print (g == "?" ? "-- " : "XX ") $1 "→" g " " $2 "\n      " substr($3, 1, 260) } }
  END { printf "合う %d・逆 %d・答えなし %d\n", ok, bad, unk }'

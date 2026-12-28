#!/bin/bash
# run.sh file.tex [old] : LaTeX の行 → エンジンの文 → 答え
cd "$(dirname "$0")"
node --experimental-strip-types --no-warnings conv.mjs $1 $1.txt $2 || exit 1
/home/user/graphploter/core/target/fasttest/examples/row_answers $1.txt $1.out 4 60 >/dev/null 2>&1
paste -d '\n' <(grep -v '^#' $1 | grep -v '^\s*$') <(awk -F'\t' '{print "   > "$1"\n   = "substr($2,1,420) ($3!=""?"  E:"$3:"")}' $1.out | paste - - -d '\r') | tr '\r' '\n'

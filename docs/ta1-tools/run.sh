#!/bin/bash
# run.sh file.tex [binary]: 画面と同じく、定義の一覧に自分の行も入れて流す
S=$(dirname "$0"); B=${2:-$S/../../core/target/fasttest/examples/row_answers}
node --experimental-strip-types --no-warnings $S/conv.mjs $1 | awk -F' ; ' '{print $0 " ; " $NF}' > /tmp/ta1.txt
$B /tmp/ta1.txt /tmp/ta1.tsv 4 60 >/dev/null 2>&1
paste <(grep -v '^%%' $1 | grep -v '^ *$') <(cut -f2- /tmp/ta1.tsv)

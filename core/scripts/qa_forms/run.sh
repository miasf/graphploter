#!/bin/sh
# 検算を 1 回流す: ./run.sh 種 1組の数 [組の名前…]（結果は $QA_OUT、無ければ一時の置き場）。
# 先に core/ で cargo build --profile fasttest --example row_answers。sympy（pip）が要る。
# 文への変換と突き合わせは qa_logic の台本をそのまま使う
set -e
here=$(cd "$(dirname "$0")" && pwd)
out=${QA_OUT:-$(mktemp -d)}
python3 "$here/gen.py" "$@" > "$out/$1.tsv"
node --experimental-strip-types --no-warnings "$here/../qa_logic/to_text.mjs" "$out/$1.tsv" "$out/$1.txt"
"$here/../../target/fasttest/examples/row_answers" "$out/$1.txt" "$out/$1.out" 4 10
python3 "$here/../qa_logic/compare.py" "$out/$1.tsv" "$out/$1.out" "$out/$1.bad"
echo "食い違い: $out/$1.bad"

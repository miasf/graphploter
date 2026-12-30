#!/bin/sh
# でたらめな行で壊す検査を流す: ./run.sh [種] [行の数]（README.md）
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=$here/../../..
seed=${1:-1}
count=${2:-50000}
out=${FUZZ_OUT:-$(mktemp -d)}
echo "結果: $out"
ts="node --experimental-strip-types --no-warnings"
# FUZZ_ONLY（テストの名前の正規表現）があれば、そのテストの行だけを材料にする（新しく足した段を多めに壊すとき）
if [ -n "$FUZZ_ONLY" ]; then
  $ts "$here/test-rows.mjs" "$out/table.tsv" --only "$FUZZ_ONLY"
else
  (cd "$root/web" && $ts scripts/sample-rows.mjs "$out/table.tsv" --all --tests)
  $ts "$here/test-rows.mjs" "$out/table.tsv" --append
fi
$ts "$here/gen.mjs" "$out/table.tsv" "$out/rows.txt" --seed "$seed" --count "$count"
$ts "$here/gen.mjs" "$out/table.tsv" "$out/back.txt" --seed "$seed" --count $((count / 20)) --kinds back
node "$here/props.mjs" make "$out/table.tsv" "$out/props.txt" --seed "$seed" --count $((count / 10))
node "$here/truth.mjs" make "$out/table.tsv" "$out/truth.txt" --seed "$seed" --count $((count / 5))
(cd "$root/core" && cargo build --profile fasttest --example fuzz_rows)
fuzz=$root/core/target/fasttest/examples/fuzz_rows
"$fuzz" "$out/rows.txt" "$out/rows.tsv" --jobs "${FUZZ_JOBS:-4}" --small
echo "--- 動かして戻す"
"$fuzz" "$out/back.txt" "$out/back.tsv" --jobs "${FUZZ_JOBS:-4}" --fixed --secs 40
echo "--- 書き方を変える"
"$fuzz" "$out/props.txt" "$out/props.tsv" --jobs "${FUZZ_JOBS:-4}" --fixed --secs 20
node "$here/props.mjs" compare "$out/props.txt" "$out/props.tsv" | tail -40
echo "--- 真偽と値のつじつま"
"$fuzz" "$out/truth.txt" "$out/truth.tsv" --jobs "${FUZZ_JOBS:-4}" --fixed --secs 20
node "$here/truth.mjs" compare "$out/truth.txt" "$out/truth.tsv"
if [ -n "$FUZZ_WASM" ]; then
  echo "--- WASM"
  node "$here/wasm.mjs" "$out/rows.txt" "$out/wasm.tsv" --jobs "${FUZZ_JOBS:-3}"
fi

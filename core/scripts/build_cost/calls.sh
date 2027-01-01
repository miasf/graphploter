#!/usr/bin/env bash
# 総称の関数を呼ぶ場所を、型の推論が済んだ中間の形（MIR）から、ファイルと行で並べる。
# 「.collect() のうち BTreeMap を作るもの」のように、字面では分からない呼び出しを探すのに使う。
# 使い方（core/ で）: bash scripts/build_cost/calls.sh '探す正規表現' > 結果.txt
#   例: 'collect::<BTreeMap|::sort_by::<|::sort_by_key::<'
# 計測のときだけ RUSTC_BOOTSTRAP=1 を使う。MIR の文は数 GB になるので、ファイルに置かずに流しながら拾う。5 分ほど。
set -euo pipefail
pattern=$1
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
mkfifo "$out/mir"
grep --line-buffered -aE "$pattern" "$out/mir" &
reader=$!
export RUSTC_BOOTSTRAP=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_FASTTEST_LTO=off CARGO_PROFILE_FASTTEST_OPT_LEVEL=0
cargo rustc --profile fasttest --lib --crate-type rlib -- --emit=mir="$out/mir" -Zmir-include-spans=on 1>&2
wait "$reader"

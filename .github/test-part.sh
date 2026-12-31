#!/usr/bin/env bash
# core のテストを N 台に分けて流す。使い方（core/ で）: bash ../.github/test-part.sh 何台目 台数
# テストの実行ファイルが 611 個になり、1 台では組み立ての途中でディスクが足りなくなった（2027-01-01、「No space left on device」）。
# 1 台目は、本体の中のテストと例（examples）の組み立ても受け持つ
set -euo pipefail
part=$1; parts=$2
all=$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "graph-core") | .targets[] | select(.kind[0] == "test") | .name' | sort)
mine=$(awk -v p="$part" -v n="$parts" 'NR % n == p % n' <<< "$all")
echo "テスト $(wc -l <<< "$all") 個のうち $(wc -l <<< "$mine") 個（$part/$parts 台目）"
[ -n "$mine" ]
args=()
while read -r name; do args+=(--test "$name"); done <<< "$mine"
if [ "$part" = 1 ]; then
  # 本体のテスト版（9 GB）は、ほかの組み立てと重ねない（重なると実行機が通信切れになる。2026-12-29）
  cargo nextest run --cargo-profile fasttest --lib --no-run
  cargo build --profile fasttest --examples
  args+=(--lib)
fi
cargo nextest run --cargo-profile fasttest --no-fail-fast "${args[@]}"
df -h /

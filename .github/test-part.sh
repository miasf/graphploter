#!/usr/bin/env bash
# core のテストを N 台に分けて流す。使い方（core/ で）: bash ../.github/test-part.sh 何台目 台数
# テストの実行ファイルが 611 個になり、1 台では組み立ての途中でディスクが足りなくなった（2027-01-01、「No space left on device」）。
# 1 台目は、本体の中のテストと例（examples）の組み立てだけを受け持つ。
# ほかのテストと重ねると 1 台目だけ 65 分を超えた（2027-01-01）。残りの台で core/tests を分ける
set -euo pipefail
part=$1; parts=$2
all=$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[] | select(.name == "graph-core") | .targets[] | select(.kind[0] == "test") | .name' | sort)
if [ "$part" = 1 ]; then
  # 本体のテスト版（9 GB）は、ほかの組み立てと重ねない（重なると実行機が通信切れになる。2026-12-29）
  cargo nextest run --cargo-profile fasttest --no-fail-fast --lib
  cargo build --profile fasttest --examples
  df -h /
  exit
fi
mine=$(awk -v p="$((part - 1))" -v n="$((parts - 1))" 'NR % n == p % n' <<< "$all")
echo "テスト $(wc -l <<< "$all") 個のうち $(wc -l <<< "$mine") 個（$part/$parts 台目）"
[ -n "$mine" ]
args=()
while read -r name; do args+=(--test "$name"); done <<< "$mine"
# テストの実行ファイルを 4 つ同時に組み立てると、メモリが足りずに実行機が通信切れになることがある（2027-01-01）
cargo nextest run --cargo-profile fasttest --build-jobs 3 --no-run "${args[@]}"
# テスト 1 つのメモリは 7 GB まで。使い切るテストがあると、実行機ごと通信切れになって記録も残らない。
# （2027-01-01 の 3 回の通信切れのうち、1 回は本体の組み立て中。ほかの 2 回は、この台本のどこかまでしか分からない。手元で測ったテストは 1 つ 1.3 GB まで）
# 上限があれば、そのテストだけが名前つきで不合格になる
ulimit -v 7000000
cargo nextest run --cargo-profile fasttest --no-fail-fast "${args[@]}"
df -h /

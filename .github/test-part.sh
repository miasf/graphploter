#!/usr/bin/env bash
# core のテストを N 台に分けて流す。使い方（core/ で）: bash ../.github/test-part.sh 何台目 台数
# テストの実行ファイルが 611 個になり、1 台では組み立ての途中でディスクが足りなくなった（2027-01-01、「No space left on device」）。
# 1 台目は、本体の中のテストと例（examples）の組み立てだけを受け持つ。
# ほかのテストと重ねると 1 台目だけ 65 分を超えた（2027-01-01）。残りの台で core/tests を分ける
set -euo pipefail
part=$1; parts=$2
# 使いすぎたときに止まるのがテストだけで、実行機は止まらないように、メモリに上限のある入れ物の中で流し直す。
# 4 台目だけが 4 回続けて通信切れになった（2027-01-01。最後の 1 回は、本体の組み立ての後のこの台本の中。通信切れだと記録が残らず、どのテストかも分からない）
if [ -z "${IN_SCOPE:-}" ] && command -v systemd-run > /dev/null && sudo -n true 2> /dev/null; then
  scope=(sudo -E systemd-run --scope --quiet --uid="$(id -u)" --gid="$(id -g)" -p MemoryMax=13G -p MemorySwapMax=8G -p CPUWeight=20 -p OOMPolicy=continue)
  if "${scope[@]}" true; then
    exec "${scope[@]}" env IN_SCOPE=1 "PATH=$PATH" "HOME=$HOME" bash "$0" "$@"
  fi
  echo "メモリに上限のある入れ物を作れないので、そのまま流す"
fi
# 空きが 4 GB を切ったら、大きいものの名前を記録に残す
(
  while sleep 20; do
    free=$(awk '/MemAvailable/ { print int($2 / 1000) }' /proc/meminfo)
    if [ "$free" -lt 4000 ]; then
      echo "空きメモリ ${free} MB: $(ps -eo rss,args --sort=-rss | sed -n 2,5p | cut -c1-140 | tr '\n' '|')"
    fi
  done
) &
watcher=$!
trap 'kill "$watcher" 2> /dev/null || true' EXIT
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
# 1 ファイル 1 実行ファイルのままだと、組み立て（ほとんどがリンク）に 1 台 17〜20 分かかる。テストを流すのは 2〜10 分（2027-01-01 に測った）。
# 何十個かのファイルを mod で並べた 1 つのテストにして、リンクの回数を減らす。ファイルの頭に #![…] のあるものと main のあるものは、そのまま 1 つずつ
each=24
args=()
group=0; count=0
while read -r name; do
  if grep -qE '^#!\[|^(pub )?fn main\(' "tests/$name.rs"; then
    args+=(--test "$name")
    continue
  fi
  if [ $((count % each)) = 0 ]; then
    group=$((group + 1))
    args+=(--test "zz_group_$group")
    echo '#![allow(dead_code, unused_imports)]' > "tests/zz_group_$group.rs"
  fi
  printf '#[path = "%s.rs"]\nmod %s;\n' "$name" "$name" >> "tests/zz_group_$group.rs"
  count=$((count + 1))
done <<< "$mine"
echo "$count 個のファイルを $group 個の実行ファイルに"
# テストの実行ファイルを 4 つ同時に組み立てると、メモリが足りずに実行機が通信切れになることがある（2027-01-01）
cargo nextest run --cargo-profile fasttest --build-jobs 3 --no-run "${args[@]}"
# テスト 1 つのメモリは 7 GB まで。使い切るテストがあると、実行機ごと通信切れになって記録も残らない。
# （2027-01-01 の 3 回の通信切れのうち、1 回は本体の組み立て中。ほかの 2 回は、この台本のどこかまでしか分からない。手元で測ったテストは 1 つ 1.3 GB まで）
# 上限があれば、そのテストだけが名前つきで不合格になる
ulimit -v 7000000
cargo nextest run --cargo-profile fasttest --no-fail-fast "${args[@]}"
df -h /

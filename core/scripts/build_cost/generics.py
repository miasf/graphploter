#!/usr/bin/env python3
"""自分の総称の関数ごとに、その写しと、写しの中の閉包から作られた標準の関数（反復・集め・並べ替え）まで足した大きさを並べる。

使い方（core/ で）: python3 scripts/build_cost/generics.py names.txt [並べる数]
  names.txt は copies.py と同じ（nm --defined-only -S …rlib | rustfilt）

出る列: 大きさの合計（KB）・型の組の数・1 つにしたときに減る見込み（KB）・関数
`&dyn Fn` を受け取る形か、型によらない中身を別の関数に出す形にすると減る。
"""
import collections
import re
import sys

START = re.compile(r"(?:graph_core|fieldnum)(?:::[A-Za-z_0-9]+|>)+::<")


def argument(name, at):
    """`at`（`<` の次）から、対応する `>` までの文"""
    depth = 1
    for k in range(at, len(name)):
        c = name[k]
        if c == "<":
            depth += 1
        elif c == ">" and name[k - 1] != "-":
            depth -= 1
            if depth == 0:
                return name[at:k]
    return name[at:]


def main():
    top = int(sys.argv[2]) if len(sys.argv) > 2 else 40
    size, kinds = collections.Counter(), collections.defaultdict(set)
    for line in open(sys.argv[1], errors="replace"):
        part = line.rstrip("\n").split(" ", 3)
        if len(part) < 4 or part[2] not in "tTwW":
            continue
        seen = set()
        for m in START.finditer(part[3]):
            key = m.group(0)[:-3].replace(">", "")
            if key in seen:
                continue
            seen.add(key)
            size[key] += int(part[1], 16)
            kinds[key].add(argument(part[3], m.end()))
    table = sorted(((s * (1 - 1 / len(kinds[k])), s, len(kinds[k]), k) for k, s in size.items()), reverse=True)
    for less, s, n, k in table[:top]:
        print(f"{s / 1e3:8.0f} {n:5d} {less / 1e3:8.0f}  {k}")


main()

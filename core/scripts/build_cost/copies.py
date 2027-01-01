#!/usr/bin/env python3
"""組み立てた rlib・実行ファイルの関数を、総称の型を落とした名前でまとめ、複製の多い順に並べる。

使い方（core/ で）:
  nm --defined-only -S target/…/libgraph_core.rlib | rustfilt > names.txt   # rustfilt は cargo install rustfilt
  python3 scripts/build_cost/copies.py names.txt [並べる数] [--own] [--sorts]

出る列: 大きさの合計（KB）・複製の数・複製を 1 つにしたときに減る見込み（KB）・名前
--own    graph_core と fieldnum の関数だけ
--sorts  並べ替え（core::slice::sort）を、並べる中身の型ごとにまとめる
最適化なしの組み立て（opt-level = 0）で見ると、埋め込まれて消える前の数になる。
"""
import collections
import re
import sys


def strip(name):
    """`<…>` の中身を落とす。`<A as B>::f` は `<A as B>` の A・B の中の総称だけを落とす"""
    out, depth, lead = [], 0, name.startswith("<")
    i = 0
    while i < len(name):
        c = name[i]
        if c == "-" and name[i : i + 2] == "->":
            if depth == 0:
                out.append("->")
            i += 2
            continue
        if c == "<":
            depth += 1
            if lead and depth == 1:
                out.append("<")
        elif c == ">":
            if lead and depth == 1:
                out.append(">")
                lead = False
            depth -= 1
        elif depth == 0 or lead and depth == 1:
            out.append(c)
        i += 1
    return "".join(out).replace("::::", "::")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    top = int(args[1]) if len(args) > 1 else 30
    own, sorts = "--own" in sys.argv, "--sorts" in sys.argv
    size, count, whole = collections.Counter(), collections.Counter(), 0
    for line in open(args[0], errors="replace"):
        part = line.rstrip("\n").split(" ", 3)
        if len(part) < 4 or part[2] not in "tTwW":
            continue
        bytes_, name = int(part[1], 16), part[3]
        whole += bytes_
        if sorts:
            m = re.match(r"core::slice::sort::\S*?::<(.*)", name)
            if not m:
                continue
            depth, rest = 0, m.group(1)
            for k, c in enumerate(rest):
                depth += (c in "<([") - (c in ">)]")
                if depth == 0 and c == "," or depth < 0:
                    break
            key = rest[:k]
            if "driftsort_main::" in name:
                count[key] += 1
        else:
            key = re.sub(r"\{closure#\d+\}", "{closure}", strip(name))
            if own and not re.match(r"<*&?(mut )?(graph_core|fieldnum)::", key):
                continue
            count[key] += 1
        size[key] += bytes_
    print(f"全部 {whole / 1e6:.1f} MB・この表 {sum(size.values()) / 1e6:.1f} MB・{sum(count.values())} 個")
    for key, s in size.most_common(top):
        n = count[key]
        print(f"{s / 1e3:9.0f} {n:7d} {s / 1e3 * (1 - 1 / n) if n else 0:9.0f}  {key[:150]}")


main()

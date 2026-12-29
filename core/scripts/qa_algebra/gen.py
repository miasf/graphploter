"""検算（数論・群・環・体・多項式）の行を、決まりから大量に作り、答えを別の方法（定義のままの総当たり・sympy）で出す。

    python3 gen.py 種 1組の数 [組の名前…] > 表.tsv

出力: 組 <TAB> 期待 <TAB> LaTeX の行（`;;` 区切り。最後が調べる行、`$n=4` はスライダー）。`qa_logic/gen.py` と同じ形で、
突き合わせも `qa_logic/compare.py`。期待の「無視」（書き方の意味が 1 通りに決まらない行）は出さない
"""
import random
import sys

import base
import groups  # noqa: F401
import numbers_  # noqa: F401
import rings  # noqa: F401
import ways  # noqa: F401


def main():
    seed, want = sys.argv[1], int(sys.argv[2])
    for name in sys.argv[3:] or base.GROUPS:
        f = base.GROUPS[name]
        base.R.seed(f"{seed}/{name}")
        seen, tries = set(), 0
        while len(seen) < want and tries < want * 20:
            tries += 1
            for defs, row, v in f():
                line = ";;".join([*defs, row])
                if v == "無視" or line in seen:
                    continue
                seen.add(line)
                print(name, v, line, sep="\t")


main()

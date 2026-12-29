"""検算（複素解析・級数・特殊関数・厳密値）の行を、決まりから大量に作り、答えを別の方法（ガウス有理数のべき級数・mpmath の 40 桁・分数）で出す。

    python3 gen.py 種 1組の数 [組の名前…] > 表.tsv

出力: 組 <TAB> 期待 <TAB> LaTeX の行（`;;` 区切り。最後が調べる行）。`qa_logic/gen.py` と同じ形で、突き合わせも `qa_logic/compare.py`。
等式は、正しい右辺と、少しだけ違う右辺の対。複素数の値は実部・虚部の行に分ける
"""
import sys

import base
import analytic  # noqa: F401
import branches  # noqa: F401
import definitions  # noqa: F401
import radicals  # noqa: F401
import series_  # noqa: F401
import special  # noqa: F401
import wider  # noqa: F401


def main():
    seed, want = sys.argv[1], int(sys.argv[2])
    for name in sys.argv[3:] or base.GROUPS:
        f = base.GROUPS[name]
        base.R.seed(f"{seed}/{name}")
        seen, stale = set(), 0
        # 新しい行が 15 回続けて出なければ、作れる行は尽きた
        while len(seen) < want and stale < 15:
            before = len(seen)
            for defs, row, v in f():
                line = ";;".join([*defs, row])
                if line in seen:
                    continue
                seen.add(line)
                print(name, v, line, sep="\t")
            stale = 0 if len(seen) > before else stale + 1


main()

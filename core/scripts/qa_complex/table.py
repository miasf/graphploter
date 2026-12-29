"""検算の行と答えから、テストの表 `core/tests/data/qa_complex_made.tsv` を作る。

    python3 table.py 1組の数 表.tsv 文.txt 答え.tsv > qa_complex_made.tsv

組ごとに、期待と合った行を初めから 1組の数 だけ選ぶ（真と偽は同じ数ずつ、値の行も同じだけ）。答えの列は台本の期待で、エンジンの答えではない
"""
import collections
import subprocess
import sys
import tempfile
from fractions import Fraction as F
from pathlib import Path


def main():
    want, table, text, out = int(sys.argv[1]), *sys.argv[2:5]
    with tempfile.NamedTemporaryFile("r", encoding="utf8") as bad:
        subprocess.run([sys.executable, Path(__file__).parent.parent / "qa_logic" / "compare.py", table, out, bad.name], check=True, stdout=subprocess.DEVNULL)
        # 違う・決められない・誤りの行（組と LaTeX で見分ける）
        failed = {tuple(l.rstrip("\n").split("\t")[1:4]) for l in bad if l.strip()}
    rows = zip(open(table, encoding="utf8"), open(text, encoding="utf8"))
    chosen = collections.defaultdict(lambda: collections.defaultdict(list))
    seen = set()
    for a, line in rows:
        g, v, latex = a.rstrip("\n").split("\t")
        line = line.rstrip("\n")
        if (g, v, latex) in failed or line in seen:
            continue
        seen.add(line)
        kind = v if v in ("真", "偽", "無") else "値"
        if len(chosen[g][kind]) < (want + 2) // 3:
            chosen[g][kind].append(line if kind != "値" else line)
            chosen[g][kind][-1] = "\t".join([g, v if kind != "値" else "=" + (v if "/" not in v else str(F(v))), line])
    print("# 検算 q11: core/scripts/qa_complex/ の台本が作った行。組 <TAB> 答え <TAB> 行。読み方は core/tests/qa_complex.rs")
    print("# 答えは別の方法（ガウス有理数のべき級数・mpmath の 40 桁・分数）で計算したもので、エンジンの答えの写しではない")
    for g, kinds in chosen.items():
        print()
        for v in kinds.values():
            print("\n".join(v))


main()

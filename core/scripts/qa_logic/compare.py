"""gen.py の表と、core/examples/row_answers.rs の答えを突き合わせる。

    python3 compare.py 表.tsv 答え.tsv [食い違いの出力.tsv]

分け方: 合う・違う（真偽か値が違う）・決められない・誤り・止まった・時間切れ・値なし（黙って数が出ない）
"""
import collections
import re
import sys
from fractions import Fraction as F


def judge(want, kind, exact, value):
    if kind.startswith("誤り"):
        return "合う" if want == "無" and any(w in kind for w in ("無い", "ありません", "空")) else "誤り"
    if kind.startswith(("止まった", "時間切れ")):
        return kind[:4]
    if want in ("恒真", "恒偽", "どちらでもない"):
        got = "恒真" if exact == r"\top" else "恒偽" if exact == r"\bot" else "どちらでもない" if exact else ""
        return "合う" if got == want else "違う" if got else "値なし"
    if want in "真偽":
        if kind.startswith("成り立つ（真）"):
            return "合う" if want == "真" else "違う"
        if kind.startswith("成り立たない（偽）"):
            return "合う" if want == "偽" else "違う"
        # 図の行（成り立つ点）に、恒等式としての真偽を添える行
        if "恒等式としては偽" in kind:
            return "合う" if want == "偽" else "違う"
        return "決められない" if "決められ" in kind else "真偽でない"
    try:
        v = float(value)
    except ValueError:
        v = None
    if v is not None and v != v:
        v = None
    # 上限・下限・最大・最小の行は、値を説明の文に書く
    m = re.search(r"^(上限|下限|最大|最小) .*", kind)
    if m:
        what = {"上限": "sup", "下限": "inf", "最大": "max", "最小": "min"}[m[1]]
        if re.search(what + r" [^·]*?は無い", kind):
            return "合う" if want == "無" or want in ("∞", "-∞") and "有界でない" in kind else "違う"
        n = re.search(what + r" [^·]*? = ([−-]?\d+)(?![\d/.√])", kind)
        if v is None and n:
            v = float(n[1].replace("−", "-"))
        if v is None and "決められません" in kind:
            return "決められない"
    if want == "無":
        return "合う" if v is None or abs(v) == float("inf") else "違う"
    if want in ("∞", "-∞"):
        w = float("inf") if want == "∞" else -float("inf")
        if v is None:
            return "合う" if "∞" in kind or "infty" in exact else "値なし"
        return "合う" if v == w else "違う"
    if v is None and re.fullmatch(r"-?\d+", exact):
        v = float(exact)
    if v is None:
        return "値なし"
    w = float(F(want))
    return "合う" if abs(v - w) <= 1e-9 * (1 + abs(w)) else "違う"


def main():
    table = [l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="utf8")]
    answers = [l.rstrip("\n").split("\t") for l in open(sys.argv[2], encoding="utf8")]
    assert len(table) == len(answers), (len(table), len(answers))
    count = collections.defaultdict(collections.Counter)
    out = []
    for (g, want, latex), a in zip(table, answers):
        text, kind, exact, value, ms = (a + [""] * 5)[:5]
        j = "変換できない" if text.startswith("変換できない") else judge(want, kind, exact, value)
        count[g][j] += 1
        if j != "合う":
            out.append("\t".join([j, g, want, latex, text, kind[:300], exact, value, ms]))
    names = sorted({j for c in count.values() for j in c})
    print("組", *names, sep="\t")
    for g, c in count.items():
        print(g, *(c[n] for n in names), sep="\t")
    total = sum(count.values(), collections.Counter())
    print("計", *(total[n] for n in names), sep="\t")
    if len(sys.argv) > 3:
        open(sys.argv[3], "w", encoding="utf8").write("\n".join(sorted(out)) + "\n")


main()

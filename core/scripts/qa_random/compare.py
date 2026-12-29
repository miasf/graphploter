"""gen.py の表と、core/examples/row_answers.rs の答えを突き合わせる。

    python3 compare.py 表.tsv 答え.tsv [食い違いの出力.tsv]

分け方: 合う／違う（真偽か値が違う）／粗い（1e-9 より離れているが 1e-4 以内。桁の足りない数値解）／標本（± つきの標本の値で、答えは幅の中）／
決められない／誤り（断る・読めない）／値なし（黙って値が出ない）／止まった／時間切れ
"""
import collections
import re
import sys
from fractions import Fraction as F


def number(s):
    try:
        v = float(s)
        return v if v == v else None
    except ValueError:
        return None


def judge(want, kind, exact, value):
    kind, _, notes = kind.partition(" ‖ ")
    if kind.startswith("誤り"):
        return "合う" if want in ("無", "∞") else "誤り"
    if kind.startswith(("止まった", "時間切れ")):
        return kind[:4]
    if want in "真偽":
        for head, v in (("成り立つ（真）", "真"), ("成り立たない（偽）", "偽")):
            if kind.startswith(head):
                return "合う" if want == v else "違う"
        # 値の行・確かめの行は、文の中で言う
        for word, v in (("（真）", "真"), ("両辺は同じ値です", "真"), ("（偽）", "偽"), ("恒等式としては偽", "偽"), ("両辺は等しくありません", "偽")):
            if word in kind + notes:
                return "合う" if want == v else "違う"
        return "標本" if "標本" in kind + notes else "決められない" if "決められ" in kind else "真偽でない"
    v = number(value)
    infinite = v is not None and abs(v) == float("inf")
    if want == "無":
        return "合う" if v is None or infinite else "違う"
    if want == "∞":
        return "合う" if infinite or v is None and re.search("∞|無限大|発散|ありません", kind + notes + exact) else "値なし" if v is None else "違う"
    w = float(F(want))
    if v is None:
        # 値の文だけに書く行（E[X] = 3.5 など）
        n = re.search(r"(?:[=≈]|^値:?|^標本からの値) ([−-]?\d+(?:\.\d+)?(?:×10[⁻⁰¹²³⁴⁵⁶⁷⁸⁹]+)?)", kind)
        if n is None:
            return "値なし"
        s = n[1].replace("−", "-")
        if "×10" in s:
            a, b = s.split("×10")
            s = a + "e" + b.translate(str.maketrans("⁻⁰¹²³⁴⁵⁶⁷⁸⁹", "-0123456789"))
        v = float(s)
        pm = re.search(r"± ([\d.]+)", kind)
        if pm:
            return "標本" if abs(v - w) <= 3 * float(pm[1]) + 1e-9 else "違う"
        return "合う" if abs(v - w) <= 2e-5 * (1 + abs(w)) else "違う"
    if "標本" in kind and "標本でなく" not in kind and abs(v - w) > 1e-9 * (1 + abs(w)):
        pm = re.search(r"± ([\d.]+)", kind)
        return "標本" if abs(v - w) <= (3 * float(pm[1]) if pm else 0.05 * (1 + abs(w))) else "違う"
    e = abs(v - w) / (1 + abs(w))
    return "合う" if e <= 1e-9 else "粗い" if e <= 1e-4 else "違う"


def main():
    table = [l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="utf8")]
    answers = [l.rstrip("\n").split("\t") for l in open(sys.argv[2], encoding="utf8")]
    assert len(table) == len(answers), (len(table), len(answers))
    count, out = collections.defaultdict(collections.Counter), []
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


if __name__ == "__main__":
    main()

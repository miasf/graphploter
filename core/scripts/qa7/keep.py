"""検算の結果から、ふだんのテストで流す表を作る（`core/tests/checked_linear.rs` が読む）。

    python3 scripts/qa7/keep.py tests/data/checked_linear 結果.tsv …

`結果.tsv` は run.py の 2 つ目の引数。答えの合った真・偽の文だけを、分野ごとに真と偽が同じ数になるように残す（1 秒より長い行は除く）
"""

import collections
import sys

EACH = 10  # 分野ごとの、真・偽それぞれの行の数

out, sources = sys.argv[1], sys.argv[2:]
picked = collections.defaultdict(lambda: collections.defaultdict(list))
seen = set()
for path in sources:
    for line in open(path):
        verdict, _, field, latex, want, text, kind, *rest = line.rstrip("\n").split("\t")
        # 表のテストは「（真）」「（偽）」の付いた答えを見る
        if verdict != "合" or want not in "真偽" or f"（{want}）" not in kind or "$" in latex or text in seen or int(rest[-1]) > 1000:
            continue
        seen.add(text)
        picked[field][want].append((latex, text))
with open(out + ".tsv", "w") as t, open(out + ".txt", "w") as e:
    t.write("# 行列・ベクトル・多変数の微積分・幾何の文の、答えの表。core/scripts/qa7 の generate.py・more.py と hand.tsv から、keep.py で作った。答えは sympy か手計算\n")
    t.write("# 1 行 = 番号 <TAB> 分野 <TAB> 行（LaTeX。;; でつなぐ。最後が調べる文）<TAB> 正しい答え（真・偽）<TAB> 理由\n")
    k = 0
    for field in sorted(picked):
        both = picked[field]
        for want in "真偽":
            for latex, text in both[want] if field in ("言葉と記号", "手の例") else both[want][:EACH]:
                k += 1
                t.write(f"{k}\t{field}\t{latex}\t{want}\t\n")
                e.write(" ; ".join(p.strip() for p in text.split(";;")) + "\n")
print(k, "行")

"""特殊関数の代理の確かめの参照値を作る（docs/plan-performance.md の Q1。core/tests/proxy.rs が読む）。

besselY(1, x) は、計算エンジンの評価そのものに値の最大の 1e-11 ほどの揺れがある（整数の次数の近くでずらす計算。N10 の表）。
代理はこの揺れをならした多項式になるので、「代理と元の関数の差」は揺れの大きさになり、1e-12 の基準では測れない。
そこで、真の値（mpmath）に対して「代理の誤差が元の関数の誤差より 1e-12 以上は大きくない」ことを確かめる。その真の値。

範囲 0: x ∈ [0.1, 30.1] の 2000 点（等間隔の中点）
範囲 1: x ∈ [1e-6, 30] の 1500 点（等間隔の中点）と、端の特異点の近く [1e-6, 0.1] の 300 点（対数で等間隔）
mpmath を 30 桁で計算し、倍精度に丸めて core/tests/data/proxy_bessely.inc に書く。

実行: pip install mpmath && python3 tools/special-ref/make_q1.py
"""

import os

import mpmath as mp

mp.mp.dps = 30


def points():
    out = []
    for rid, lo, hi, n in [(0, 0.1, 30.1, 2000), (1, 1e-6, 30.0, 1500)]:
        for k in range(n):
            out.append((rid, lo + (hi - lo) * (k + 0.5) / n))
    for k in range(300):
        out.append((1, 10 ** (-6 + 5 * (k + 0.5) / 300)))
    return out


def main():
    rows = []
    for rid, x in points():
        # x は倍精度の値そのもの（mpmath は float をそのまま受け取る）
        rows.append((rid, x, float(mp.bessely(1, x))))
    out = os.path.join(os.path.dirname(__file__), "..", "..", "core", "tests", "data", "proxy_bessely.inc")
    with open(out, "w", newline="\n") as fh:
        fh.write("// besselY(1, x) の参照値（tools/special-ref/make_q1.py が作る。mpmath 30 桁を倍精度に丸めた値）。proxy.rs が読む。(範囲, x, 値)\n&[\n")
        for rid, x, v in rows:
            fh.write(f"    ({rid}, {x!r}, {v!r}),\n")
        fh.write("]\n")
    print(f"{len(rows)} 行 → {os.path.normpath(out)}")


if __name__ == "__main__":
    main()

"""検算（微分方程式・漸化式・確率・統計）の表を作る。

    python3 gen.py 種 1組の回数 [組の名前…] > 表.tsv

出力: 組 <TAB> 期待 <TAB> LaTeX の行（`;;` 区切り。最後が調べる行、`$n=4` はスライダー）
期待: 真・偽／数（分数か小数）／∞・-∞／無（値が無い）
"""
import multiprocessing
import sys

import base
import chance, ode, sequences, stats  # noqa: F401  組の登録


def rows(job):
    name, seed, count = job
    base.R.seed(f"{name}-{seed}")
    out, seen = [], set()
    for _ in range(count):
        try:
            for defs, line, want in base.GROUPS[name]():
                text = ";;".join([*defs, line])
                if text not in seen:
                    seen.add(text)
                    out.append(f"{name}\t{want}\t{text}")
        # 数値の道が根・積分を決められなかった式は、飛ばす
        except (ValueError, ZeroDivisionError) as e:
            print(f"{name}: {e}".splitlines()[0], file=sys.stderr)
    return out


if __name__ == "__main__":
    seed, count, names = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3:] or list(base.GROUPS)
    with multiprocessing.Pool(3) as pool:
        for r in pool.imap(rows, [(n, seed, count) for n in names]):
            print("\n".join(r)) if r else None
